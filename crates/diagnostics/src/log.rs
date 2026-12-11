//! The session log: a `tracing` subscriber that keeps the session's lines in a bounded ring, redacted as they come.

use std::cell::Cell;
use std::collections::VecDeque;
use std::fmt;
use std::num::NonZeroU64;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use fresher_core::{Clock, ReportPaths, Timestamp};
use tracing::level_filters::LevelFilter;
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Level, Metadata, Subscriber};

use crate::line::{LogField, LogLine};
use crate::redact::Redactor;
use crate::visit::Fields;

/// The lines the session log keeps in memory; the oldest is dropped past it.
pub const SESSION_LOG_CAPACITY: usize = 2_000;

/// Where each line goes besides the ring: the store's log file while the user records one.
pub trait LogSink: Send + Sync {
    /// Takes one written line, the home as `~`; never fails.
    fn write(&self, line: &str);
}

/// The session's log: events at `info` and above, each field redacted, in a ring of `capacity` lines. Install it as
/// the default subscriber; a span gets an id and is otherwise ignored.
pub struct SessionLog {
    clock: Arc<dyn Clock>,
    /// Held while a line is pushed and written, so the sink gets every line once and in the ring's order. Always taken
    /// before `ring`.
    sink: Mutex<Option<Box<dyn LogSink>>>,
    ring: Mutex<Ring>,
    next_span: AtomicU64,
}

struct Ring {
    redactor: Redactor,
    lines: VecDeque<LogLine>,
    capacity: usize,
    dropped: u64,
}

thread_local! {
    /// Set while this thread writes a line to the sink: a line the sink logs is kept in the ring only, never written
    /// back to the sink (which would wait for itself).
    static WRITING: Cell<bool> = const { Cell::new(false) };
    /// Set while this thread keeps a line or hands the ring to a new sink, so while it may hold the log's locks.
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

/// Whether this thread is inside the session log, keeping or writing a line: an event logged now could wait for a lock
/// the thread already holds. A panic hook checks it before it logs.
pub fn is_writing() -> bool {
    INSIDE.try_with(Cell::get).unwrap_or(true) || WRITING.try_with(Cell::get).unwrap_or(true)
}

impl SessionLog {
    /// A log that knows `home` (`None` until the app has looked it up: then every value with a `/` is left out).
    pub fn new(home: Option<&Path>, clock: Arc<dyn Clock>, capacity: usize) -> Self {
        let ring = Ring { redactor: Redactor::new(home), lines: VecDeque::new(), capacity, dropped: 0 };
        Self { clock, sink: Mutex::new(None), ring: Mutex::new(ring), next_span: AtomicU64::new(1) }
    }

    /// Sets the home, spelled as the disk spells it; the lines already kept stay as they were.
    pub fn set_home(&self, home: &Path) {
        self.ring().redactor = Redactor::new(Some(home));
    }

    /// Sets where each new line is written; a new sink first gets every line of the ring. A sink that panics is
    /// dropped: the log stops writing to it, and the panic goes no further.
    pub fn set_sink(&self, sink: Option<Box<dyn LogSink>>) {
        let _inside = Inside::start();
        let mut current = lock(&self.sink);
        *current = sink;
        let lines: Vec<String> = self.ring().lines.iter().map(written).collect();
        for line in &lines {
            write_or_drop(&mut current, line);
        }
    }

    /// The lines kept, the oldest first.
    pub fn lines(&self) -> Vec<LogLine> {
        self.ring().lines.iter().cloned().collect()
    }

    /// The lines dropped from the ring so far.
    pub fn dropped(&self) -> u64 {
        self.ring().dropped
    }

    /// The lines kept.
    pub fn len(&self) -> usize {
        self.ring().lines.len()
    }

    /// Whether no line is kept.
    pub fn is_empty(&self) -> bool {
        self.ring().lines.is_empty()
    }

    fn ring(&self) -> MutexGuard<'_, Ring> {
        lock(&self.ring)
    }

    fn keep(&self, event: &Event<'_>) {
        let _inside = Inside::start();
        let mut fields = Fields::default();
        event.record(&mut fields);
        let metadata = event.metadata();
        let at = Timestamp::from_system_time(self.clock.now());

        if WRITING.try_with(Cell::get).unwrap_or(true) {
            self.push(at, metadata, fields);
            return;
        }
        let mut sink = lock(&self.sink);
        let line = self.push(at, metadata, fields);
        if sink.is_some() {
            write_or_drop(&mut sink, &written(&line));
        }
    }

    /// Redacts and keeps one line; answers it.
    fn push(&self, at: Timestamp, metadata: &Metadata<'_>, fields: Fields) -> LogLine {
        let mut ring = self.ring();
        let fields = fields
            .values
            .into_iter()
            .map(|(name, value)| LogField { name: name_text(name), value: ring.redactor.redact(&value) })
            .collect();
        let line = LogLine { at, level: *metadata.level(), target: name_text(metadata.target()), fields };
        ring.lines.push_back(line.clone());
        while ring.lines.len() > ring.capacity {
            ring.lines.pop_front();
            ring.dropped = ring.dropped.saturating_add(1);
        }
        line
    }
}

impl fmt::Debug for SessionLog {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("SessionLog").field("lines", &self.len()).field("dropped", &self.dropped()).finish()
    }
}

impl Subscriber for SessionLog {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        *metadata.level() <= Level::INFO
    }

    fn max_level_hint(&self) -> Option<LevelFilter> {
        Some(LevelFilter::INFO)
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        let id = self.next_span.fetch_add(1, Ordering::Relaxed);
        Id::from_non_zero_u64(NonZeroU64::new(id).unwrap_or(NonZeroU64::MIN))
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        if self.enabled(event.metadata()) {
            self.keep(event);
        }
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

/// Marks this thread as writing to the sink until dropped, a panicking sink included.
struct Writing;

impl Writing {
    fn start() -> Self {
        let _ = WRITING.try_with(|writing| writing.set(true));
        Self
    }
}

impl Drop for Writing {
    fn drop(&mut self) {
        let _ = WRITING.try_with(|writing| writing.set(false));
    }
}

/// Marks this thread as inside the log until dropped, then restores what it was: a line the sink logs is kept from
/// inside the log too.
struct Inside(bool);

impl Inside {
    fn start() -> Self {
        Self(INSIDE.try_with(|inside| inside.replace(true)).unwrap_or(true))
    }
}

impl Drop for Inside {
    fn drop(&mut self) {
        let _ = INSIDE.try_with(|inside| inside.set(self.0));
    }
}

/// Writes `line` to the sink, if any; a sink that panics is dropped and its panic stops here.
fn write_or_drop(sink: &mut Option<Box<dyn LogSink>>, line: &str) {
    let Some(current) = sink.as_ref() else {
        return;
    };
    let _writing = Writing::start();
    if catch_unwind(AssertUnwindSafe(|| current.write(line))).is_err() {
        *sink = None;
    }
}

/// A line as the sink gets it: the home as `~`.
fn written(line: &LogLine) -> String {
    line.write(ReportPaths::InHome)
}

/// A target or a field name as written: a name of the code (`[A-Za-z0-9_:]`), or `unknown`.
fn name_text(name: &str) -> String {
    let is_code =
        !name.is_empty() && name.chars().all(|character| character.is_ascii_alphanumeric() || "_:".contains(character));
    if is_code { name.to_owned() } else { "unknown".to_owned() }
}

/// Takes the lock even after a panic elsewhere: the ring and the sink stay usable.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
