//! The report, the diagnostics and the cache's clearing on a shell of fakes: each session begins on a temporary data
//! folder, and its log is this thread's subscriber only.

use std::sync::Arc;

use fresher_core::{Build, Clock, ReportPaths, ReportPreview};
use fresher_diagnostics::SessionLog;
use fresher_store::DataFolder;
use fresher_testing::FakeClock;
use tauri::Manager;

use crate::diagnostics::Session;
use crate::diagnostics::commands::prepare_report;
use crate::testing::Shell;

/// 2026-12-11T14:03:05Z.
const NOW: u64 = 1_796_997_785;

fn log(home: &std::path::Path) -> Arc<SessionLog> {
    Arc::new(SessionLog::new(Some(home), Arc::new(FakeClock::at(NOW)) as Arc<dyn Clock>, 100))
}

/// `shell` with a session on a folder of its own, as the app's start manages it.
fn with_session(shell: &Shell, home: &std::path::Path) -> Arc<SessionLog> {
    let data = tempfile::tempdir().unwrap();
    let folder = DataFolder::open(data.keep()).unwrap();
    let log = log(home);
    shell.app.manage(Session::begin(Arc::clone(&log), &folder));
    shell.app.manage(Build::Development);
    log
}

fn prepare(shell: &Shell, paths: ReportPaths) -> ReportPreview {
    prepare_report(shell.engine(), shell.app.state::<Session>(), shell.app.state::<Build>(), paths)
}

mod negative {
    use std::sync::Arc;

    use fresher_core::{CommandError, Operation, Refusal, ReportId, ReportPaths};
    use fresher_core::{CommandRunError, ProblemKind};
    use fresher_testing::FakeCommandRunner;
    use serde_json::json;
    use tauri::Manager;

    use super::{prepare, with_session};
    use crate::diagnostics::commands::{get_diagnostics, save_report, write_report};
    use crate::diagnostics::{Kept, Session};
    use crate::settings_commands::clear_scan_cache;
    use crate::testing::{Shell, scan, trial_home};

    #[test]
    fn saving_an_id_never_prepared_is_refused_before_a_dialog() {
        let (shell, home) = (Shell::new(), trial_home(true));
        with_session(&shell, home.root());

        let saved = save_report(shell.app.handle().clone(), shell.app.state::<Session>(), ReportId::new(1));

        assert_eq!(saved, Err(Refusal::from(CommandError::ReportGone)));
    }

    #[test]
    fn saving_the_id_of_an_earlier_preview_is_refused() {
        let (shell, home) = (Shell::new(), trial_home(true));
        with_session(&shell, home.root());
        let earlier = prepare(&shell, ReportPaths::LeftOut);
        let latest = prepare(&shell, ReportPaths::InHome);

        let saved = save_report(shell.app.handle().clone(), shell.app.state::<Session>(), earlier.id);

        assert_eq!(saved, Err(Refusal::from(CommandError::ReportGone)));
        assert_ne!(earlier.id, latest.id);
        assert_eq!(
            shell.app.state::<Session>().kept_report(latest.id),
            Some(Kept { text: latest.text, file_name: latest.file_name })
        );
    }

    #[test]
    fn clearing_the_cache_during_a_scan_answers_busy() {
        let shell = Shell::held();
        shell.engine().start_scan(fresher_engine::ScanMode::Auto).unwrap();

        let cleared = clear_scan_cache(shell.engine(), shell.data_folder());

        assert_eq!(cleared, Err(Refusal::from(CommandError::Busy { running: Operation::Scan })));
        shell.engine().cancel_scan().unwrap();
    }

    #[test]
    fn a_report_after_a_failed_module_holds_its_code_and_no_path_of_the_home() {
        let home = trial_home(true);
        let failing = FakeCommandRunner::default().failing(
            "fresher-trial-tool list",
            CommandRunError::Failed {
                program: "fresher-trial-tool".into(),
                reason: format!("{}/Library/secret", home.root().display()),
            },
        );
        let shell = Shell::cleaning_with_commands(home.root(), Arc::new(failing));
        with_session(&shell, home.root());
        scan(&shell);
        assert!(
            shell
                .engine()
                .recent_problems()
                .problems
                .iter()
                .any(|problem| matches!(problem.kind, ProblemKind::ModuleFailed { .. }))
        );

        for paths in [ReportPaths::LeftOut, ReportPaths::InHome] {
            let text = prepare(&shell, paths).text;

            assert!(text.contains("module-failed (trial)"), "{text}");
            assert!(!text.contains(home.root().to_str().unwrap()), "{text}");
            assert!(!text.contains("secret"), "{text}");
            for forbidden in ["/Users/", "/Volumes/", "/private/", "/var/"] {
                assert!(!text.contains(forbidden), "{forbidden} in:\n{text}");
            }
        }
    }

    #[test]
    fn a_report_that_cannot_be_written_is_storage_and_its_line_holds_the_kind_only() {
        let (shell, home) = (Shell::new(), trial_home(true));
        let log = with_session(&shell, home.root());
        let missing = home.root().join("no-such-folder").join("report.txt");

        let written = tracing::subscriber::with_default(Arc::clone(&log), || write_report(&missing, "text"));

        assert_eq!(written, Err(CommandError::Storage));
        assert!(!missing.exists());
        let line = log.lines()[0].write(ReportPaths::InHome);
        assert!(line.contains("the report could not be saved kind=entity not found"), "{line}");
        assert!(!line.contains("no-such-folder"), "{line}");
    }

