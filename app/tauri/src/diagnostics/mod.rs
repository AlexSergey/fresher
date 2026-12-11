//! The session's diagnostics in the shell: the session log installed as the default subscriber with a panic hook, the
//! clean-exit marker begun at start and ended on exit, and the log recorded to a file while the user asks.

pub(crate) mod commands;
mod prepared;

#[cfg(test)]
mod report_tests;
#[cfg(test)]
mod tests;

use std::panic::{self, PanicHookInfo};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use fresher_core::{CommandError, PreviousExit, ReportId, SessionLogState};
use fresher_diagnostics::{LogSink, SESSION_LOG_CAPACITY, SessionLog};
use fresher_store::{DataFolder, FileSessionLog, FileSessionMarker, LastSession, SESSION_LOG_CAP};
use fresher_system::SystemClock;

pub(crate) use self::prepared::Kept;
use self::prepared::Prepared;

/// The most lines of a crashed session's recorded log kept for the report.
const PREVIOUS_LOG_LINES: usize = 1_000;

/// Installs the session log as the process's default subscriber and the panic hook; answers the log. A subscriber
/// already set (a test harness may hold one) stays: the log then keeps nothing, and the app runs as before.
pub(crate) fn install() -> Arc<SessionLog> {
    let log = Arc::new(SessionLog::new(None, Arc::new(SystemClock), SESSION_LOG_CAPACITY));
    let _ = tracing::subscriber::set_global_default(Arc::clone(&log));
    install_panic_hook();
    log
}

/// Adds a hook that logs every panic as an `error` line, then calls the hook that was there before. A panic inside the
/// log itself is not logged: the line would wait for a lock the panicking thread holds.
fn install_panic_hook() {
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        if !fresher_diagnostics::is_writing() {
            log_panic(info);
        }
        previous(info);
    }));
}

/// "the app panicked" with the source file's name and line and the thread's name. Never the panic's message, which
/// may hold a path, and never the file's folders: a `/` would leave the value out whole.
fn log_panic(info: &PanicHookInfo<'_>) {
    let location = info.location().map_or_else(
        || "unknown".to_owned(),
        |location| {
            let file = Path::new(location.file()).file_name().and_then(|name| name.to_str()).unwrap_or("unknown");
            format!("{file}:{}", location.line())
        },
    );
    let thread = thread::current();
    tracing::error!(location = %location, thread = thread.name().unwrap_or("unnamed"), "the app panicked");
}

/// The session's diagnostics, managed as state once the single-instance lock is held.
pub(crate) struct Session {
    log: Arc<SessionLog>,
    /// The folder of the marker and of `session.log`.
    folder: DataFolder,
    /// `None` once the session has ended: nothing writes `running` again.
    marker: Mutex<Option<FileSessionMarker>>,
    previous_exit: PreviousExit,
    /// The last lines of the crashed session's `session.log`, as the file holds them; the report masks them again.
    previous_log: Vec<String>,
    /// Whether the log is written to `session.log`; the file itself is held by the log's sink.
    recording: Mutex<bool>,
    /// The report the dialog shows, for `save_report`.
    prepared: Mutex<Prepared>,
}

impl Session {
    /// Reads how the last session ended and marks this one `running` in `folder`; after a crash that recorded a log,
    /// its last lines are read back. A log that cannot be read back is left out with a warning.
    ///
    /// A marker that cannot be read or written never stops the start (a full disk must not keep the cleaner from
    /// launching): it is logged, the session has no marker, and the last session counts as first or ended, never as
    /// one that ended unexpectedly.
    pub(crate) fn begin(log: Arc<SessionLog>, folder: &DataFolder) -> Self {
        let (marker, last) = match FileSessionMarker::begin(folder) {
            Ok((marker, last)) => (Some(marker), last),
            Err(error) => {
                tracing::warn!(%error, "the session marker could not be read or written; this session has none");
                (None, without_marker(FileSessionMarker::last(folder).ok()))
            }
        };
        let previous_log = match last {
            LastSession::Running { recorded_log: true } => FileSessionLog::read_last(folder, PREVIOUS_LOG_LINES)
                .unwrap_or_else(|error| {
                    tracing::warn!(%error, "the log of the last session could not be read");
                    Vec::new()
                }),
            LastSession::First | LastSession::Ended | LastSession::Running { recorded_log: false } => Vec::new(),
        };
        Self {
            log,
            folder: folder.clone(),
            marker: Mutex::new(marker),
            previous_exit: previous_exit(last),
            previous_log,
            recording: Mutex::new(false),
            prepared: Mutex::new(Prepared::default()),
        }
    }

