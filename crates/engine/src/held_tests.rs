//! Tests of held findings: shown apart, in no total, claim, map, Apps line or whole-category plan, and planned only
//! when picked by id, at High.

use fresher_core::{
    BundleId, DangerLevel, EntryFacts, FindingOrder, FindingSet, FindingsQuery, HighLevel, Hold, Timestamp,
};

use crate::Engine;
use crate::testing::{Fixture, ScriptedWalk, TestModule, TestModuleBuilder, bytes, category, finding, scan};

/// The ids of the world's findings, in the order the module gives them.
const OLD: u32 = 1;
const NEW: u32 = 2;
const LOCKED: u32 = 3;
const NEWER: u32 = 4;

/// The newest time the scan saw of the held items.
const NEWEST: Timestamp = Timestamp::from_secs(1_700_000_000);

/// The app the held finding belongs to.
fn app() -> BundleId {
    BundleId::new("com.example.App").unwrap()
}

/// Module `alpha`, `alpha.temp` (Low): `/home/Old` (100 bytes) offered, `/home/New` (40, of the app) held back as
/// changed lately, `/home/Locked` (5, locked by the user) held back too, `/home/Newer` (20) held back as well.
fn alpha() -> TestModuleBuilder {
    TestModule::builder("alpha")
        .category("alpha.temp", DangerLevel::Low)
        .folder("Old")
        .folder("New")
        .folder("Locked")
        .folder("Newer")
        .quiet_on_match()
        .on_finish(|_, out| {
            let temp = category("alpha.temp", DangerLevel::Low);
            out.push(finding(&temp, "/home/Old", bytes(100)));
            out.push(finding(&temp, "/home/New", bytes(40)).for_app(app()).held(Hold::Recent, NEWEST));
            out.push(finding(&temp, "/home/Locked", bytes(5)).held(Hold::Recent, NEWEST));
            out.push(finding(&temp, "/home/Newer", bytes(20)).held(Hold::Recent, NEWEST));
            Ok(())
        })
}

/// The walk of the world: each finding's folder, the locked one locked by the user.
fn walk() -> ScriptedWalk {
    let locked = EntryFacts { user_immutable: true, ..EntryFacts::REMOVABLE };
    ScriptedWalk::new()
        .folder("Old", "/home/Old", bytes(100))
        .folder("New", "/home/New", bytes(40))
        .folder_with("Locked", "/home/Locked", bytes(5), locked)
        .folder("Newer", "/home/Newer", bytes(20))
}

/// The engine of `alpha` over `walk`, built with `high`, after one scan.
fn scanned_over(walk: ScriptedWalk, high: HighLevel) -> Engine {
    let engine = Fixture::new(walk).module(alpha()).high(high).engine();
    scan(&engine);
    engine
}

fn scanned(high: HighLevel) -> Engine {
    scanned_over(walk(), high)
}

/// The ids of the page of `set`.
fn page(engine: &Engine, set: FindingSet) -> Vec<u32> {
    let query = FindingsQuery::new(None, None, FindingOrder::Found, 0, 100).of_set(set);
    engine.findings(&query).unwrap().findings.iter().map(|finding| finding.id().get()).collect()
}

mod negative {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use fresher_core::{CommandError, FindingId, FindingSet, HighLevel, NodeKind, Removability, StateId, Timestamp};
    use fresher_testing::FixedDiskState;

    use super::{LOCKED, NEW, OLD, app, page, scanned, scanned_over, walk};
    use crate::cleanup::testing::{items, select};
    use crate::testing::bytes;

    #[test]
    fn a_held_finding_is_in_no_total_and_not_found() {
        let engine = scanned(HighLevel::Offered);

        let overview = engine.overview().unwrap();

        let totals: Vec<_> = overview.totals.iter().map(|total| (total.count, total.sizes)).collect();
        assert_eq!(totals, [(1, bytes(100))]);
        assert_eq!(overview.found, bytes(100));
    }

    #[test]
    fn a_removable_held_finding_is_not_in_unremovable() {
        let engine = scanned(HighLevel::Offered);

        let unremovable = engine.overview().unwrap().unremovable;

        // Only the locked one, which the app could not remove held or not.
        let counted: Vec<_> = unremovable.iter().map(|total| (total.removability, total.count)).collect();
        assert_eq!(counted, [(Removability::Locked, 1)]);
        assert_eq!(unremovable[0].sizes, bytes(5));
    }

    #[test]
    fn a_held_finding_is_not_explained_on_the_map() {
        let engine = scanned(HighLevel::Offered);

        let explained = engine.shared.results.lock().unwrap().explained_under(&[PathBuf::from("/home")]);

        assert_eq!(explained, [bytes(100)]);
    }

