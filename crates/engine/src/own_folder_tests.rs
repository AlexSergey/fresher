//! A folder of the Folders list picked whole (plan 052): judged as a picked file is, at the pick, at prepare and at
//! confirm, and taken only from the Folders list.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use fresher_core::{
    ByteSize, CategoryId, DangerLevel, Finding, FolderRow, FoldersQuery, ModuleId, NodeId, NodeKind, Protection, Sizes,
    StateId, Timestamp,
};
use fresher_testing::FixedDiskState;
use serde_json::{Value, json};

use crate::Engine;
use crate::testing::{Fixture, MemorySettings, Protecting, ScriptedWalk, TestModule, scan};

const MB: u64 = 1_000_000;
const DAY: u64 = 86_400;
/// When the state was taken.
const TAKEN: u64 = 1_000 * DAY;

fn caches() -> CategoryId {
    CategoryId::new(ModuleId::new("alpha").unwrap(), "alpha.caches").unwrap()
}

fn mb(size: u64) -> Sizes {
    Sizes::complete(ByteSize::new(size * MB), ByteSize::new(size * MB))
}

/// A home whose folders `Old` (with two files inside), `Code/app` (a project), `Work` (holding a claimed
/// `node_modules`), `Keep` (holding a path the ignore list may hold), `Documents` (a standard folder when protected)
/// and `Fresh` are large; all but `Fresh` and `Code` (which holds a recent file beside `app`) were left alone for 400
/// days.
fn home() -> FixedDiskState {
    let nodes = [
        ("/home", NodeKind::Folder, 20_000),
        ("/home/Old", NodeKind::Folder, 3_000),
        ("/home/Old/movie.mov", NodeKind::File, 2_000),
        ("/home/Old/notes.txt", NodeKind::File, 1_000),
        ("/home/Code", NodeKind::Folder, 2_001),
        ("/home/Code/todo.txt", NodeKind::File, 1),
        ("/home/Code/app", NodeKind::Folder, 2_000),
        ("/home/Code/app/.git", NodeKind::Folder, 100),
        ("/home/Code/app/main.rs", NodeKind::File, 1_900),
        ("/home/Work", NodeKind::Folder, 3_000),
        ("/home/Work/node_modules", NodeKind::Folder, 2_000),
        ("/home/Work/data.bin", NodeKind::File, 1_000),
        ("/home/Keep", NodeKind::Folder, 3_000),
        ("/home/Keep/inside", NodeKind::Folder, 600),
        ("/home/Keep/big.bin", NodeKind::File, 2_400),
        ("/home/Documents", NodeKind::Folder, 3_000),
        ("/home/Documents/report.pdf", NodeKind::File, 3_000),
        ("/home/Fresh", NodeKind::Folder, 3_000),
        ("/home/Fresh/new.bin", NodeKind::File, 3_000),
        ("/home/link", NodeKind::Link, 0),
    ];
    let state = FixedDiskState::new(
        StateId::new(1),
        Timestamp::from_secs(TAKEN),
        nodes.map(|(path, kind, size)| (PathBuf::from(path), kind, mb(size))),
    )
    .with_owner(Path::new("/home/Work/node_modules"), caches());
    let old = Timestamp::from_secs(TAKEN - 400 * DAY);
    let fresh = Timestamp::from_secs(TAKEN - DAY);
    ["/home/Old", "/home/Code/app", "/home/Work", "/home/Keep", "/home/Documents"]
        .into_iter()
        .fold(state, |state, path| state.with_newest(Path::new(path), old))
        .with_newest(Path::new("/home/Fresh"), fresh)
        .with_newest(Path::new("/home/Code"), fresh)
}

/// The Folders list takes folders of 500 MB, with `extra` settings stored beside it.
fn settings(extra: &[(&str, Value)]) -> MemorySettings {
    let mut stored = vec![("core.largest.folder-min-size", json!("500-mb"))];
    stored.extend(extra.iter().map(|(key, value)| (*key, value.clone())));
    MemorySettings::with(&stored)
}

