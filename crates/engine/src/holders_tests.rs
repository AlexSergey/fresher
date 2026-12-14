//! Tests of the system's holders: the swap in use and a waiting macOS update, from what the system answers, and the
//! scan's `InsightsChanged` that carries them.

use fresher_core::{ByteSize, DiskSpace, Event, Insight, ModuleId, Neighbour, NeighbourRole, SystemError};
use fresher_testing::{FakeSwap, FakeVolumes};

use crate::testing::{Fixture, ScriptedWalk, TestModule};

const GIB: u64 = 1 << 30;

/// The start-up disk with an `Update` neighbour holding `update` bytes, when there is one.
fn boot(update: Option<u64>) -> DiskSpace {
    let mut space =
        FakeVolumes::disk("Macintosh HD", ByteSize::new(500 * GIB), ByteSize::new(14 * GIB), ByteSize::ZERO);
    space.neighbours = vec![
        Neighbour { name: "VM".into(), role: NeighbourRole::VirtualMemory, used: ByteSize::new(6 * GIB) },
        Neighbour { name: "Preboot".into(), role: NeighbourRole::System, used: ByteSize::new(9 * GIB) },
    ];
    if let Some(update) = update {
        let update = Neighbour { name: "Update".into(), role: NeighbourRole::System, used: ByteSize::new(update) };
        space.neighbours.push(update);
    }
    space
}

/// The swap as a system that cannot say answers it.
fn unreadable() -> Result<ByteSize, SystemError> {
    Err(SystemError { reason: "no counter".into() })
}

/// Each holder as (identity, size in bytes).
fn named(holders: &[Insight]) -> Vec<(&str, u64)> {
    holders.iter().map(|holder| (holder.identity(), holder.size().bytes())).collect()
}

/// The engine of one module `alpha` over a walk of the fixture home on `boot`, with `swap` in use.
fn engine(walk: ScriptedWalk, swap: FakeSwap, boot: DiskSpace) -> crate::Engine {
    Fixture::new(walk)
        .module(TestModule::builder("alpha"))
        .swap(swap)
        .volumes(FakeVolumes::default().with_space("/home", boot))
        .engine()
}

/// The insights of every `InsightsChanged` in `events`, with their module.
fn changed(events: &[Event]) -> Vec<(ModuleId, Vec<Insight>)> {
    let changed = events.iter().filter_map(|event| match event {
        Event::InsightsChanged { module, insights, .. } => Some((*module, insights.clone())),
        _ => None,
    });
    changed.collect()
}

mod negative {
    use fresher_core::{ByteSize, WalkError};
    use fresher_testing::FakeSwap;

    use super::{GIB, boot, changed, engine, unreadable};
    use crate::holders::{SWAP_FLOOR, UPDATE_FLOOR, system_holders};
    use crate::testing::{ScriptedWalk, scan};

    #[test]
    fn no_swap_under_the_floor() {
        let under = ByteSize::new(SWAP_FLOOR.bytes() - 1);

        assert_eq!(system_holders(Ok(under), None), []);
        assert_eq!(system_holders(Ok(ByteSize::ZERO), None), []);
    }

    #[test]
    fn an_unreadable_swap_is_no_holder() {
        assert_eq!(system_holders(unreadable(), None), []);
    }

    #[test]
    fn no_update_volume_is_no_holder() {
        assert_eq!(system_holders(unreadable(), Some(&boot(None))), []);
    }

    #[test]
    fn a_small_update_volume_is_no_holder() {
        // What this Mac's `Update` volume held with no update staged: 22 MiB.
        assert_eq!(system_holders(unreadable(), Some(&boot(Some(22 << 20)))), []);
        assert_eq!(system_holders(unreadable(), Some(&boot(Some(UPDATE_FLOOR.bytes() - 1)))), []);
    }

