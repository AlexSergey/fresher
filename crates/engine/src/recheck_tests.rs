//! Tests of Check again: a module's insights described anew only on the user's press, never a finding or a left-out.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use fresher_core::{ByteSize, CategoryId, DangerLevel, Event, Insight, InsightPart, LeftOutItem, ModuleId, TextKey};

use crate::testing::{TestModule, TestModuleBuilder, bytes, text};

/// A tool insight called `identity` of `size` bytes, with one part at `danger`.
fn insight(identity: &str, size: u64, danger: DangerLevel) -> Insight {
    let part = InsightPart {
        label: text("alpha.insight.part"),
        size: ByteSize::new(size),
        detail: text("alpha.insight.detail"),
        effect: text("alpha.insight.effect"),
        danger,
        command: None,
    };
    Insight::new(identity, text("alpha.insight.title"), text("alpha.insight.summary"), vec![], vec![part], vec![])
        .unwrap()
        .with_size(ByteSize::new(size))
}

/// Module `alpha` that rechecks: its scan describes `orbstack` of 1 byte; each check again describes it with the
/// size `size` holds, and counts the checks in `checks`.
fn rechecking(size: &Arc<AtomicU64>, checks: &Arc<AtomicU64>) -> TestModuleBuilder {
    let (size, checks) = (Arc::clone(size), Arc::clone(checks));
    TestModule::builder("alpha")
        .on_finish(|_, out| {
            out.describe(insight("orbstack", 1, DangerLevel::Safe));
            Ok(())
        })
        .on_recheck(move |_, out| {
            checks.fetch_add(1, Ordering::SeqCst);
            out.describe(insight("orbstack", size.load(Ordering::SeqCst), DangerLevel::Safe));
            Ok(())
        })
}

/// A left-out of `alpha.temp` at `/home/Left`.
fn left_out() -> LeftOutItem {
    let module = ModuleId::new("alpha").unwrap();
    LeftOutItem {
        category: CategoryId::new(module, "alpha.temp").unwrap(),
        reason: TextKey::new("alpha.left-out.open").unwrap(),
        sizes: bytes(7),
        path: "/home/Left".into(),
        title: text("alpha.finding.title"),
        subject: None,
    }
}

/// The `InsightsChanged` of module `module` in `events`, as (identity, size) per insight.
fn changed(events: &[Event], module: &str) -> Vec<Vec<(String, u64)>> {
    let lines = |insights: &[Insight]| -> Vec<(String, u64)> {
        insights.iter().map(|insight| (insight.identity().to_owned(), insight.size().bytes())).collect()
    };
    events
        .iter()
        .filter_map(|event| match event {
            Event::InsightsChanged { module: id, insights, .. } if id.as_str() == module => Some(lines(insights)),
            _ => None,
        })
        .collect()
}

mod negative {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    use fresher_core::{CommandError, DangerLevel, Event, Operation, SuggestionSection};

    use super::{changed, insight, left_out, rechecking};
    use crate::testing::{Fixture, ScriptedWalk, TestModule, bytes, scan};

    #[test]
    fn check_insights_is_refused_while_scanning() {
        let (size, checks) = (Arc::new(AtomicU64::new(5)), Arc::new(AtomicU64::new(0)));
        let (walk, gate) = ScriptedWalk::held();
        gate.release();
        let engine = Fixture::new(walk).module(rechecking(&size, &checks)).engine();
        scan(&engine);
        gate.close();
        let events = engine.subscribe();
        engine.start_scan(crate::ScanMode::Auto).unwrap();
        while !matches!(events.recv_timeout(Duration::from_secs(10)).unwrap(), Event::ScanStarted { .. }) {}

        assert_eq!(engine.check_insights("alpha"), Err(CommandError::Busy { running: Operation::Scan }));
        assert_eq!(checks.load(Ordering::SeqCst), 0);
        engine.cancel_scan().unwrap();
        gate.release();
    }