/// An engine with the module `alpha` that scanned `home()`, `settings` stored and `protection` in the cleaner.
fn engine_of(settings: MemorySettings, protection: Option<Protection>) -> Engine {
    let alpha = TestModule::builder("alpha").category("alpha.caches", DangerLevel::Safe);
    let projects = TestModule::builder("stale-projects").stale_days_setting();
    let walk = ScriptedWalk::new().committing(vec![Arc::new(home())]);
    let mut fixture = Fixture::new(walk).module(alpha).module(projects).settings(settings);
    if let Some(protection) = protection {
        fixture = fixture.cleaner(Arc::new(Protecting::new(protection)));
    }
    let engine = fixture.engine();
    scan(&engine);
    engine
}

fn scanned() -> Engine {
    engine_of(settings(&[]), None)
}

fn node(engine: &Engine, path: &str) -> NodeId {
    let state = engine.shared.results.lock().unwrap().state().unwrap();
    state.find(Path::new(path)).unwrap()
}

fn pick(engine: &Engine, path: &str) -> Finding {
    engine.pick_own_item(node(engine, path)).unwrap()
}

/// The Folders list's row of `name`.
fn row(engine: &Engine, name: &str) -> FolderRow {
    let page = engine.largest_folders(FoldersQuery { offset: 0, limit: 100 }).unwrap();
    page.rows.into_iter().find(|row| row.node.name == name).unwrap()
}

mod negative {
    use std::path::PathBuf;

    use fresher_core::{CommandError, IgnoreTarget, NodeId, Offer, StateId, Withheld};
    use serde_json::json;

    use super::{engine_of, node, pick, row, scanned, settings};
    use crate::cleanup::testing::{echo, select};

    fn refused(engine: &crate::Engine, path: &str) {
        assert_eq!(engine.pick_own_item(node(engine, path)), Err(CommandError::NotOwnItem), "{path}");
    }

    #[test]
    fn a_folder_the_folders_list_does_not_hold_is_not_picked() {
        let engine = scanned();

        for path in ["/home/Fresh", "/home/Code"] {
            refused(&engine, path);
        }
    }

    #[test]
    fn a_listed_folder_is_not_picked_once_the_size_setting_leaves_it_out() {
        let engine = engine_of(settings(&[("core.largest.folder-min-size", json!("5-gb"))]), None);

        refused(&engine, "/home/Old");
    }

    #[test]
    fn the_home_itself_is_not_picked() {
        refused(&scanned(), "/home");
    }

    #[test]
    fn a_standard_or_protected_folder_is_not_picked() {
        let protection = super::Protection::new(
            vec![PathBuf::from("/home/Old")],
            vec![PathBuf::from("/home/Documents")],
            Vec::new(),
        )
        .unwrap();
        let engine = engine_of(settings(&[]), Some(protection));

        refused(&engine, "/home/Documents");
        refused(&engine, "/home/Old");
    }

    #[test]
    fn a_folder_holding_a_claimed_node_is_listed_without_a_tick_and_not_picked() {
        let engine = scanned();

        assert_eq!(row(&engine, "Work").offer, Offer::Withheld(Withheld::HoldsExplained));
        refused(&engine, "/home/Work");
    }

    #[test]
    fn a_folder_holding_an_ignored_path_is_not_picked() {
        let engine = engine_of(settings(&[("core.ignore.paths", json!(["/home/Keep/inside"]))]), None);

        refused(&engine, "/home/Keep");
    }

    #[test]
    fn an_ignored_folder_is_not_picked() {
        let engine = engine_of(settings(&[("core.ignore.paths", json!(["/home/Old"]))]), None);

        refused(&engine, "/home/Old");
    }

    #[test]
    fn a_link_is_not_picked() {
        refused(&scanned(), "/home/link");
    }

    #[test]
    fn a_stale_id_is_not_picked() {
        let engine = scanned();

        assert_eq!(engine.pick_own_item(NodeId::new(StateId::new(9), 1)), Err(CommandError::StaleNode));
    }

