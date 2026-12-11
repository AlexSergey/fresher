//! The session's diagnostics on a shell of fakes: each session begins on a temporary data folder, and its log is this
//! thread's subscriber only (`with_default`), never the process's.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use fresher_core::Clock;
use fresher_diagnostics::SessionLog;
use fresher_store::DataFolder;
use fresher_testing::FakeClock;
use tauri::Manager;

use crate::diagnostics::Session;
use crate::testing::Shell;

/// 2026-12-11T14:03:05Z.
const NOW: u64 = 1_796_997_785;

/// A log at `NOW` that knows `home`.
fn log(home: &Path) -> Arc<SessionLog> {
    Arc::new(SessionLog::new(Some(home), Arc::new(FakeClock::at(NOW)) as Arc<dyn Clock>, 100))
}

/// A shell whose session began on `folder`, as the app's start does right after the instance lock.
fn begun(folder: &DataFolder, log: &Arc<SessionLog>) -> Shell {
    let shell = Shell::new();
    shell.app.manage(Session::begin(Arc::clone(log), folder));
    shell
}

fn session(shell: &Shell) -> tauri::State<'_, Session> {
    shell.app.state::<Session>()
}

/// Runs `events` with `log` as this thread's subscriber.
fn with_log(log: &Arc<SessionLog>, events: impl FnOnce()) {
    tracing::subscriber::with_default(Arc::clone(log), events);
}

fn recorded(folder: &DataFolder) -> String {
    fs::read_to_string(folder.path().join("session.log")).unwrap()
}

/// Makes a folder refuse new files while it is held; its permissions come back when it is dropped.
struct ReadOnly<'a>(&'a Path);

impl<'a> ReadOnly<'a> {
    fn of(folder: &'a Path) -> Self {
        set_mode(folder, 0o555);
        Self(folder)
    }
}

impl Drop for ReadOnly<'_> {
    fn drop(&mut self) {
        set_mode(self.0, 0o755);
    }
}

fn set_mode(folder: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;

    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).unwrap();
}

mod negative {
    use std::panic::{self, AssertUnwindSafe};
    use std::sync::Arc;

    use fresher_core::{PreviousExit, ReportPaths};
    use fresher_store::DataFolder;
    use serde_json::json;
    use tauri::Manager;

    use super::{ReadOnly, begun, log, recorded, session, with_log};
    use crate::diagnostics::Session;
    use crate::diagnostics::commands::record_session_log;
    use crate::shell::on_exit;
    use crate::testing::{Shell, trial_home};

    #[test]
    fn a_session_after_a_clean_end_answers_clean_and_keeps_no_previous_log() {
        let (data, home) = (tempfile::tempdir().unwrap(), trial_home(true));
        let folder = DataFolder::open(data.path()).unwrap();
        let log = log(home.root());
        let first = begun(&folder, &log);
        with_log(&log, || tracing::info!("a line of the first session"));
        session(&first).record(true).unwrap();
        on_exit(first.app.handle());

        let second = begun(&folder, &log);

        assert_eq!(second.invoke("get_previous_exit"), Ok(json!({ "kind": "clean" })));
        assert_eq!(session(&second).previous_log(), [] as [String; 0]);
    }

    #[test]
    fn a_failed_start_writes_no_marker() {
        // A failed start ends before the session begins: the shell manages none.
        let shell = Shell::new();

        on_exit(shell.app.handle());

        assert!(shell.app.try_state::<Session>().is_none());
        assert!(!shell.data_folder().path().join("session.json").exists());
    }

    #[test]
    fn turning_recording_off_twice_is_no_error_and_keeps_the_file() {
        let (data, home) = (tempfile::tempdir().unwrap(), trial_home(true));
        let folder = DataFolder::open(data.path()).unwrap();
        let log = log(home.root());
        let shell = begun(&folder, &log);
        session(&shell).record(true).unwrap();
        with_log(&log, || tracing::info!("recorded before the switch went off"));

        let first = record_session_log(session(&shell), false).unwrap();
        let second = record_session_log(session(&shell), false).unwrap();
        with_log(&log, || tracing::info!("not recorded"));

        assert!(!first.recording && !second.recording);
        let text = recorded(&folder);
        assert!(text.contains("recorded before the switch went off"));
        assert!(!text.contains("not recorded"));
    }

