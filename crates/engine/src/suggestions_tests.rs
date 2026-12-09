//! Tests of the overview's suggestions: per section, the lines Suggestions draws and their sizes, apart from `found`.

use fresher_core::{
    ByteSize, CategoryId, FindingSink, Insight, LeftOutItem, LeftOutKind, ModuleId, SuggestionSection, Text, TextKey,
    Timestamp,
};

use crate::Engine;
use crate::testing::{Fixture, ScriptedWalk, TestModule, TestModuleBuilder, bytes, scan, text};

/// The reasons module `alpha` declares, with the kind of each.
const STEP: &str = "alpha.left-out.open";
const RECENT: &str = "alpha.left-out.recent";
const KEPT: &str = "alpha.left-out.current";
const ADMIN: &str = "alpha.left-out.system";
const LOCKED: &str = "alpha.left-out.locked";

/// The newest time the scan saw of the held items.
const NEWEST: Timestamp = Timestamp::from_secs(1_700_000_000);

/// A left-out of `size` bytes of `category` (of `alpha`) for `reason`, at `/home/Left/<size>`.
fn item(category: &'static str, reason: &str, size: u64) -> LeftOutItem {
    let module = ModuleId::new("alpha").unwrap();
    LeftOutItem {
        category: CategoryId::new(module, category).unwrap(),
        reason: TextKey::new(reason).unwrap(),
        sizes: bytes(size),
        path: format!("/home/Left/{size}").into(),
        title: Text::new(TextKey::new("alpha.finding.title").unwrap()),
        subject: None,
    }
}

/// An insight called `identity` of `size` bytes, of a tool unless it is a holder.
fn insight(identity: &str, size: u64, holder: bool) -> Insight {
    let insight =
        Insight::new(identity, text("alpha.insight.title"), text("alpha.insight.summary"), vec![], vec![], vec![])
            .unwrap()
            .with_size(ByteSize::new(size));
    if holder { insight.holder(text("alpha.insight.place")) } else { insight }
}

/// Module `alpha` (`alpha.temp` and `alpha.logs`, both Low) that declares every reason above with its kind, finds
/// in `finish` what `finish` says, about the walk's entries.
fn alpha(finish: impl Fn(&mut dyn FindingSink) + Send + Sync + 'static) -> TestModuleBuilder {
    TestModule::builder("alpha")
        .category("alpha.temp", fresher_core::DangerLevel::Low)
        .category("alpha.logs", fresher_core::DangerLevel::Low)
        .problems(&[STEP, RECENT, KEPT, ADMIN, LOCKED])
        .kinds(&[
            (RECENT, LeftOutKind::Recent),
            (KEPT, LeftOutKind::Kept),
            (ADMIN, LeftOutKind::NeedsAdministrator),
            (LOCKED, LeftOutKind::Locked),
        ])
        .walking()
        .on_finish(move |_, out| {
            finish(out);
            Ok(())
        })
}

/// A finding of `alpha.temp` about `path` of `size` bytes.
fn temp(path: &str, size: u64) -> fresher_core::NewFinding {
    crate::testing::finding(&crate::testing::category("alpha.temp", fresher_core::DangerLevel::Low), path, bytes(size))
}

/// The engine of `module` over `walk`, after one scan.
fn scanned_over(walk: ScriptedWalk, module: TestModuleBuilder) -> Engine {
    let engine = Fixture::new(walk).module(module).engine();
    scan(&engine);
    engine
}

/// The engine of `module` over a walk of `paths`, after one scan.
fn scanned(paths: &[&str], module: TestModuleBuilder) -> Engine {
    scanned_over(ScriptedWalk::new().walked(paths), module)
}

/// Each section of the overview's suggestions as (section, lines, allocated bytes).
fn sections(engine: &Engine) -> Vec<(SuggestionSection, u32, u64)> {
    let suggestions = engine.overview().unwrap().suggestions;
    suggestions.iter().map(|total| (total.section, total.lines, total.sizes.allocated.bytes())).collect()
}

/// The sections `results` sums under `coverage`.
fn of_coverage(coverage: &fresher_core::Coverage) -> Vec<(SuggestionSection, u32, u64)> {
    let results = crate::results::Results::new(crate::withheld::Withheld::offered());
    let suggestions = results.suggestions(Some(coverage));
    suggestions.iter().map(|total| (total.section, total.lines, total.sizes.allocated.bytes())).collect()
}