    #[test]
    fn a_folder_ignored_after_the_pick_is_not_planned() {
        let engine = scanned();
        let old = pick(&engine, "/home/Old");
        engine.ignore(&IgnoreTarget::Node { node: node(&engine, "/home/Old/notes.txt") }).unwrap();

        assert_eq!(
            engine.prepare_cleanup(&select(&[old.id().get()], &[])),
            Err(CommandError::UnknownFinding { id: old.id() })
        );
    }

    #[test]
    fn a_folder_ignored_after_the_prepare_refuses_the_confirmation() {
        let engine = scanned();
        let old = pick(&engine, "/home/Old");
        let view = engine.prepare_cleanup(&select(&[old.id().get()], &[])).unwrap();
        engine.ignore(&IgnoreTarget::Node { node: node(&engine, "/home/Old/notes.txt") }).unwrap();

        assert_eq!(engine.confirm_cleanup(&echo(&view, "trash")), Err(CommandError::PlanGone));
    }
}

mod positive {
    use std::path::PathBuf;

    use fresher_core::{DangerLevel, Event, OWN_FILE_ID, Offer, Removal, SkipReason, Subject};

    use super::{node, pick, row, scanned};
    use crate::cleanup::testing::{echo, items, select, wait_for_cleanup};

    #[test]
    fn a_listed_folder_is_offered_and_picked_whole_at_high() {
        let engine = scanned();
        assert_eq!((row(&engine, "Old").offer, row(&engine, "Old").picked), (Offer::Offered, None));

        let old = pick(&engine, "/home/Old");

        let path = PathBuf::from("/home/Old");
        let new = old.finding();
        assert_eq!((new.category().as_str(), new.danger()), (OWN_FILE_ID, DangerLevel::High));
        assert_eq!(new.subject(), &Subject::Path(path.clone()));
        assert_eq!(new.removal(), &Removal::MoveToTrash(path));
        assert_eq!(new.sizes(), super::mb(3_000));
        assert_eq!(new.reason().key().as_str(), "core.own-file.reason.folder");
        assert_eq!(row(&engine, "Old").picked, Some(old.id()));
    }

    #[test]
    fn a_project_folder_says_it_may_hold_work_not_committed_or_pushed() {
        let engine = scanned();
        assert!(row(&engine, "app").project);

        let app = pick(&engine, "/home/Code/app");

        assert_eq!(app.finding().reason().key().as_str(), "core.own-file.reason.project");
    }

    #[test]
    fn a_file_inside_a_picked_folder_is_left_out_as_covered() {
        let engine = scanned();
        let old = pick(&engine, "/home/Old");
        let movie = pick(&engine, "/home/Old/movie.mov");

        let view = engine.prepare_cleanup(&select(&[old.id().get(), movie.id().get()], &[])).unwrap();

        assert_eq!(items(&view), [old.id().get()]);
        assert_eq!(view.summary.sizes, super::mb(3_000));
        assert_eq!(view.left_out.len(), 1);
        assert_eq!((view.left_out[0].finding(), view.left_out[0].reason()), (movie.id(), &SkipReason::Covered));
    }

    #[test]
    fn a_picked_folder_is_removed_and_leaves_the_list() {
        let engine = scanned();
        let old = pick(&engine, "/home/Old");
        let view = engine.prepare_cleanup(&select(&[old.id().get()], &[])).unwrap();
        assert_eq!(view.summary.highest, DangerLevel::High);
        let events = engine.subscribe();

        engine.confirm_cleanup(&echo(&view, "trash")).unwrap();
        let seen = wait_for_cleanup(&events);

        assert!(
            seen.iter()
                .any(|event| matches!(event, Event::FindingsRemoved { findings, .. } if findings == &[old.id()]))
        );
        let page = engine.largest_folders(fresher_core::FoldersQuery { offset: 0, limit: 100 }).unwrap();
        assert!(page.rows.iter().all(|row| row.node.name != "Old"), "{page:?}");
        assert_eq!(
            engine.pick_own_item(node(&engine, "/home/Old/movie.mov")),
            Err(fresher_core::CommandError::NotOwnItem)
        );
    }
}
