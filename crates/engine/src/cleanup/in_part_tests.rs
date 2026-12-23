//! What stays after an item went in part: its finding, never planned again before a new scan, never counted as cleaned.

use std::path::PathBuf;
use std::sync::Arc;

use fresher_core::{
    CleanupId, CleanupPlanView, DangerLevel, Event, FindingId, ItemOutcome, NewFinding, Removal, SkipReason, Subject,
    Timestamp,
};
use fresher_testing::FakeCleaner;

use crate::Engine;
use crate::cleanup::testing::{echo, items, scanned, select, wait_for_cleanup};
use crate::testing::{Fixture, ScriptedWalk, TestModule, bytes, category, text, together};

/// `/home/b/Caches`, which goes in part.
const STOPPED: u32 = 2;
/// `/home/b/Caches/x/Caches`, inside it.
const INSIDE: u32 = 3;
/// `/home/b/Caches-old`, whose name only starts the same.
const NEIGHBOUR: u32 = 4;

/// Module `alpha` finds, as findings 1 to 4: `/home/a/Caches` (10 bytes), [`STOPPED`] (30), [`INSIDE`] (5) and
/// [`NEIGHBOUR`] (7).
fn fixture() -> Fixture {
    let walk = ScriptedWalk::new()
        .folder("Caches", "/home/a/Caches", bytes(10))
        .folder("Caches", "/home/b/Caches", bytes(30))
        .folder("Caches", "/home/b/Caches/x/Caches", bytes(5))
        .folder("Caches", "/home/b/Caches-old", bytes(7));
    Fixture::new(walk).module(TestModule::builder("alpha").category("alpha.caches", DangerLevel::Safe).folder("Caches"))
}

/// An engine after a scan of [`fixture`] and a permanent delete of [`STOPPED`] that ended as `outcome`; the cleanup's
/// events.
fn stopped(outcome: ItemOutcome) -> (Engine, Vec<Event>) {
    let cleaner = FakeCleaner::default().ending(FindingId::new(STOPPED), outcome);
    let engine = scanned(fixture().cleaner(Arc::new(cleaner)));
    let (_, events) = clean(&engine, STOPPED, "permanent");
    (engine, events)
}

fn clean(engine: &Engine, finding: u32, method: &str) -> (CleanupId, Vec<Event>) {
    let events = engine.subscribe();
    let view = engine.prepare_cleanup(&select(&[finding], &[])).unwrap();
    let id = engine.confirm_cleanup(&echo(&view, method)).unwrap();
    (id, wait_for_cleanup(&events))
}

/// The findings `view` leaves out, each with its reason, by id.
fn left_out(view: &CleanupPlanView) -> Vec<(u32, SkipReason)> {
    let mut left: Vec<_> = view.left_out.iter().map(|left| (left.finding().get(), left.reason().clone())).collect();
    left.sort_by_key(|(id, _)| *id);
    left
}

/// Everything that goes in part: a stop, and a failure part way.
fn in_part() -> [ItemOutcome; 3] {
    [
        ItemOutcome::PartlyDeleted { gone: 9 },
        ItemOutcome::PartlyMoved { gone: 2 },
        ItemOutcome::Failed { reason: fresher_core::Failure::DeletePartlyFailed.text() },
    ]
}

mod negative {
    use fresher_core::{Completeness, Sizes};

    use super::*;
    use crate::cleanup::cleanups_since;
    use crate::cleanup::testing::report;
    use crate::settings::Ignored;

    #[test]
    fn it_stays_in_the_results_and_counts_as_nothing_removed() {
        for outcome in in_part() {
            let (engine, events) = stopped(outcome.clone());

            assert!(engine.finding(FindingId::new(STOPPED)).is_ok(), "{outcome:?}");
            assert!(engine.finding(FindingId::new(INSIDE)).is_ok(), "{outcome:?}");
            assert!(!events.iter().any(|event| matches!(event, Event::FindingsRemoved { .. })), "{outcome:?}");
            let report = report(&events);
            // A stop makes the total of its way a lower bound; no bytes are counted for either.
            let at_least_nothing = Sizes { completeness: Completeness::Partial, ..Sizes::ZERO };
            let totals = match outcome {
                ItemOutcome::PartlyDeleted { .. } => (Sizes::ZERO, at_least_nothing),
                ItemOutcome::PartlyMoved { .. } => (at_least_nothing, Sizes::ZERO),
                _ => (Sizes::ZERO, Sizes::ZERO),
            };
            assert_eq!((report.moved, report.deleted), totals, "{outcome:?}");
            assert!(engine.overview().unwrap().last_scan.unwrap().changed_since.is_some());
        }
    }

    #[test]
    fn it_gives_the_history_no_cleanup_to_come_back_from() {
        for outcome in in_part() {
            let (engine, _) = stopped(outcome.clone());
            let ports = engine.shared.cleanup.as_ref().unwrap();

            let cleanups = cleanups_since(ports, Timestamp::from_secs(0), &Ignored::default());

            assert_eq!(cleanups, [], "{outcome:?}");
        }
    }