    #[test]
    fn the_recorded_file_holds_no_path_outside_the_home() {
        let (data, home) = (tempfile::tempdir().unwrap(), trial_home(true));
        let folder = DataFolder::open(data.path()).unwrap();
        let log = log(home.root());
        let shell = begun(&folder, &log);
        let inside = home.root().join("Library/Caches");
        with_log(&log, || tracing::warn!(path = %inside.display(), "kept before recording"));

        session(&shell).record(true).unwrap();
        with_log(&log, || {
            tracing::warn!(path = "/etc/hosts", "a path outside the home");
            tracing::warn!(place = %data.path().join("secret").display(), "the data folder");
        });

        let text = recorded(&folder);
        assert_eq!(text.lines().count(), 3);
        assert!(text.contains("path=~/Library/Caches"));
        assert!(!text.contains("/etc"));
        assert!(!text.contains(home.root().to_str().unwrap()));
        assert!(!text.contains(data.path().to_str().unwrap()));
        assert_eq!(text.matches("<left out: a path outside your home>").count(), 2);
        // The report would mask the home's paths too: the lines are written with `~`, never with the home.
        assert!(log.lines().iter().all(|line| !line.write(ReportPaths::LeftOut).contains('/')));
    }

    #[test]
    #[expect(clippy::panic, reason = "the test needs a panic whose message holds a path")]
    fn the_panic_hook_line_holds_no_panic_message() {
        let home = trial_home(true);
        let log = log(home.root());
        super::super::install_panic_hook();

        let mut line = 0;
        with_log(&log, || {
            let panicked = panic::catch_unwind(AssertUnwindSafe(|| {
                line = line!() + 1;
                panic!("a secret message about /Users/ann/Documents/taxes.pdf");
            }));
            assert!(panicked.is_err());
        });

        let lines: Vec<String> = log.lines().iter().map(|line| line.write(ReportPaths::InHome)).collect();
        assert_eq!(lines.len(), 1);
        let written = &lines[0];
        assert!(written.starts_with("2026-12-11T14:03:05Z ERROR fresher_app::diagnostics the app panicked"));
        assert!(written.contains(&format!(" location=tests.rs:{line} ")), "{written}");
        assert!(written.contains(" thread="), "{written}");
        assert!(!written.contains("secret") && !written.contains("taxes") && !written.contains('/'), "{written}");
    }

    #[test]
    fn a_crash_without_a_recorded_log_reads_none_back() {
        let (data, home) = (tempfile::tempdir().unwrap(), trial_home(true));
        let folder = DataFolder::open(data.path()).unwrap();
        let log = log(home.root());
        let _crashed = Session::begin(Arc::clone(&log), &folder);
        std::fs::write(folder.path().join("session.log"), "an older session's line\n").unwrap();

        let next = Session::begin(log, &folder);

        assert_eq!(next.previous_exit(), PreviousExit::Unexpected { recorded_log: false });
        assert_eq!(next.previous_log(), [] as [String; 0]);
    }

    #[test]
    fn a_data_folder_that_refuses_writes_still_begins_a_session_without_a_marker() {
        let (data, home) = (tempfile::tempdir().unwrap(), trial_home(true));
        let folder = DataFolder::open(data.path()).unwrap();
        let log = log(home.root());
        let refusing = ReadOnly::of(data.path());

        let shell = begun(&folder, &log);
        let recorded = session(&shell).record(true);
        on_exit(shell.app.handle());
        drop(refusing);

        assert_eq!(session(&shell).previous_exit(), PreviousExit::First);
        assert_eq!(recorded, Err(fresher_core::CommandError::Storage));
        assert!(!folder.path().join("session.json").exists());
    }

    #[test]
    fn a_running_marker_that_cannot_be_written_over_never_claims_a_crash() {
        let (data, home) = (tempfile::tempdir().unwrap(), trial_home(true));
        let folder = DataFolder::open(data.path()).unwrap();
        let log = log(home.root());
        let _crashed = Session::begin(Arc::clone(&log), &folder);
        let refusing = ReadOnly::of(data.path());

        let next = Session::begin(log, &folder);
        drop(refusing);

        assert_eq!(next.previous_exit(), PreviousExit::Clean);
    }
}

