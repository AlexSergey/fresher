//! What diagnostics reads from the real scanner and store on a fixture home (plan 062): the last scan's stats after a
//! full scan and a rescan, a failed module's recent problem, the scan cache cleared so that the next scan is full with
//! the same findings, the session marker over two engines' lives on one data folder, and a failed check's log lines
//! that name no entry.

#[cfg(test)]
#[expect(dead_code, reason = "the diagnostics flows compare no golden file")]
mod support;

#[cfg(test)]
#[path = "app/mod.rs"]
#[expect(dead_code, reason = "the diagnostics flows use the shared home's scan and engine only")]
mod app;

#[cfg(test)]
mod flow {
    use std::path::Path;
    use std::sync::Arc;

    use fresher_core::{
        Access, Capability, CategoryDescriptor, CategoryId, ChangeJournal, Changes, Claim, DangerLevel, FindingSink,
        Interest, JournalPosition, LastScan, Locales, Match, Module, ModuleContext, ModuleDescriptor, ModuleError,
        ModuleId, Pattern, Text, TextKey, VolumeId,
    };
    use fresher_engine::Registry;
    use fresher_scanner::StdReader;
    use fresher_testing::{FakeAccess, FakeChangeJournal};

    use crate::app::{Home, engine_on, engine_with_registry, home};

    const AT: JournalPosition = JournalPosition { journal: 1, cursor: 10 };

    const TEXTS: &str = r#"{
        "broken.found.name": "Broken matches",
        "broken.found.what": "Nothing: this module fails.",
        "broken.found.made-by": "The test.",
        "broken.found.if-removed": "Nothing.",
        "broken.found.comes-back": "Never.",
        "broken.problem.tool": "A tool did not answer."
    }"#;

    /// A module that fails at its end, so the scan reports it as a problem of the session.
    struct Broken {
        descriptor: ModuleDescriptor,
        interests: Vec<Interest>,
    }

    impl Broken {
        fn new() -> Self {
            let id = ModuleId::new("broken").unwrap();
            let category = CategoryDescriptor::new(CategoryId::new(id, "broken.found").unwrap(), DangerLevel::Low);
            let descriptor = ModuleDescriptor::new(
                id,
                fresher_core::ModuleGroup::Development,
                vec![category],
                vec![],
                Locales { en: TEXTS },
            )
            .unwrap()
            .with_problems(vec![TextKey::new("broken.problem.tool").unwrap()])
            .unwrap();
            let interests = vec![Interest::new(Pattern::Extension("dmg".into()), Claim::Item, vec![]).unwrap()];
            Self { descriptor, interests }
        }
    }

    impl Module for Broken {
        fn descriptor(&self) -> &ModuleDescriptor {
            &self.descriptor
        }

        fn interests(&self) -> &[Interest] {
            &self.interests
        }

        fn on_match(&self, _: &Match, _: &ModuleContext<'_>, _: &mut dyn FindingSink) -> Result<(), ModuleError> {
            Ok(())
        }

        fn finish(&self, _: &ModuleContext<'_>, _: &mut dyn FindingSink) -> Result<(), ModuleError> {
            Err(ModuleError::Failed { reason: Text::new(TextKey::new("broken.problem.tool").unwrap()) })
        }
    }

    /// A journal at one position that answers, to each rescan in turn, that nothing changed.
    pub(super) fn quiet(rescans: usize) -> Arc<dyn ChangeJournal> {
        let journal = FakeChangeJournal::default().at(VolumeId::new(1), AT);
        Arc::new((0..rescans).fold(journal, |journal, _| {
            journal.answering(Ok(Changes { folders: Vec::new(), subtrees: Vec::new(), end: AT }))
        }))
    }

    pub(super) fn quiet_home(rescans: usize) -> Home {
        home("scan-basic.toml", quiet(rescans))
    }

    pub(super) fn broken_home() -> Home {
        let home = home("scan-basic.toml", quiet(0));
        let mut registry = Registry::new().unwrap();
        registry.register(Box::new(Broken::new())).unwrap();
        let access = FakeAccess::with(&[(Capability::AllFiles, Access::Unknown)]);
        let points = Arc::new(fresher_engine::bench::NoPoints);
        let engine = engine_with_registry(
            &home.root,
            home.data.path(),
            quiet(0),
            Arc::new(StdReader::new()),
            access,
            points,
            registry,
        );
        Home { engine, ..home }
    }

    pub(super) fn last_scan(home: &Home) -> LastScan {
        home.engine.overview().unwrap().last_scan.unwrap()
    }

    /// The scan cache's files in `data`, by name, with their sizes.
    pub(super) fn cache_files(data: &Path) -> Vec<(String, u64)> {
        let mut files: Vec<_> = std::fs::read_dir(data)
            .unwrap()
            .map(|entry| entry.unwrap())
            .filter(|entry| entry.file_name().to_string_lossy().starts_with("scan-"))
            .map(|entry| (entry.file_name().to_string_lossy().into_owned(), entry.metadata().unwrap().len()))
            .collect();
        files.sort();
        files
    }

    pub(super) fn restart(home: Home, rescans: usize) -> Home {
        let engine = engine_on(&home.root, home.data.path(), quiet(rescans), Arc::new(StdReader::new()));
        drop(home.engine);
        Home { engine, ..home }
    }
}