    #[test]
    fn it_is_left_out_of_every_plan_until_a_new_scan() {
        for outcome in in_part() {
            let (engine, _) = stopped(outcome.clone());

            let alone = engine.prepare_cleanup(&select(&[STOPPED], &[])).unwrap();
            let inside = engine.prepare_cleanup(&select(&[INSIDE], &[])).unwrap();
            let whole = engine.prepare_cleanup(&select(&[], &[("alpha.caches", &[])])).unwrap();

            assert_eq!((items(&alone), left_out(&alone)), (vec![], vec![(STOPPED, SkipReason::Changed)]));
            assert_eq!((items(&inside), left_out(&inside)), (vec![], vec![(INSIDE, SkipReason::Changed)]));
            assert_eq!(items(&whole), [1, NEIGHBOUR], "{outcome:?}");
            assert_eq!(left_out(&whole), [(STOPPED, SkipReason::Changed), (INSIDE, SkipReason::Changed)]);
        }
    }

    #[test]
    fn the_parts_left_of_an_item_of_several_paths_are_left_out() {
        let outcomes = [
            FakeCleaner::default().ending(FindingId::new(4), ItemOutcome::PartlyMoved { gone: 1 }),
            FakeCleaner::default().partly(FindingId::new(4), 1),
        ];
        for cleaner in outcomes {
            let models = category("alpha.models", DangerLevel::Medium);
            let walk = ScriptedWalk::new()
                .folder("layer", "/home/models/m", bytes(1))
                .folder("layer", "/home/blobs/a", bytes(1))
                .folder("layer", "/home/blobs/c", bytes(1));
            let module = TestModule::builder("alpha")
                .category("alpha.files", DangerLevel::Safe)
                .category("alpha.models", DangerLevel::Medium)
                .folder("layer")
                .on_finish(move |_, out| {
                    out.push(together(&models, &["/home/models/m", "/home/blobs/a"], bytes(2)));
                    Ok(())
                });
            let engine = scanned(Fixture::new(walk).module(module).cleaner(Arc::new(cleaner)));

            let (_, events) = clean(&engine, 4, "trash");
            let view = engine.prepare_cleanup(&select(&[2, 3], &[])).unwrap();

            let removed = events.iter().find_map(|event| match event {
                Event::FindingsRemoved { findings, .. } => Some(findings.clone()),
                _ => None,
            });
            assert_eq!(removed, Some([1, 4].map(FindingId::new).to_vec()), "what was at the part that went");
            assert_eq!((items(&view), left_out(&view)), (vec![3], vec![(2, SkipReason::Changed)]));
        }
    }
}

mod positive {
    use fresher_core::{PutBackOutcome, RecordedOutcome, TrashState};

    use super::*;
    use crate::testing::scan;

    #[test]
    fn a_new_scan_offers_it_again() {
        let (engine, _) = stopped(ItemOutcome::PartlyDeleted { gone: 9 });

        scan(&engine);
        let view = engine.prepare_cleanup(&select(&[], &[("alpha.caches", &[])])).unwrap();

        // The new scan numbers its four findings from 5, and the one inside goes with the folder.
        assert_eq!(items(&view), [6, 5, 8]);
        assert_eq!(left_out(&view), [(7, SkipReason::Covered)]);
    }

    #[test]
    fn an_item_nothing_of_which_went_is_offered_again() {
        let (engine, _) = stopped(ItemOutcome::Skipped { reason: SkipReason::Grown });

        let view = engine.prepare_cleanup(&select(&[STOPPED], &[])).unwrap();

        assert_eq!((items(&view), left_out(&view)), (vec![STOPPED], vec![]));
    }

    #[test]
    fn a_folder_emptied_in_part_puts_back_every_entry_that_went() {
        let folder = PathBuf::from("/home/Emptied");
        let caches = category("alpha.caches", DangerLevel::Safe);
        let module = TestModule::builder("alpha").walking().category("alpha.caches", DangerLevel::Safe).on_finish(
            move |_, out| {
                out.push(NewFinding::new(
                    &caches,
                    "emptied",
                    Subject::Path(folder.clone()),
                    bytes(9),
                    text("test.finding.title"),
                    text("test.finding.reason"),
                    Removal::EmptyFolder(folder.clone()),
                ));
                Ok(())
            },
        );
        let stopped = ItemOutcome::PartlyMoved { gone: 2 };
        let cleaner = Arc::new(FakeCleaner::default().ending(FindingId::new(1), stopped));
        let walk = ScriptedWalk::new().walked(&["/home/Emptied"]);
        let engine = scanned(Fixture::new(walk).module(module).cleaner(Arc::clone(&cleaner)));
        let (id, _) = clean(&engine, 1, "trash");
        let before = engine.cleanup(id).unwrap();

        let report = engine.put_back(id, None).unwrap();

        assert_eq!(before.items[0].outcome, RecordedOutcome::PartlyMoved { gone: 2 });
        assert_eq!((before.items[0].trash, before.summary.in_trash), (Some(TrashState::InTrash), 1));
        assert_eq!(report.items.iter().map(|item| item.outcome).collect::<Vec<_>>(), [PutBackOutcome::PutBack]);
        assert_eq!(cleaner.put_backs_tried(), ["/fake-trash/0-0", "/fake-trash/0-1"].map(PathBuf::from));
        assert_eq!(engine.cleanup(id).unwrap().summary.in_trash, 0);
    }
}