    #[test]
    fn holders_of_another_scan_are_ignored() {
        let mut results = crate::results::Results::new(crate::withheld::Withheld::offered());
        let volumes = crate::storage::roots::RootVolumes::default();
        results.begin(fresher_core::ScanId::new(2), &[], &[], volumes, 0);
        let holders = system_holders(Ok(ByteSize::new(5 * GIB)), None);

        results.replace_insights(fresher_core::ScanId::new(1), fresher_core::ModuleId::system(), holders);

        assert_eq!(results.suggestions(None, ByteSize::ZERO), []);
    }

    #[test]
    fn a_stopped_scan_sends_no_holders() {
        let root = WalkError::RootUnreadable { index: 0, kind: std::io::ErrorKind::NotFound };
        let walk = ScriptedWalk::new().failing(root);
        let engine = engine(walk, FakeSwap::used(ByteSize::new(5 * GIB)), boot(Some(2 * GIB)));

        let events = scan(&engine);

        assert_eq!(changed(&events), []);
        assert_eq!(engine.overview().unwrap().suggestions, []);
    }
}

mod positive {
    use fresher_core::{ByteSize, Event, ModuleId, SuggestionSection};
    use fresher_testing::FakeSwap;

    use super::{GIB, boot, changed, engine, named, unreadable};
    use crate::holders::{SWAP_FLOOR, UPDATE_FLOOR, system_holders};
    use crate::testing::{ScriptedWalk, scan};

    #[test]
    fn swap_in_use_is_a_holder_with_its_place() {
        let holders = system_holders(Ok(ByteSize::new(5 * GIB)), None);

        assert_eq!(named(&holders), [("swap", 5 * GIB)]);
        let swap = &holders[0];
        assert_eq!(swap.section(), fresher_core::InsightSection::Holder);
        assert_eq!(swap.title().key().as_str(), "core.holder.swap.title");
        assert_eq!(swap.place().unwrap().key().as_str(), "core.holder.swap.place");
        assert_eq!(swap.figures()[0].size, ByteSize::new(5 * GIB));
        assert_eq!(named(&system_holders(Ok(SWAP_FLOOR), None)), [("swap", SWAP_FLOOR.bytes())]);
    }

    #[test]
    fn a_large_update_volume_is_a_pending_update() {
        let holders = system_holders(unreadable(), Some(&boot(Some(3 * GIB))));

        assert_eq!(named(&holders), [("pending-update", 3 * GIB)]);
        assert_eq!(holders[0].place().unwrap().key().as_str(), "core.holder.update.place");
        let both = system_holders(Ok(ByteSize::new(2 * GIB)), Some(&boot(Some(UPDATE_FLOOR.bytes()))));
        assert_eq!(named(&both), [("swap", 2 * GIB), ("pending-update", UPDATE_FLOOR.bytes())]);
    }

    #[test]
    fn holders_come_before_the_coverage() {
        let engine = engine(ScriptedWalk::new(), FakeSwap::used(ByteSize::new(5 * GIB)), boot(Some(2 * GIB)));

        let events = scan(&engine);

        let position = |wanted: fn(&Event) -> bool| events.iter().position(wanted).unwrap();
        let finished = position(|event| matches!(event, Event::ModuleFinished { .. }));
        let holders = position(|event| matches!(event, Event::InsightsChanged { .. }));
        let coverage = position(|event| matches!(event, Event::ScanCoverage { .. }));
        assert!(finished < holders && holders < coverage, "{events:?}");
        let changed = changed(&events);
        assert_eq!(changed.len(), 1);
        assert_eq!(changed[0].0, ModuleId::system());
        assert_eq!(named(&changed[0].1), [("swap", 5 * GIB), ("pending-update", 2 * GIB)]);
        let suggestions = engine.overview().unwrap().suggestions;
        let holder = suggestions.iter().find(|total| total.section == SuggestionSection::Holder).unwrap();
        assert_eq!((holder.lines, holder.sizes.allocated.bytes()), (2, 7 * GIB));
    }
}