    /// How the session before this one ended.
    pub(crate) fn previous_exit(&self) -> PreviousExit {
        self.previous_exit
    }

    /// The last lines of the session that ended unexpectedly, when it recorded a log; empty otherwise.
    pub(crate) fn previous_log(&self) -> &[String] {
        &self.previous_log
    }

    /// Whether the log is recorded, and the lines it keeps and has dropped.
    pub(crate) fn log_state(&self) -> SessionLogState {
        self.state(*lock(&self.recording))
    }

    /// The session's log, for the report's lines.
    pub(crate) fn log(&self) -> &SessionLog {
        &self.log
    }

    /// Keeps `kept` as the report on screen under a new id; the report kept before is forgotten.
    pub(crate) fn keep_report(&self, kept: Kept) -> ReportId {
        lock(&self.prepared).keep(kept)
    }

    /// The report kept under `id`; `None` for an id never given and for an older one.
    pub(crate) fn kept_report(&self, id: ReportId) -> Option<Kept> {
        lock(&self.prepared).get(id).cloned()
    }

    /// Starts or stops writing the log to `session.log`. On: the file is started (the last one kept as the previous),
    /// the marker says so, and the file gets the lines so far, then each new one. Off: the file is closed and kept.
    /// Asking for what already is changes nothing.
    pub(crate) fn record(&self, on: bool) -> Result<SessionLogState, CommandError> {
        let mut recording = lock(&self.recording);
        if on && !*recording {
            let file = FileSessionLog::start(&self.folder, SESSION_LOG_CAP).map_err(|error| {
                tracing::warn!(%error, "the session log file could not be started");
                CommandError::Storage
            })?;
            // The marker says the session recorded only once its file exists; a failed write leaves the new file
            // unused.
            if let Some(marker) = lock(&self.marker).as_ref() {
                marker.set_log(true).map_err(|error| {
                    tracing::warn!(%error, "the session marker could not be written");
                    CommandError::Storage
                })?;
            }
            self.log.set_sink(Some(Box::new(FileSink(file))));
        } else if !on && *recording {
            // The marker keeps saying the session recorded: `session.log` still holds this session's lines.
            self.log.set_sink(None);
        }
        *recording = on;
        Ok(self.state(on))
    }

    /// Marks the session as ended cleanly, once; every later call does nothing.
    pub(crate) fn end(&self) {
        if let Some(marker) = lock(&self.marker).take()
            && let Err(error) = marker.end()
        {
            tracing::warn!(%error, "the session marker could not be ended");
        }
    }

    fn state(&self, recording: bool) -> SessionLogState {
        SessionLogState {
            recording,
            lines: u64::try_from(self.log.len()).unwrap_or(u64::MAX),
            dropped: self.log.dropped(),
        }
    }
}

/// How the last session ended when this one has no marker: only a missing marker is certain, anything else counts as
/// ended, since a `running` this session cannot overwrite would claim a crash at every start.
fn without_marker(last: Option<LastSession>) -> LastSession {
    match last {
        Some(LastSession::First) => LastSession::First,
        Some(LastSession::Ended | LastSession::Running { .. }) | None => LastSession::Ended,
    }
}

/// The store's answer as the UI's.
fn previous_exit(last: LastSession) -> PreviousExit {
    match last {
        LastSession::First => PreviousExit::First,
        LastSession::Ended => PreviousExit::Clean,
        LastSession::Running { recorded_log } => PreviousExit::Unexpected { recorded_log },
    }
}

/// The log's lines written to `session.log`.
struct FileSink(FileSessionLog);

impl LogSink for FileSink {
    fn write(&self, line: &str) {
        self.0.append(line);
    }
}

/// Takes the lock even after a panic elsewhere.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