    #[test]
    fn a_held_finding_claims_no_path() {
        let walk = walk();
        let commits = walk.commits();

        scanned_over(walk, HighLevel::Offered);

        let commits = commits.lock().unwrap();
        let claimed: Vec<&PathBuf> = commits.iter().flatten().map(|claim| &claim.path).collect();
        assert_eq!(claimed, [&PathBuf::from("/home/Old")]);
    }

    #[test]
    fn a_held_path_hides_no_other_owner_with_high_withheld() {
        // Another category owns the held finding's folder in the committed state.
        let other = crate::testing::category("beta.logs", fresher_core::DangerLevel::Low).id();
        let nodes = [("/home", 165), ("/home/Old", 100), ("/home/New", 40), ("/home/Locked", 5), ("/home/Newer", 20)]
            .map(|(path, size)| (PathBuf::from(path), NodeKind::Folder, bytes(size)));
        let state = FixedDiskState::new(StateId::new(1), Timestamp::from_secs(0), nodes)
            .with_owner(Path::new("/home/New"), other);
        let engine = scanned_over(walk().committing(vec![Arc::new(state)]), HighLevel::Withheld);

        let committed = engine.shared.results.lock().unwrap().committed().unwrap();

        let node = committed.state.find(Path::new("/home/New")).unwrap();
        assert_eq!(committed.shares().kept_by(node), Some((other, bytes(40))));
    }

    #[test]
    fn a_held_finding_is_on_no_app_line() {
        let engine = scanned(HighLevel::Offered);

        let results = engine.shared.results.lock().unwrap();

        assert_eq!(results.shown_of_apps(), []);
        assert_eq!(results.app_categories(|id| *id == app()), std::collections::HashSet::new());
        assert_eq!(results.committed().unwrap().findings.len(), 0);
    }

    #[test]
    fn a_whole_category_plan_leaves_held_findings_out() {
        let engine = scanned(HighLevel::Offered);

        let plan = engine.prepare_cleanup(&select(&[], &[("alpha.temp", &[])])).unwrap();

        assert_eq!(items(&plan), [OLD]);
        assert_eq!(plan.summary.highest, fresher_core::DangerLevel::Low);
    }

    #[test]
    fn a_held_finding_is_not_on_the_offered_page() {
        let engine = scanned(HighLevel::Offered);

        assert_eq!(page(&engine, FindingSet::Offered), [OLD]);
    }

    #[test]
    fn a_held_finding_is_withheld_with_high() {
        let engine = scanned(HighLevel::Withheld);

        assert_eq!(page(&engine, FindingSet::HeldBack), Vec::<u32>::new());
        let id = FindingId::new(NEW);
        assert_eq!(engine.finding(id), Err(CommandError::UnknownFinding { id }));
        assert_eq!(engine.prepare_cleanup(&select(&[NEW], &[])), Err(CommandError::UnknownFinding { id }));
        assert_eq!(page(&engine, FindingSet::Unremovable), Vec::<u32>::new());
        assert!(engine.finding(FindingId::new(LOCKED)).is_err());
    }
}

mod positive {
    use fresher_core::{DangerLevel, FindingId, FindingSet, HighLevel, Hold, Removability};

    use super::{LOCKED, NEW, NEWER, OLD, page, scanned};
    use crate::cleanup::testing::{items, select};

    #[test]
    fn a_held_finding_is_on_the_held_back_page() {
        let engine = scanned(HighLevel::Offered);

        assert_eq!(page(&engine, FindingSet::HeldBack), [NEW, NEWER]);
        let held = engine.finding(FindingId::new(NEW)).unwrap();
        assert_eq!(held.finding().hold(), Some(Hold::Recent));
        assert_eq!(held.finding().changed_after(), Some(super::NEWEST));
        assert_eq!(held.finding().danger(), DangerLevel::High);
    }

    #[test]
    fn a_held_finding_picked_by_id_is_planned_at_high() {
        let engine = scanned(HighLevel::Offered);

        let plan = engine.prepare_cleanup(&select(&[NEW], &[])).unwrap();

        assert_eq!(items(&plan), [NEW]);
        assert_eq!(plan.summary.highest, DangerLevel::High);
    }

    #[test]
    fn a_whole_category_and_one_held_id_plan_the_offered_findings_and_only_that_held_one() {
        let engine = scanned(HighLevel::Offered);

        let plan = engine.prepare_cleanup(&select(&[NEW], &[("alpha.temp", &[])])).unwrap();

        // The other held finding, `NEWER`, stays out: a category picked whole never brings a held finding.
        assert_eq!(items(&plan), [OLD, NEW]);
        assert_eq!(plan.summary.highest, DangerLevel::High);
    }

    #[test]
    fn a_held_unremovable_finding_is_on_the_unremovable_page() {
        let engine = scanned(HighLevel::Offered);

        assert_eq!(page(&engine, FindingSet::Unremovable), [LOCKED]);
        let locked = engine.finding(FindingId::new(LOCKED)).unwrap();
        assert_eq!(locked.removability(), Removability::Locked);
    }
}