mod positive {
    use std::sync::Arc;

    use fresher_core::{PreviousExit, SessionLogState};
    use fresher_store::DataFolder;
    use serde_json::json;

    use super::{begun, log, recorded, session, with_log};
    use crate::diagnostics::Session;
    use crate::diagnostics::commands::{get_previous_exit, record_session_log};
    use crate::shell::on_exit;
    use crate::testing::trial_home;

    #[test]
    fn the_first_session_in_a_folder_answers_first() {
        let (data, home) = (tempfile::tempdir().unwrap(), trial_home(true));
        let folder = DataFolder::open(data.path()).unwrap();

        let shell = begun(&folder, &log(home.root()));

        assert_eq!(shell.invoke("get_previous_exit"), Ok(json!({ "kind": "first" })));
    }

    #[test]
    fn a_session_that_never_ended_makes_the_next_one_unexpected() {
        let (data, home) = (tempfile::tempdir().unwrap(), trial_home(true));
        let folder = DataFolder::open(data.path()).unwrap();
        let log = log(home.root());
        let _crashed = begun(&folder, &log);

        let next = begun(&folder, &log);

        assert_eq!(get_previous_exit(session(&next)), PreviousExit::Unexpected { recorded_log: false });
        assert_eq!(next.invoke("get_previous_exit"), Ok(json!({ "kind": "unexpected", "recordedLog": false })));
    }

    #[test]
    fn after_on_exit_the_next_session_answers_clean_and_a_second_exit_changes_nothing() {
        let (data, home) = (tempfile::tempdir().unwrap(), trial_home(true));
        let folder = DataFolder::open(data.path()).unwrap();
        let log = log(home.root());
        let first = begun(&folder, &log);

        on_exit(first.app.handle());
        on_exit(first.app.handle());
        session(&first).record(true).unwrap();

        let next = begun(&folder, &log);
        assert_eq!(get_previous_exit(session(&next)), PreviousExit::Clean);
    }

    #[test]
    fn recording_writes_the_rings_lines_then_new_ones() {
        let (data, home) = (tempfile::tempdir().unwrap(), trial_home(true));
        let folder = DataFolder::open(data.path()).unwrap();
        let log = log(home.root());
        let shell = begun(&folder, &log);
        with_log(&log, || tracing::info!(step = 1, "before recording"));

        let state = record_session_log(session(&shell), true).unwrap();
        let again = record_session_log(session(&shell), true).unwrap();
        with_log(&log, || tracing::warn!(step = 2, "while recording"));

        assert_eq!(state, SessionLogState { recording: true, lines: 1, dropped: 0 });
        assert_eq!(again, state, "asking again starts no new file");
        assert_eq!(
            recorded(&folder),
            "2026-12-11T14:03:05Z INFO fresher_app::diagnostics::tests::positive before recording step=1\n\
             2026-12-11T14:03:05Z WARN fresher_app::diagnostics::tests::positive while recording step=2\n"
        );
        assert_eq!(session(&shell).log_state(), SessionLogState { recording: true, lines: 2, dropped: 0 });
    }

    #[test]
    fn a_crashed_sessions_recorded_lines_come_back_in_the_previous_log() {
        let (data, home) = (tempfile::tempdir().unwrap(), trial_home(true));
        let folder = DataFolder::open(data.path()).unwrap();
        let log = log(home.root());
        let crashed = begun(&folder, &log);
        record_session_log(session(&crashed), true).unwrap();
        with_log(&log, || tracing::warn!(module = "docker", "a module failed"));

        let next = Session::begin(Arc::clone(&log), &folder);

        assert_eq!(next.previous_exit(), PreviousExit::Unexpected { recorded_log: true });
        assert_eq!(
            next.previous_log(),
            ["2026-12-11T14:03:05Z WARN fresher_app::diagnostics::tests::positive a module failed module=docker"]
        );
    }
}
