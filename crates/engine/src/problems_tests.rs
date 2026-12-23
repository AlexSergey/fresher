//! Tests of the recent problems: what the bus's events keep, in what order, and that no text keeps a path.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use fresher_core::{
    CleanupId, CleanupReport, Event, Failure, FailureKind, FindingId, ItemOutcome, ItemReport, Method, ModuleId,
    ModuleOutcome, PartlyWay, ProblemKind, RecentProblems, ScanId, ScanKind, ScanOutcome, SkipReason, Text, TextArg,
    TextKey, Timestamp,
};
use fresher_testing::FakeClock;

use crate::problems::Problems;

const START: u64 = 1_000;

fn keeper() -> (Arc<FakeClock>, Problems) {
    let clock = Arc::new(FakeClock::at(START));
    (Arc::clone(&clock), Problems::new(clock))
}

fn module(id: &'static str) -> ModuleId {
    ModuleId::new(id).unwrap()
}

fn text(key: &str) -> Text {
    Text::new(TextKey::new(key).unwrap())
}

fn module_finished(outcome: ModuleOutcome) -> Event {
    Event::ModuleFinished { scan: ScanId::new(1), module: module("alpha"), outcome, left_out: vec![], insights: vec![] }
}

fn scan_finished(outcome: ScanOutcome) -> Event {
    Event::ScanFinished { scan: ScanId::new(1), outcome, kind: ScanKind::Full }
}

fn items(outcomes: Vec<ItemOutcome>) -> Event {
    let items = outcomes
        .into_iter()
        .enumerate()
        .map(|(index, outcome)| ItemReport {
            index: u32::try_from(index).unwrap(),
            finding: FindingId::new(1),
            outcome,
        })
        .collect();
    Event::CleanupItems { cleanup: CleanupId::new(1), done: 3, items }
}

fn failed(failures: &[Failure]) -> Vec<ItemOutcome> {
    failures.iter().map(|failure| ItemOutcome::Failed { reason: failure.text() }).collect()
}

fn cleanup(keeper: &Problems, outcomes: Vec<ItemOutcome>) {
    keeper.observe(&Event::CleanupStarted { cleanup: CleanupId::new(1), method: Method::Trash, total: 3 });
    keeper.observe(&items(outcomes));
    keeper.observe(&Event::CleanupFinished { cleanup: CleanupId::new(1), report: CleanupReport::new(Method::Trash) });
}

fn kinds(problems: &RecentProblems) -> Vec<ProblemKind> {
    problems.problems.iter().map(|problem| problem.kind.clone()).collect()
}

mod negative {
    use super::*;

    #[test]
    fn a_completed_scan_a_partial_one_and_an_unavailable_module_keep_nothing() {
        let (_, keeper) = keeper();

        keeper.observe(&scan_finished(ScanOutcome::Completed));
        keeper.observe(&scan_finished(ScanOutcome::Partial));
        keeper.observe(&module_finished(ModuleOutcome::Unavailable { missing: vec![] }));
        keeper.observe(&module_finished(ModuleOutcome::Completed));
        keeper.observe(&module_finished(ModuleOutcome::Cancelled));

        assert_eq!(keeper.snapshot(), RecentProblems::default());
    }

    #[test]
    fn a_cleanup_with_no_failed_item_keeps_nothing() {
        let (_, keeper) = keeper();
        let stopped = [ItemOutcome::PartlyDeleted { gone: 9 }, ItemOutcome::PartlyMoved { gone: 2 }];

        cleanup(&keeper, vec![ItemOutcome::Skipped { reason: SkipReason::Vanished }, ItemOutcome::Moved]);
        cleanup(&keeper, stopped.to_vec());

        assert_eq!(keeper.snapshot(), RecentProblems::default());
    }

    #[test]
    fn a_failed_modules_text_keeps_no_detail_and_no_path() {
        let (_, keeper) = keeper();
        let reason = text("alpha.error.broken")
            .with("detail", TextArg::Text("cannot open /Users/ann/x".into()))
            .with("folder", TextArg::Path(PathBuf::from("/Users/ann/x")))
            .with("volume", TextArg::Text("/Volumes/y".into()))
            .with("count", TextArg::Count(2));

        keeper.observe(&module_finished(ModuleOutcome::Failed { reason }));

        let kept = keeper.snapshot().problems.remove(0).text;
        assert_eq!(kept, text("alpha.error.broken").with("count", TextArg::Count(2)));
    }