mod negative {
    use fresher_core::{
        Access, Capability, Coverage, GuardedFolder, Hold, IgnoreTarget, NotEntered, SuggestionSection, ToolId,
        Unreadable, UnreadableCount,
    };

    use std::sync::atomic::{AtomicBool, Ordering};

    use fresher_core::EntryFacts;

    use super::{KEPT, NEWEST, STEP, alpha, insight, item, of_coverage, scanned, scanned_over, sections, temp};
    use crate::testing::{Fixture, ScriptedWalk, scan};

    #[test]
    fn nothing_before_a_scan() {
        let engine =
            Fixture::new(ScriptedWalk::new()).module(alpha(|out| out.left_out(item("alpha.temp", STEP, 3)))).engine();

        assert_eq!(sections(&engine), []);
        assert_eq!(engine.overview().unwrap().suggestions_total, fresher_core::SuggestionsTotal::ZERO);
    }

    #[test]
    fn a_kept_count_is_in_no_section() {
        let engine = scanned(&[], alpha(|out| out.left_out(item("alpha.temp", KEPT, 3))));

        assert_eq!(sections(&engine), []);
    }

    #[test]
    fn an_ignored_category_leaves_its_lines_out() {
        let engine = scanned(
            &[],
            alpha(|out| {
                out.left_out(item("alpha.temp", STEP, 3));
                out.left_out(item("alpha.logs", STEP, 5));
            }),
        );
        assert_eq!(sections(&engine), [(SuggestionSection::Step, 2, 8)]);

        engine.ignore(&IgnoreTarget::Category { category: "alpha.temp".into() }).unwrap();

        assert_eq!(sections(&engine), [(SuggestionSection::Step, 1, 5)]);
    }

    #[test]
    fn a_hidden_module_leaves_its_lines_and_insights_out() {
        let engine = scanned(
            &["/home/New"],
            alpha(|out| {
                out.left_out(item("alpha.temp", STEP, 3));
                out.push(temp("/home/New", 40).held(Hold::Recent, NEWEST));
                out.describe(insight("docker", 1_000, false));
                out.describe(insight("photos", 2_000, true));
            }),
        );
        assert_eq!(sections(&engine).len(), 4);

        engine.ignore(&IgnoreTarget::Module { module: "alpha".into() }).unwrap();

        assert_eq!(sections(&engine), []);
    }

    #[test]
    fn a_held_finding_is_not_in_found_but_in_held_back() {
        let engine = scanned(
            &["/home/Old", "/home/New"],
            alpha(|out| {
                out.push(temp("/home/Old", 100));
                out.push(temp("/home/New", 40).held(Hold::Recent, NEWEST));
            }),
        );

        assert_eq!(engine.overview().unwrap().found.allocated.bytes(), 100);
        assert_eq!(sections(&engine), [(SuggestionSection::HeldBack, 1, 40)]);
    }

    #[test]
    fn a_not_applicable_capability_is_no_step() {
        let not_entered = vec![
            NotEntered { capability: Capability::Folder(GuardedFolder::Desktop), access: Access::NotApplicable },
            NotEntered { capability: Capability::Tool(ToolId::new("docker").unwrap()), access: Access::Denied },
        ];

        assert_eq!(of_coverage(&Coverage { not_entered, unreadable: vec![] }), []);
    }

    #[test]
    fn unreadable_folders_a_tool_or_nothing_unlocks_are_no_step() {
        let unreadable = vec![
            UnreadableCount { reason: Unreadable::Failed, folders: 3, unlocked_by: None },
            UnreadableCount {
                reason: Unreadable::NoPermission,
                folders: 2,
                unlocked_by: Some(Capability::Tool(ToolId::new("docker").unwrap())),
            },
        ];

        assert_eq!(of_coverage(&Coverage { not_entered: vec![], unreadable }), []);
    }