    #[test]
    fn diagnostics_before_any_scan_have_no_last_scan_and_no_problems() {
        let (shell, home) = (Shell::new(), trial_home(true));
        with_session(&shell, home.root());

        let diagnostics = get_diagnostics(shell.engine(), shell.app.state::<Session>()).unwrap();

        assert_eq!(diagnostics.last_scan, None);
        assert_eq!(diagnostics.problems, fresher_core::RecentProblems::default());
        assert_eq!(serde_json::to_value(diagnostics.previous_exit).unwrap(), json!({ "kind": "first" }));
    }
}

mod positive {
    use std::sync::Arc;

    use fresher_core::{EngineStatus, ReportPaths, ScanKind};
    use fresher_engine::{Engine, ScanMode};
    use fresher_store::DataFolder;
    use tauri::Manager;
    use tauri::test::{mock_builder, mock_context, noop_assets};

    use super::{prepare, with_session};
    use crate::diagnostics::commands::{get_diagnostics, write_report};
    use crate::diagnostics::{Kept, Session};
    use crate::settings_commands::{clear_scan_cache, get_own_data};
    use crate::testing::{Shell, is_scan_finished, scan, trial_home, until_finished};

    #[test]
    fn diagnostics_after_a_scan_hold_its_stats() {
        let home = trial_home(true);
        let shell = Shell::cleaning(home.root());
        with_session(&shell, home.root());
        scan(&shell);

        let diagnostics = get_diagnostics(shell.engine(), shell.app.state::<Session>()).unwrap();

        let last = diagnostics.last_scan.unwrap();
        assert!(last.stats.entries > 0, "{:?}", last.stats);
        assert_eq!(last.kind, ScanKind::Full);
    }

    #[test]
    fn a_report_with_paths_in_the_home_writes_a_logged_path_as_tilde() {
        let (shell, home) = (Shell::new(), trial_home(true));
        let log = with_session(&shell, home.root());
        let inside = home.root().join("Library/Caches/app");
        tracing::subscriber::with_default(Arc::clone(&log), || {
            tracing::warn!(path = %inside.display(), "kept");
        });

        let left_out = prepare(&shell, ReportPaths::LeftOut);
        let in_home = prepare(&shell, ReportPaths::InHome);

        assert!(in_home.text.contains("path=~/Library/Caches/app"), "{}", in_home.text);
        assert!(!left_out.text.contains("~/Library"), "{}", left_out.text);
        assert_eq!(in_home.file_name, "Fresher report 2023-11-14.txt");
        assert_eq!(
            shell.app.state::<Session>().kept_report(in_home.id),
            Some(Kept { text: in_home.text, file_name: in_home.file_name })
        );
    }

    #[test]
    fn the_writer_of_a_saved_report_writes_exactly_the_previews_text() {
        let (shell, home) = (Shell::new(), trial_home(true));
        with_session(&shell, home.root());
        let preview = prepare(&shell, ReportPaths::InHome);
        let target = tempfile::tempdir().unwrap();
        let path = target.path().join(&preview.file_name);

        let kept = shell.app.state::<Session>().kept_report(preview.id).unwrap();
        write_report(&path, &kept.text).unwrap();

        assert_eq!(std::fs::read_to_string(path).unwrap(), preview.text);
    }

    #[test]
    fn clearing_the_cache_answers_a_smaller_own_data_and_the_next_scan_reads_every_folder_for_want_of_a_cache() {
        let (data, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        std::fs::create_dir_all(home.path().join("Library/Caches/app")).unwrap();
        std::fs::write(home.path().join("Library/Caches/app/blob"), vec![7_u8; 4096]).unwrap();
        let start = crate::compose::start(data.path().into(), home.path().into(), |_| None).unwrap();
        let app = mock_builder().build(mock_context(noop_assets())).unwrap();
        start.engine.accept_agreement(fresher_core::AGREEMENT_VERSION).unwrap();
        app.manage(DataFolder::open(&start.data_folder).unwrap());
        // The first scan makes the cache's files; the second fills them, so clearing has something to drop.
        scan_to_end(&start.engine);
        scan_to_end(&start.engine);
        let before = get_own_data(app.state::<DataFolder>()).unwrap();
        app.manage(start.engine);

        let after = clear_scan_cache(app.state::<Engine>(), app.state::<DataFolder>()).unwrap();

        assert!(after.total < before.total, "{after:?} against {before:?}");
        scan_to_end(&app.state::<Engine>());
        let overview = app.state::<Engine>().overview().unwrap();
        let last = overview.last_scan.unwrap();
        assert_eq!(last.kind, ScanKind::Full);
        assert_eq!(last.stats.fallback, Some(fresher_core::FullScanReason::NoCache));
        assert_eq!(overview.status, EngineStatus::Idle);
    }

    fn scan_to_end(engine: &Engine) {
        let events = engine.subscribe();
        engine.start_scan(ScanMode::Auto).unwrap();
        until_finished(&events, is_scan_finished);
    }
}
