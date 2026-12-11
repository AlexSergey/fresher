//! Tests of clearing the scan cache: refused while an operation runs, a failure is `Storage`, the results stay.

use fresher_core::{CleanupId, CommandError, DangerLevel, FindingId, Operation, WalkError};

use crate::state::Running;
use crate::testing::{Fixture, ScriptedWalk, TestModule, bytes, engine, scan};

mod negative {
    use super::*;

    #[test]
    fn it_is_refused_while_a_scan_runs_and_nothing_is_cleared() {
        let (walk, gate) = ScriptedWalk::held();
        let clears = walk.clears();
        let engine = engine(walk);
        let events = engine.subscribe();
        engine.start_scan(crate::ScanMode::Auto).unwrap();

        assert_eq!(engine.clear_scan_cache(), Err(CommandError::Busy { running: Operation::Scan }));

        assert_eq!(*clears.lock().unwrap(), 0);
        engine.cancel_scan().unwrap();
        gate.release();
        crate::testing::wait_for_finish(&events);
    }

    #[test]
    fn it_is_refused_while_a_cleanup_runs_and_nothing_is_cleared() {
        let walk = ScriptedWalk::new();
        let clears = walk.clears();
        let engine = engine(walk);
        let running = Running { cancel: fresher_core::CancelToken::new(), thread: None };
        engine.shared.machine.lock().unwrap().start_cleaning(CleanupId::new(1), running);

        assert_eq!(engine.clear_scan_cache(), Err(CommandError::Busy { running: Operation::Clean }));

        assert_eq!(*clears.lock().unwrap(), 0);
    }

    #[test]
    fn a_cache_that_cannot_be_emptied_is_a_storage_error_and_the_results_stay() {
        let module = TestModule::builder("alpha").category("alpha.caches", DangerLevel::Safe).folder("Caches");
        let walk = ScriptedWalk::new()
            .folder("Caches", "/home/Caches", bytes(1))
            .failing_clear(WalkError::ClearCache { kind: std::io::ErrorKind::PermissionDenied });
        let engine = Fixture::new(walk).module(module).engine();
        scan(&engine);

        assert_eq!(engine.clear_scan_cache(), Err(CommandError::Storage));

        assert_eq!(engine.finding(FindingId::new(1)).unwrap().module().as_str(), "alpha");
    }
}

mod positive {
    use super::*;

    #[test]
    fn it_clears_the_walks_cache_when_idle_and_keeps_the_results() {
        let module = TestModule::builder("alpha").category("alpha.caches", DangerLevel::Safe).folder("Caches");
        let walk = ScriptedWalk::new().folder("Caches", "/home/Caches", bytes(1));
        let clears = walk.clears();
        let engine = Fixture::new(walk).module(module).engine();
        scan(&engine);

        assert_eq!(engine.clear_scan_cache(), Ok(()));

        assert_eq!(*clears.lock().unwrap(), 1);
        assert_eq!(engine.finding(FindingId::new(1)).unwrap().module().as_str(), "alpha");
        assert_eq!(engine.overview().unwrap().totals.len(), 1);
    }
}