    #[test]
    fn a_not_applicable_capability_stays_no_step_when_its_folders_were_unreadable() {
        let desktop = Capability::Folder(GuardedFolder::Desktop);
        let not_entered = vec![NotEntered { capability: desktop, access: Access::NotApplicable }];
        let unreadable = vec![UnreadableCount { reason: Unreadable::Guarded, folders: 4, unlocked_by: Some(desktop) }];

        assert_eq!(of_coverage(&Coverage { not_entered, unreadable }), []);
    }

    #[test]
    fn a_capability_in_both_lists_is_one_step() {
        let not_entered = vec![NotEntered { capability: Capability::AllFiles, access: Access::Denied }];
        let unreadable = vec![
            UnreadableCount { reason: Unreadable::Guarded, folders: 312, unlocked_by: Some(Capability::AllFiles) },
            UnreadableCount { reason: Unreadable::NoPermission, folders: 2, unlocked_by: Some(Capability::AllFiles) },
        ];

        assert_eq!(of_coverage(&Coverage { not_entered, unreadable }), [(SuggestionSection::Step, 1, 0)]);
    }

    #[test]
    fn a_held_finding_that_cannot_be_removed_is_only_in_only_you() {
        let locked = EntryFacts { user_immutable: true, ..EntryFacts::REMOVABLE };
        let walk = ScriptedWalk::new().folder_with("walked", "/home/New", fresher_core::Sizes::ZERO, locked);
        let engine = scanned_over(walk, alpha(|out| out.push(temp("/home/New", 40).held(Hold::Recent, NEWEST))));

        assert_eq!(sections(&engine), [(SuggestionSection::OnlyYou, 1, 40)]);
    }

    #[test]
    fn a_second_scan_drops_the_first_scans_left_outs_and_insights() {
        let first = AtomicBool::new(true);
        let engine = scanned(
            &[],
            alpha(move |out| {
                if first.swap(false, Ordering::SeqCst) {
                    out.left_out(item("alpha.temp", STEP, 3));
                    out.describe(insight("docker", 1_000, false));
                }
            }),
        );
        assert_eq!(sections(&engine), [(SuggestionSection::Step, 1, 3), (SuggestionSection::Tool, 1, 1_000)]);

        scan(&engine);

        assert_eq!(sections(&engine), []);
    }
}

mod positive {
    use fresher_core::{
        Access, Capability, Coverage, EntryFacts, GuardedFolder, Hold, NotEntered, SuggestionSection, Unreadable,
        UnreadableCount,
    };

    use super::{
        ADMIN, LOCKED, NEWEST, RECENT, STEP, alpha, insight, item, of_coverage, scanned, scanned_over, sections, temp,
    };
    use crate::testing::ScriptedWalk;

    #[test]
    fn a_needs_step_count_is_a_step_line() {
        let engine = scanned(
            &[],
            alpha(|out| {
                out.left_out(item("alpha.temp", STEP, 3));
                out.left_out(item("alpha.temp", STEP, 4));
            }),
        );

        assert_eq!(sections(&engine), [(SuggestionSection::Step, 1, 7)]);
    }

    #[test]
    fn a_recent_count_and_a_held_finding_are_two_held_back_lines() {
        let engine = scanned(
            &["/home/New"],
            alpha(|out| {
                out.left_out(item("alpha.temp", RECENT, 5));
                out.push(temp("/home/New", 40).held(Hold::Recent, NEWEST));
            }),
        );

        assert_eq!(sections(&engine), [(SuggestionSection::HeldBack, 2, 45)]);
    }

    #[test]
    fn unremovable_findings_and_locked_left_outs_of_one_reason_are_one_line() {
        let locked = EntryFacts { user_immutable: true, ..EntryFacts::REMOVABLE };
        let walk = ScriptedWalk::new().folder_with("walked", "/home/Locked", fresher_core::Sizes::ZERO, locked);
        let engine = scanned_over(
            walk,
            alpha(|out| {
                out.push(temp("/home/Locked", 5));
                out.left_out(item("alpha.temp", LOCKED, 7));
                out.left_out(item("alpha.logs", ADMIN, 3));
            }),
        );

        assert_eq!(sections(&engine), [(SuggestionSection::OnlyYou, 2, 15)]);
        assert_eq!(engine.overview().unwrap().found, fresher_core::Sizes::ZERO);
    }