    #[test]
    fn check_insights_is_refused_before_any_scan() {
        let (size, checks) = (Arc::new(AtomicU64::new(5)), Arc::new(AtomicU64::new(0)));
        let engine = Fixture::new(ScriptedWalk::new()).module(rechecking(&size, &checks)).engine();

        assert_eq!(engine.check_insights("alpha"), Err(CommandError::NoScan));
        assert_eq!(checks.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn check_insights_is_refused_for_a_module_that_does_not_recheck() {
        let module = TestModule::builder("alpha").on_finish(|_, out| {
            out.describe(insight("orbstack", 1, DangerLevel::Safe));
            Ok(())
        });
        let engine = Fixture::new(ScriptedWalk::new()).module(module).engine();
        scan(&engine);

        assert_eq!(engine.check_insights("alpha"), Err(CommandError::UnknownModule { id: "alpha".into() }));
    }

    #[test]
    fn check_insights_is_refused_for_an_unknown_module() {
        let (size, checks) = (Arc::new(AtomicU64::new(5)), Arc::new(AtomicU64::new(0)));
        let engine = Fixture::new(ScriptedWalk::new()).module(rechecking(&size, &checks)).engine();
        scan(&engine);

        for id in ["gamma", "core", "Alpha"] {
            assert_eq!(engine.check_insights(id), Err(CommandError::UnknownModule { id: id.into() }), "{id}");
        }
        assert_eq!(checks.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_recheck_never_adds_a_finding() {
        let module = TestModule::builder("alpha")
            .category("alpha.temp", DangerLevel::Low)
            .problems(&["alpha.left-out.open"])
            .walking()
            .on_finish(|_, out| {
                out.describe(insight("orbstack", 1, DangerLevel::Safe));
                Ok(())
            })
            .on_recheck(|_, out| {
                out.push(crate::testing::finding(
                    &crate::testing::category("alpha.temp", DangerLevel::Low),
                    "/home/walked",
                    bytes(9),
                ));
                out.left_out(left_out());
                out.describe(insight("orbstack", 3, DangerLevel::Safe));
                Ok(())
            });
        let engine = Fixture::new(ScriptedWalk::new().walked(&["/home/walked"])).module(module).engine();
        scan(&engine);
        let before = engine.overview().unwrap();
        let events = engine.subscribe();

        engine.check_insights("alpha").unwrap();

        let after = engine.overview().unwrap();
        assert_eq!(after.found, before.found);
        assert_eq!(after.totals, before.totals);
        assert_eq!(after.totals, []);
        assert_eq!(after.suggestions.iter().filter(|total| total.section != SuggestionSection::Tool).count(), 0);
        let sent: Vec<Event> = events.try_iter().collect();
        assert!(sent.iter().all(|event| matches!(event, Event::InsightsChanged { .. })), "{sent:?}");
        assert_eq!(changed(&sent, "alpha"), [vec![("orbstack".to_owned(), 3)]]);
    }

    #[test]
    fn a_module_that_described_nothing_is_not_checked_again() {
        let checks = Arc::new(AtomicU64::new(0));
        let counted = Arc::clone(&checks);
        let module = TestModule::builder("alpha").on_recheck(move |_, out| {
            counted.fetch_add(1, Ordering::SeqCst);
            out.describe(insight("orbstack", 3, DangerLevel::Safe));
            Ok(())
        });
        let engine = Fixture::new(ScriptedWalk::new()).module(module).engine();
        scan(&engine);
        let events = engine.subscribe();

        assert_eq!(engine.check_insights("alpha"), Ok(()));
        assert_eq!(checks.load(Ordering::SeqCst), 0);
        assert_eq!(events.try_iter().count(), 0);
    }

    #[test]
    fn a_failed_recheck_keeps_the_insights() {
        let module = TestModule::builder("alpha")
            .problems(&["alpha.error.broken"])
            .on_finish(|_, out| {
                out.describe(insight("orbstack", 1, DangerLevel::Safe));
                Ok(())
            })
            .on_recheck(|_, out| {
                out.describe(insight("orbstack", 3, DangerLevel::Safe));
                Err(fresher_core::ModuleError::Failed { reason: crate::testing::text("alpha.error.broken") })
            });
        let engine = Fixture::new(ScriptedWalk::new()).module(module).engine();
        scan(&engine);
        let before = engine.overview().unwrap().suggestions;
        let events = engine.subscribe();

        assert_eq!(engine.check_insights("alpha"), Ok(()));

        assert_eq!(engine.overview().unwrap().suggestions, before);
        assert_eq!(events.try_iter().count(), 0);
    }

    #[test]
    fn a_withheld_level_s_part_is_left_out() {
        let module = TestModule::builder("alpha")
            .on_finish(|_, out| {
                out.describe(insight("orbstack", 1, DangerLevel::Safe));
                Ok(())
            })
            .on_recheck(|_, out| {
                out.describe(insight("orbstack", 3, DangerLevel::High));
                Ok(())
            });
        let engine = Fixture::new(ScriptedWalk::new()).module(module).high(fresher_core::HighLevel::Withheld).engine();
        scan(&engine);
        let events = engine.subscribe();

        engine.check_insights("alpha").unwrap();

        let sent: Vec<Event> = events.try_iter().collect();
        let parts: Vec<usize> = sent
            .iter()
            .filter_map(|event| match event {
                Event::InsightsChanged { insights, .. } => Some(insights[0].parts().len()),
                _ => None,
            })
            .collect();
        assert_eq!(parts, [0]);
    }
}

mod positive {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};

    use fresher_core::{Event, SuggestionSection};

    use super::{changed, rechecking};
    use crate::testing::{Fixture, ScriptedWalk, scan};

    #[test]
    fn a_recheck_replaces_the_modules_insights_and_sends_them() {
        let (size, checks) = (Arc::new(AtomicU64::new(5)), Arc::new(AtomicU64::new(0)));
        let engine = Fixture::new(ScriptedWalk::new()).module(rechecking(&size, &checks)).engine();
        let scanned = scan(&engine);
        let scan_id = engine.overview().unwrap().last_scan.unwrap().scan;
        let events = engine.subscribe();

        engine.check_insights("alpha").unwrap();

        assert_eq!(checks.load(Ordering::SeqCst), 1);
        assert_eq!(changed(&scanned, "alpha"), Vec::<Vec<(String, u64)>>::new());
        let sent: Vec<Event> = events.try_iter().collect();
        assert_eq!(changed(&sent, "alpha"), [vec![("orbstack".to_owned(), 5)]]);
        assert!(matches!(sent.as_slice(), [Event::InsightsChanged { scan, .. }] if *scan == scan_id));
    }

    #[test]
    fn the_overview_sums_the_new_insights() {
        let (size, checks) = (Arc::new(AtomicU64::new(5)), Arc::new(AtomicU64::new(0)));
        let engine = Fixture::new(ScriptedWalk::new()).module(rechecking(&size, &checks)).engine();
        scan(&engine);
        let tool = |engine: &crate::Engine| {
            let suggestions = engine.overview().unwrap().suggestions;
            let tool = suggestions.iter().find(|total| total.section == SuggestionSection::Tool);
            tool.map(|total| (total.lines, total.sizes.allocated.bytes()))
        };
        assert_eq!(tool(&engine), Some((1, 1)));

        engine.check_insights("alpha").unwrap();
        assert_eq!(tool(&engine), Some((1, 5)));

        size.store(8, Ordering::SeqCst);
        engine.check_insights("alpha").unwrap();
        assert_eq!(tool(&engine), Some((1, 8)));
    }
}