    #[test]
    fn a_cleanup_failures_text_keeps_no_detail_and_no_path() {
        let (_, keeper) = keeper();
        let failure = Failure::ToolFailed { detail: "no such file /Users/ann/x or /Volumes/y".into() };
        let with_path =
            ItemOutcome::Failed { reason: failure.text().with("folder", TextArg::Path(PathBuf::from("/Users/ann/x"))) };

        cleanup(&keeper, vec![with_path]);

        let kept = keeper.snapshot().problems.remove(0).text;
        assert_eq!(kept, text("core.cleanup.failed.tool-failed"));
    }

    #[test]
    fn the_fifty_first_problem_drops_the_oldest_and_counts_it() {
        let (clock, keeper) = keeper();
        for _ in 0..51 {
            keeper.observe(&scan_finished(ScanOutcome::Stopped));
            clock.advance(Duration::from_secs(1));
        }

        let problems = keeper.snapshot();

        assert_eq!(problems.problems.len(), 50);
        assert_eq!(problems.dropped, 1);
        assert_eq!(problems.problems[0].at, Timestamp::from_secs(START + 1));
    }

    #[test]
    fn a_stopped_scan_after_a_failed_module_is_not_a_second_problem() {
        let (_, keeper) = keeper();
        keeper.observe(&Event::ScanStarted { scan: ScanId::new(1), modules: vec![] });

        keeper.observe(&module_finished(ModuleOutcome::Failed { reason: text("alpha.error.broken") }));
        keeper.observe(&scan_finished(ScanOutcome::Stopped));

        assert_eq!(kinds(&keeper.snapshot()), vec![ProblemKind::ModuleFailed { module: module("alpha") }]);
    }

    #[test]
    fn a_scan_the_user_cancelled_is_not_a_problem() {
        let (_, keeper) = keeper();
        keeper.observe(&Event::ScanStarted { scan: ScanId::new(1), modules: vec![] });

        keeper.scan_cancelled();
        keeper.observe(&scan_finished(ScanOutcome::Stopped));

        assert_eq!(keeper.snapshot(), RecentProblems::default());
    }

    #[test]
    fn a_cleanup_failures_text_argument_holding_a_path_is_dropped() {
        let (_, keeper) = keeper();
        let reason = text("core.cleanup.failed.partly").with("where", TextArg::Text("/Volumes/y/z".into()));

        cleanup(&keeper, vec![ItemOutcome::Failed { reason }]);

        assert_eq!(keeper.snapshot().problems[0].text, text("core.cleanup.failed.partly"));
    }

    #[test]
    fn the_engine_does_not_keep_a_cancelled_scan() {
        use crate::testing::{Fixture, ScriptedWalk, wait_for_finish};

        let clock = Arc::new(FakeClock::at(START));
        let (walk, _gate) =
            ScriptedWalk::new().walked(&["/demo/a"]).taking(&clock, Duration::from_millis(100), Duration::ZERO).hold();
        let mut fixture = Fixture::new(walk);
        fixture.clock = clock;
        let engine = fixture.engine();
        let events = engine.subscribe();
        engine.start_scan(crate::ScanMode::Auto).unwrap();

        engine.cancel_scan().unwrap();
        wait_for_finish(&events);

        assert_eq!(engine.recent_problems(), RecentProblems::default());
    }

    #[test]
    fn a_new_cleanup_forgets_the_failures_of_one_that_never_finished() {
        let (_, keeper) = keeper();
        keeper.observe(&Event::CleanupStarted { cleanup: CleanupId::new(1), method: Method::Trash, total: 1 });
        keeper.observe(&items(failed(&[Failure::DeleteFailed])));

        cleanup(&keeper, vec![]);

        assert_eq!(keeper.snapshot(), RecentProblems::default());
    }
}

mod positive {
    use super::*;

    #[test]
    fn a_failed_module_is_one_problem_with_its_reason_and_the_clocks_time() {
        let (clock, keeper) = keeper();
        clock.advance(Duration::from_secs(5));

        keeper.observe(&module_finished(ModuleOutcome::Failed { reason: text("alpha.error.broken") }));

        let problems = keeper.snapshot();
        assert_eq!(kinds(&problems), vec![ProblemKind::ModuleFailed { module: module("alpha") }]);
        assert_eq!(problems.problems[0].at, Timestamp::from_secs(START + 5));
        assert_eq!(problems.problems[0].text, text("alpha.error.broken"));
        assert_eq!(problems.dropped, 0);
    }