    #[test]
    fn a_docker_card_is_a_tool_line_of_its_size() {
        let engine = scanned(&[], alpha(|out| out.describe(insight("docker", 1_000, false))));

        assert_eq!(sections(&engine), [(SuggestionSection::Tool, 1, 1_000)]);
    }

    #[test]
    fn a_not_entered_folder_is_a_step_line() {
        let not_entered =
            vec![NotEntered { capability: Capability::Folder(GuardedFolder::Desktop), access: Access::Denied }];

        assert_eq!(of_coverage(&Coverage { not_entered, unreadable: vec![] }), [(SuggestionSection::Step, 1, 0)]);
    }

    #[test]
    fn missing_full_disk_access_alone_is_one_step_line() {
        let unreadable = vec![UnreadableCount {
            reason: Unreadable::Guarded,
            folders: 312,
            unlocked_by: Some(Capability::AllFiles),
        }];

        assert_eq!(of_coverage(&Coverage { not_entered: vec![], unreadable }), [(SuggestionSection::Step, 1, 0)]);
    }

    #[test]
    fn a_folder_not_entered_and_full_disk_access_are_two_step_lines() {
        let not_entered =
            vec![NotEntered { capability: Capability::Folder(GuardedFolder::Desktop), access: Access::NotAsked }];
        let unreadable = vec![UnreadableCount {
            reason: Unreadable::Guarded,
            folders: 312,
            unlocked_by: Some(Capability::AllFiles),
        }];

        assert_eq!(of_coverage(&Coverage { not_entered, unreadable }), [(SuggestionSection::Step, 2, 0)]);
    }

    #[test]
    fn a_held_folder_counts_once_what_it_and_the_findings_inside_it_hold() {
        let engine = scanned(
            &["/home/target", "/home/target/cache", "/home/target/debug", "/home/Caches", "/home/Caches/new"],
            alpha(|out| {
                out.push(temp("/home/target", 100).held(Hold::Recent, NEWEST));
                out.push(temp("/home/target/cache", 30).held(Hold::Recent, NEWEST));
                out.push(temp("/home/target/debug", 20));
                out.push(temp("/home/Caches", 50));
                out.push(temp("/home/Caches/new", 10).held(Hold::Recent, NEWEST));
            }),
        );

        assert_eq!(engine.overview().unwrap().found.allocated.bytes(), 70);
        assert_eq!(sections(&engine), [(SuggestionSection::HeldBack, 3, 80)]);
    }

    #[test]
    fn sections_come_in_order() {
        let engine = scanned(
            &["/home/New"],
            alpha(|out| {
                out.describe(insight("photos", 2_000, true));
                out.left_out(item("alpha.temp", ADMIN, 1));
                out.push(temp("/home/New", 40).held(Hold::Recent, NEWEST));
                out.describe(insight("docker", 1_000, false));
                out.left_out(item("alpha.logs", STEP, 3));
            }),
        );

        assert_eq!(
            sections(&engine),
            [
                (SuggestionSection::Step, 1, 3),
                (SuggestionSection::Tool, 1, 1_000),
                (SuggestionSection::HeldBack, 1, 40),
                (SuggestionSection::OnlyYou, 1, 1),
                (SuggestionSection::Holder, 1, 2_000),
            ]
        );
    }

    #[test]
    fn the_total_is_every_section_together_and_not_in_found() {
        let engine = scanned(
            &["/home/New", "/home/Old"],
            alpha(|out| {
                out.describe(insight("photos", 2_000, true));
                out.left_out(item("alpha.temp", ADMIN, 1));
                out.push(temp("/home/New", 40).held(Hold::Recent, NEWEST));
                out.push(temp("/home/Old", 9));
                out.describe(insight("docker", 1_000, false));
                out.left_out(item("alpha.logs", STEP, 3));
            }),
        );
        let overview = engine.overview().unwrap();

        let lines: u32 = overview.suggestions.iter().map(|total| total.lines).sum();
        let bytes: u64 = overview.suggestions.iter().map(|total| total.sizes.allocated.bytes()).sum();
        assert_eq!(
            (overview.suggestions_total.lines, overview.suggestions_total.sizes.allocated.bytes()),
            (lines, bytes)
        );
        assert_eq!((lines, bytes), (5, 3_044));
        assert_eq!(overview.found.allocated.bytes(), 9);
    }
}
