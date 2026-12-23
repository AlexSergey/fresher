//! The progress of the item in hand on the bus, and the outcomes that go out with its end.

use std::path::PathBuf;
use std::sync::Arc;

use fresher_core::{
    CancelToken, Cleaner, CleanupContext, CleanupId, ConfirmedPlan, DangerLevel, Depth, Ended, Event, FindingId,
    ItemDone, ItemProgress, ItemStage, PlanItem, Protection, PutBackOutcome, Rehearsal, TrashState, TrashedItem,
};
use fresher_testing::FakeCleaner;

use crate::Engine;
use crate::cleanup::testing::{echo, scanned, select, wait_for_cleanup};
use crate::testing::{Fixture, ScriptedWalk, TestModule, bytes};

/// Four caches, acted on in the order of their ids.
fn fixture() -> Fixture {
    let walk = (1_u64..=4)
        .fold(ScriptedWalk::new(), |walk, n| walk.folder("Caches", &format!("/home/{n}/Caches"), bytes(10 - n)));
    Fixture::new(walk).module(TestModule::builder("alpha").category("alpha.caches", DangerLevel::Safe).folder("Caches"))
}

fn told(index: u32, seconds: u32) -> ItemProgress {
    ItemProgress { index, seconds, stage: ItemStage::Deleting { gone: 2, of: 9 } }
}

/// The events of a cleanup of the four caches.
fn clean(engine: &Engine) -> (CleanupId, Vec<Event>) {
    let events = engine.subscribe();
    let view = engine.prepare_cleanup(&select(&[1, 2, 3, 4], &[])).unwrap();
    let id = engine.confirm_cleanup(&echo(&view, "permanent")).unwrap();
    (id, wait_for_cleanup(&events))
}

/// What `events` say of the items, in order: `told <index>` for a progress, `ended <done> <items>` for outcomes.
fn story(events: &[Event]) -> Vec<String> {
    let line = |event: &Event| match event {
        Event::CleanupProgress { item, .. } => Some(format!("told {}", item.index)),
        Event::CleanupItems { done, items, .. } => Some(format!("ended {done} {}", items.len())),
        Event::CleanupFinished { .. } => Some("finished".to_owned()),
        _ => None,
    };
    events.iter().filter_map(line).collect()
}

/// A cleaner that ends its first item, tells a progress of the second from a scoped thread of its own, as the real one
/// does, and panics.
#[derive(Debug)]
struct TellingThenPanicking(FakeCleaner);

impl Cleaner for TellingThenPanicking {
    fn rehearse(&self, roots: &[PathBuf], items: &[PlanItem], cx: &CleanupContext<'_>, depth: Depth) -> Vec<Rehearsal> {
        self.0.rehearse(roots, items, cx, depth)
    }

    fn execute(
        &self,
        plan: ConfirmedPlan,
        cx: &CleanupContext<'_>,
        cancel: &CancelToken,
        progress: &(dyn Fn(ItemProgress) + Sync),
        out: &mut dyn FnMut(ItemDone),
    ) -> Ended {
        let mut done = Vec::new();
        self.0.execute(plan, cx, cancel, &|_| {}, &mut |item| done.push(item));
        out(done.remove(0));
        std::thread::scope(|scope| {
            scope.spawn(|| progress(told(1, 5)));
            crate::testing::panic_now("the cleaner panics after it told a progress")
        })
    }

    fn protection(&self) -> Protection {
        self.0.protection()
    }

    fn locate(&self, items: &[TrashedItem]) -> Vec<TrashState> {
        self.0.locate(items)
    }

    fn put_back(&self, item: &TrashedItem, cx: &CleanupContext<'_>) -> PutBackOutcome {
        self.0.put_back(item, cx)
    }
}

mod negative {
    use fresher_core::{ItemOutcome, SkipReason};
    use fresher_testing::MemoryCleanupJournal;

    use super::*;
    use crate::cleanup::testing::{items, left_out, report};
    use crate::testing::wait_until_idle;

    #[test]
    fn no_progress_follows_the_end_of_a_cleanup_whose_cleaner_panics() {
        let engine = scanned(fixture().cleaner(Arc::new(TellingThenPanicking(FakeCleaner::default()))));

        let (_, events) = clean(&engine);

        assert_eq!(story(&events), ["told 1", "ended 1 1", "finished"]);
        assert_eq!(report(&events).ended, Ended::Stopped);
    }

    #[test]
    fn the_item_in_hand_when_the_cleaner_panics_is_left_out_and_the_later_ones_are_not() {
        let engine = scanned(fixture().cleaner(Arc::new(TellingThenPanicking(FakeCleaner::default()))));
        clean(&engine);
        wait_until_idle(&engine);

        let view = engine.prepare_cleanup(&select(&[2, 3, 4], &[])).unwrap();

        assert_eq!(items(&view), [3, 4]);
        assert_eq!((left_out(&view), view.left_out[0].reason()), (vec![FindingId::new(2)], &SkipReason::Changed));
    }

    #[test]
    fn a_journal_that_fails_on_an_item_that_went_in_part_stops_with_the_item_in_the_report() {
        let stopped = ItemOutcome::PartlyDeleted { gone: 9 };
        let cleaner = FakeCleaner::default().ending(FindingId::new(1), stopped.clone());
        let engine = scanned(fixture().cleaner(Arc::new(cleaner)).journal(MemoryCleanupJournal::failing_after(1)));

        let (_, events) = clean(&engine);

        let report = report(&events);
        assert_eq!(report.ended, Ended::Stopped);
        assert_eq!((report.counts.partly, report.counts.not_reached), (1, 3));
        let first = events.iter().find_map(|event| match event {
            Event::CleanupItems { items, .. } => items.first().map(|item| item.outcome.clone()),
            _ => None,
        });
        assert_eq!(first, Some(stopped));
    }
}

mod positive {
    use super::*;

    #[test]
    fn a_progress_is_published_with_the_cleanups_id_as_told() {
        let cleaner = FakeCleaner::default().telling(FindingId::new(2), vec![told(1, 5), told(1, 6)]);
        let engine = scanned(fixture().cleaner(Arc::new(cleaner)));

        let (id, events) = clean(&engine);

        let progress: Vec<_> = events
            .iter()
            .filter_map(|event| match event {
                Event::CleanupProgress { cleanup, item } => Some((*cleanup, *item)),
                _ => None,
            })
            .collect();
        assert_eq!(progress, [(id, told(1, 5)), (id, told(1, 6))]);
    }

    #[test]
    fn the_end_of_a_told_item_goes_out_at_once_with_the_quick_ones_before_it() {
        let cleaner = FakeCleaner::default().telling(FindingId::new(3), vec![told(2, 5)]);
        let engine = scanned(fixture().cleaner(Arc::new(cleaner)));

        let (_, events) = clean(&engine);

        assert_eq!(story(&events), ["told 2", "ended 3 3", "ended 4 1", "finished"]);
    }
}