    #[test]
    fn a_stopped_scan_is_one_problem_with_its_own_text() {
        let (_, keeper) = keeper();

        keeper.observe(&scan_finished(ScanOutcome::Stopped));

        let problems = keeper.snapshot();
        assert_eq!(kinds(&problems), vec![ProblemKind::ScanStopped]);
        assert_eq!(problems.problems[0].text, text("core.problem.scan-stopped"));
    }

    #[test]
    fn a_cleanup_gives_one_problem_per_kind_of_failure_in_order_with_its_count() {
        let (_, keeper) = keeper();

        cleanup(&keeper, failed(&[Failure::TrashRefused, Failure::DeleteFailed, Failure::TrashRefused]));

        let problems = keeper.snapshot();
        assert_eq!(
            kinds(&problems),
            vec![
                ProblemKind::CleanupFailed { failure: FailureKind::TrashRefused, count: 2 },
                ProblemKind::CleanupFailed { failure: FailureKind::DeleteFailed, count: 1 },
            ]
        );
        assert_eq!(problems.problems[0].text, text("core.cleanup.failed.trash-refused"));
    }

    #[test]
    fn a_scan_stopped_for_another_reason_is_kept_in_the_engine() {
        use crate::testing::{Fixture, ScriptedWalk, TestModule, scan};

        let root = fresher_core::WalkError::RootUnreadable { index: 0, kind: std::io::ErrorKind::PermissionDenied };
        let silent = TestModule::builder("alpha").walking().category("alpha.caches", fresher_core::DangerLevel::Safe);
        let engine = Fixture::new(ScriptedWalk::new().failing(root)).module(silent).engine();

        scan(&engine);

        assert_eq!(kinds(&engine.recent_problems()), vec![ProblemKind::ScanStopped]);
    }

    #[test]
    fn a_partly_done_item_keeps_its_counts() {
        let (_, keeper) = keeper();
        let partly = Failure::Partly { done: 1, of: 3, way: PartlyWay::Trash };

        cleanup(&keeper, failed(std::slice::from_ref(&partly)));

        assert_eq!(keeper.snapshot().problems[0].text, partly.text());
    }

    #[test]
    fn a_delete_refused_part_way_is_a_problem() {
        let (_, keeper) = keeper();

        cleanup(&keeper, failed(&[Failure::DeletePartlyFailed]));

        let failure = FailureKind::DeletePartlyFailed;
        assert_eq!(kinds(&keeper.snapshot()), vec![ProblemKind::CleanupFailed { failure, count: 1 }]);
    }

    #[test]
    fn problems_come_in_the_order_they_happened() {
        let (_, keeper) = keeper();

        let started = Event::ScanStarted { scan: ScanId::new(1), modules: vec![] };
        keeper.observe(&started);
        keeper.observe(&module_finished(ModuleOutcome::Failed { reason: text("alpha.error.broken") }));
        keeper.observe(&started);
        keeper.observe(&scan_finished(ScanOutcome::Stopped));
        cleanup(&keeper, failed(&[Failure::ToolMissing]));

        let kinds = kinds(&keeper.snapshot());
        assert!(matches!(kinds[0], ProblemKind::ModuleFailed { .. }));
        assert_eq!(kinds[1], ProblemKind::ScanStopped);
        assert!(matches!(kinds[2], ProblemKind::CleanupFailed { count: 1, .. }));
    }

    #[test]
    fn the_engine_feeds_its_problems_from_the_bus() {
        use crate::testing::{Fixture, ScriptedWalk, TestModule, scan};

        let failing = TestModule::builder("alpha")
            .walking()
            .category("alpha.caches", fresher_core::DangerLevel::Safe)
            .on_finish(|_, _| Err(fresher_core::ModuleError::Failed { reason: text("alpha.error.broken") }));
        let engine = Fixture::new(ScriptedWalk::new()).module(failing).engine();

        scan(&engine);

        let problems = engine.recent_problems();
        // The scan stopped because of that module: one problem, not two.
        assert_eq!(kinds(&problems), vec![ProblemKind::ModuleFailed { module: module("alpha") }]);
    }
}