mod negative {
    use std::sync::Arc;

    use fresher_core::{Clock, ReportPaths, ScanKind};
    use fresher_diagnostics::{SESSION_LOG_CAPACITY, SessionLog};
    use fresher_testing::FakeClock;

    use super::flow::{last_scan, quiet_home};
    use crate::app::scan;

    // Installs the process's global subscriber: it relies on nextest running each test in its own process.
    #[test]
    fn a_failed_check_logs_no_entry_or_folder_name() {
        let home = quiet_home(1);
        let clock = Arc::new(FakeClock::at(0)) as Arc<dyn Clock>;
        let log = Arc::new(SessionLog::new(Some(&home.root), clock, SESSION_LOG_CAPACITY));
        // The engine logs on its own threads: the log is the process's subscriber, set once for this test binary.
        tracing::subscriber::set_global_default(Arc::clone(&log)).unwrap();
        let folder = home.root.join("secret-folder-name");
        std::fs::create_dir(&folder).unwrap();
        scan(&home.engine);
        std::fs::create_dir(folder.join("secret-entry-name")).unwrap();

        scan(&home.engine);

        assert!(matches!(last_scan(&home).stats.fallback, Some(fresher_core::FullScanReason::CheckFailed(_))));
        let lines: Vec<String> = log.lines().iter().map(|line| line.write(ReportPaths::LeftOut)).collect();
        assert!(lines.iter().any(|line| line.contains("difference=entry-added")), "{lines:#?}");
        assert!(lines.iter().any(|line| line.contains("reason=check-failed")), "{lines:#?}");
        assert!(lines.iter().all(|line| !line.contains("secret-")), "{lines:#?}");
    }

    #[test]
    fn a_clean_scan_leaves_no_recent_problem() {
        let home = quiet_home(0);

        scan(&home.engine);

        assert_eq!(home.engine.recent_problems().problems, Vec::new());
        assert_eq!(last_scan(&home).kind, ScanKind::Full);
    }
}

mod positive {
    use fresher_core::{FullScanReason, ScanKind};
    use fresher_store::{DataFolder, FileSessionMarker, LastSession};

    use super::flow::{broken_home, cache_files, last_scan, quiet_home, restart};
    use crate::app::{probe_findings, scan};

    #[test]
    fn the_overview_carries_the_stats_of_a_full_scan_and_of_a_rescan() {
        let home = quiet_home(1);

        scan(&home.engine);
        let first = last_scan(&home);
        scan(&home.engine);
        let second = last_scan(&home);

        assert_eq!(first.kind, ScanKind::Full);
        assert_eq!(first.stats.fallback, Some(FullScanReason::NoCache));
        assert!(first.stats.entries > 0);
        assert!(first.stats.findings > 0);
        assert!(matches!(second.kind, ScanKind::Rescan { .. }), "{:?}", second.kind);
        assert_eq!(second.stats.fallback, None);
        assert_eq!(second.stats.findings, first.stats.findings);
    }

    #[test]
    fn a_failed_module_is_a_recent_problem_without_a_path() {
        let home = broken_home();

        scan(&home.engine);

        let problems = home.engine.recent_problems();
        assert_eq!(problems.problems.len(), 1, "{problems:?}");
        assert!(matches!(problems.problems[0].kind, fresher_core::ProblemKind::ModuleFailed { .. }));
        let text = serde_json::to_string(&problems).unwrap();
        assert!(!text.contains(&home.root.display().to_string()), "{text}");
    }

    #[test]
    fn a_cleared_cache_is_empty_and_the_next_scan_is_full_with_the_same_findings() {
        let home = quiet_home(1);
        scan(&home.engine);
        let findings = probe_findings(&home);
        assert!(cache_files(home.data.path()).iter().any(|(_, size)| *size > 0));

        home.engine.clear_scan_cache().unwrap();

        assert!(cache_files(home.data.path()).iter().all(|(_, size)| *size == 0));
        assert_eq!(probe_findings(&home), findings);
        let home = restart(home, 1);
        scan(&home.engine);
        let after = last_scan(&home);
        assert_eq!(after.kind, ScanKind::Full);
        assert_eq!(after.stats.fallback, Some(FullScanReason::NoCache));
        assert_eq!(probe_findings(&home), findings);
    }

    #[test]
    fn the_marker_is_running_after_a_life_that_did_not_end_and_ended_after_one_that_did() {
        let data = tempfile::tempdir().unwrap();
        let folder = DataFolder::open(data.path()).unwrap();

        let (first, last) = FileSessionMarker::begin(&folder).unwrap();
        assert_eq!(last, LastSession::First);
        drop(first);
        let (second, last) = FileSessionMarker::begin(&folder).unwrap();
        assert_eq!(last, LastSession::Running { recorded_log: false });
        second.end().unwrap();
        let (_third, last) = FileSessionMarker::begin(&folder).unwrap();

        assert_eq!(last, LastSession::Ended);
    }
}
