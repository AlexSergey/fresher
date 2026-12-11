//! Tests of the scan's numbers: what the walk read and how long each phase took on the engine's clock.

use std::sync::Arc;
use std::time::Duration;

use fresher_core::{DangerLevel, FullScanReason, ModuleError, ScanPhases, ScanStats, WalkError};
use fresher_testing::FakeClock;

use crate::Engine;
use crate::testing::{Fixture, START, ScriptedWalk, TestModule, scan, text, wait_for_finish};

const WALK: Duration = Duration::from_millis(100);
const MODULE: Duration = Duration::from_millis(20);
const COMMIT: Duration = Duration::from_millis(30);

/// A fixture whose clock is the one `walk` is told to move.
fn fixture(clock: &Arc<FakeClock>, walk: ScriptedWalk) -> Fixture {
    let mut fixture = Fixture::new(walk);
    fixture.clock = Arc::clone(clock);
    fixture
}

fn clock() -> Arc<FakeClock> {
    Arc::new(FakeClock::at(START))
}

/// A walk of one folder that takes `WALK` and whose commit takes `COMMIT` on `clock`.
fn timed_walk(clock: &Arc<FakeClock>) -> ScriptedWalk {
    ScriptedWalk::new().walked(&["/demo/a"]).taking(clock, WALK, COMMIT)
}

/// An `alpha` module whose `finish` takes `MODULE` on `clock`, then fails or not.
fn alpha(clock: &Arc<FakeClock>, fails: bool) -> crate::testing::TestModuleBuilder {
    let clock = Arc::clone(clock);
    TestModule::builder("alpha").walking().category("alpha.caches", DangerLevel::Safe).on_finish(move |_, _| {
        clock.advance(MODULE);
        if fails { Err(ModuleError::Failed { reason: text("alpha.error.broken") }) } else { Ok(()) }
    })
}

/// The numbers of the last scan the engine kept.
fn stats(engine: &Engine) -> ScanStats {
    engine.overview().unwrap().last_scan.unwrap().stats
}

mod negative {
    use super::*;

    #[test]
    fn a_cancelled_scan_has_no_entries_and_no_commit() {
        let clock = clock();
        let (walk, _gate) = timed_walk(&clock).hold();
        let engine = fixture(&clock, walk).module(alpha(&clock, false)).engine();
        let events = engine.subscribe();
        engine.start_scan(crate::ScanMode::Auto).unwrap();

        engine.cancel_scan().unwrap();

        wait_for_finish(&events);
        let stats = stats(&engine);
        assert_eq!(stats.entries, 0);
        assert_eq!(stats.phases, ScanPhases { walk: 100, total: 100, ..ScanPhases::default() });
    }

    #[test]
    fn a_module_that_fails_still_times_the_other_phases() {
        let clock = clock();
        let engine = fixture(&clock, timed_walk(&clock)).module(alpha(&clock, true)).engine();

        scan(&engine);

        let phases = stats(&engine).phases;
        assert_eq!(phases, ScanPhases { access: 0, walk: 100, modules: 20, commit: 30, total: 150 });
    }

    #[test]
    fn a_stopped_walk_keeps_its_time_and_has_no_modules_or_commit() {
        let clock = clock();
        let root = WalkError::RootUnreadable { index: 0, kind: std::io::ErrorKind::PermissionDenied };
        let walk = timed_walk(&clock).failing(root);
        let silent = TestModule::builder("alpha").walking().category("alpha.caches", DangerLevel::Safe);
        let engine = fixture(&clock, walk).module(silent).engine();

        scan(&engine);

        let stats = stats(&engine);
        assert_eq!(stats.entries, 0);
        assert_eq!(stats.phases, ScanPhases { walk: 100, total: 100, ..ScanPhases::default() });
    }
}

mod positive {
    use super::*;

    #[test]
    fn each_phase_reads_its_milliseconds_and_the_total_covers_them() {
        let clock = clock();
        let engine = fixture(&clock, timed_walk(&clock)).module(alpha(&clock, false)).engine();

        scan(&engine);

        let stats = stats(&engine);
        assert_eq!(stats.phases, ScanPhases { access: 0, walk: 100, modules: 20, commit: 30, total: 150 });
        assert_eq!((stats.entries, stats.unreadable, stats.not_scanned, stats.findings), (1, 0, 0, 0));
    }

    #[test]
    fn the_unreadable_folders_of_every_reason_are_summed() {
        let walk = ScriptedWalk::new().unreadable(2).unreadable_by(fresher_core::Unreadable::Failed, 3);
        let engine = Fixture::new(walk).engine();

        scan(&engine);

        assert_eq!(stats(&engine).unreadable, 5);
    }

    #[test]
    fn a_rescans_fallback_is_in_the_stats() {
        let walk = ScriptedWalk::new().falling_back(FullScanReason::NoCache);
        let engine = Fixture::new(walk).engine();

        scan(&engine);

        assert_eq!(stats(&engine).fallback, Some(FullScanReason::NoCache));
    }
}
