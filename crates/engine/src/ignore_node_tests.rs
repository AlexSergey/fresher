//! Tests of ignoring a row of the Largest screen by its node: the path leaves Files, Folders and Browse, the findings
//! under it leave Scan, and a restore brings both back, without a rescan.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use fresher_core::{
    ByteSize, ChildOrder, DangerLevel, FindingOrder, FindingsQuery, FoldersQuery, IgnoreTarget, IgnoredEntry,
    LargestQuery, NodeId, NodeKind, Sizes, StateId, Timestamp, Unchanged,
};
use fresher_testing::FixedDiskState;

use crate::Engine;
use crate::testing::{Fixture, MemorySettings, ScriptedWalk, TestModule, scan};

const MB: u64 = 1_000_000;
const DAY: u64 = 86_400;
const TAKEN: u64 = 1_000 * DAY;

fn mb(size: u64) -> Sizes {
    Sizes::complete(ByteSize::new(size * MB), ByteSize::new(size * MB))
}

/// The home `/home`: `Old` (2 GB, nothing changed in it for 900 days) holding `disk.img`, and `Docs` holding
/// `movie.mov` and `keep.bin`.
fn home() -> FixedDiskState {
    let nodes = [
        ("/home", NodeKind::Folder, 5_000),
        ("/home/Old", NodeKind::Folder, 2_000),
        ("/home/Old/disk.img", NodeKind::File, 2_000),
        ("/home/Docs", NodeKind::Folder, 3_000),
        ("/home/Docs/movie.mov", NodeKind::File, 1_600),
        ("/home/Docs/keep.bin", NodeKind::File, 1_400),
    ];
    let nodes = nodes.map(|(path, kind, size)| (PathBuf::from(path), kind, mb(size)));
    FixedDiskState::new(StateId::new(1), Timestamp::from_secs(TAKEN), nodes)
        .with_newest(Path::new("/home/Old"), Timestamp::from_secs(TAKEN - 900 * DAY))
        .with_newest(Path::new("/home/Docs"), Timestamp::from_secs(TAKEN - DAY))
}

/// An engine with the module `alpha` (its category `alpha.caches`, a finding at `/home/Old`) that scanned `home()`
/// once, and its settings.
fn scanned() -> (Engine, Arc<MemorySettings>) {
    let alpha = TestModule::builder("alpha").category("alpha.caches", DangerLevel::Safe).folder("Old");
    let walk = ScriptedWalk::new().folder("Old", "/home/Old", mb(2_000)).committing(vec![Arc::new(home())]);
    let fixture = Fixture::new(walk).module(alpha);
    let settings = Arc::clone(&fixture.settings);
    let engine = fixture.engine();
    scan(&engine);
    (engine, settings)
}

/// The node at `path`, below `/home`, in the engine's last state.
fn node(engine: &Engine, path: &str) -> NodeId {
    let mut at = engine.disk_roots().unwrap()[0].id;
    for name in Path::new(path).strip_prefix("/home").unwrap() {
        let page = engine.disk_children(at, ChildOrder::ByName, 0, 500).unwrap();
        at = page.nodes.into_iter().find(|child| *child.name == *name.to_string_lossy()).unwrap().id;
    }
    at
}

fn ignore(engine: &Engine, path: &str) {
    engine.ignore(&IgnoreTarget::Node { node: node(engine, path) }).unwrap();
}

fn restore(engine: &Engine, path: &str) {
    engine.restore_ignored(&IgnoredEntry::Path { path: path.into() }).unwrap();
}

/// The names of the Files list.
fn files(engine: &Engine) -> Vec<String> {
    let query = LargestQuery { kind: None, place: None, unchanged: Unchanged::Any, offset: 0, limit: 100 };
    engine.largest(&query).unwrap().rows.into_iter().map(|row| row.node.name).collect()
}

/// The names of the Folders list.
fn folders(engine: &Engine) -> Vec<String> {
    let page = engine.largest_folders(FoldersQuery { offset: 0, limit: 100 }).unwrap();
    page.rows.into_iter().map(|row| row.node.name).collect()
}

/// The names of Browse at `folder` (the home when `None`) and its total.
fn browse(engine: &Engine, folder: Option<&str>) -> (Vec<String>, u32) {
    let at = folder.map(|path| node(engine, path));
    let place = engine.largest_place(at, 0, 100).unwrap();
    (place.rows.into_iter().map(|row| row.node.name).collect(), place.total)
}

/// The number of findings Scan shows.
fn findings(engine: &Engine) -> usize {
    let query = FindingsQuery::new(None, None, FindingOrder::Found, 0, 100);
    engine.findings(&query).unwrap().findings.len()
}

mod negative {
    use fresher_core::{CommandError, IgnoreTarget, NodeId, StateId};

    use super::{node, scanned};
    use crate::testing::{ScriptedWalk, engine};

    fn target(node: NodeId) -> IgnoreTarget {
        IgnoreTarget::Node { node }
    }

    #[test]
    fn a_node_before_any_scan_is_refused() {
        let engine = engine(ScriptedWalk::new());

        assert_eq!(engine.ignore(&target(NodeId::new(StateId::new(1), 0))), Err(CommandError::NoScan));
    }

    #[test]
    fn a_node_of_another_state_or_none_is_refused_and_nothing_is_saved() {
        let (engine, settings) = scanned();

        assert_eq!(engine.ignore(&target(NodeId::new(StateId::new(9), 1))), Err(CommandError::StaleNode));
        assert_eq!(engine.ignore(&target(NodeId::new(StateId::new(1), 9_999))), Err(CommandError::StaleNode));
        assert_eq!(settings.saves(), 0);
    }

    #[test]
    fn the_home_itself_is_refused() {
        let (engine, settings) = scanned();

        assert_eq!(engine.ignore(&target(node(&engine, "/home"))), Err(CommandError::NotOwnItem));
        assert_eq!(settings.saves(), 0);
    }
}

mod positive {
    use fresher_core::IgnoredEntry;
    use serde_json::json;

    use super::{browse, files, findings, folders, ignore, mb, restore, scanned};

    #[test]
    fn an_ignored_node_is_saved_as_its_path() {
        let (engine, settings) = scanned();

        ignore(&engine, "/home/Docs/movie.mov");

        assert_eq!(settings.stored().values.get("core.ignore.paths"), Some(&json!(["/home/Docs/movie.mov"])));
        assert_eq!(engine.overview().unwrap().ignored.paths, 1);
        engine.restore_ignored(&IgnoredEntry::Path { path: "/home/Docs/movie.mov".into() }).unwrap();
        assert_eq!(engine.overview().unwrap().ignored.paths, 0);
    }

    #[test]
    fn an_ignored_file_leaves_files_and_browse_and_its_folder_keeps_its_size() {
        let (engine, _) = scanned();

        ignore(&engine, "/home/Docs/movie.mov");

        assert_eq!(files(&engine), ["disk.img", "keep.bin"]);
        assert_eq!(browse(&engine, Some("/home/Docs")), (vec!["keep.bin".into()], 1));
        let docs = engine.largest_place(None, 0, 100).unwrap().rows.into_iter().find(|row| row.node.name == "Docs");
        assert_eq!(docs.map(|row| row.node.sizes), Some(mb(3_000)));
    }

    #[test]
    fn an_ignored_folder_leaves_every_list_and_its_findings_leave_scan() {
        let (engine, _) = scanned();
        assert_eq!((folders(&engine), findings(&engine)), (vec!["Old".to_owned()], 1));

        ignore(&engine, "/home/Old");

        assert_eq!(files(&engine), ["movie.mov", "keep.bin"]);
        assert_eq!(folders(&engine), Vec::<String>::new());
        assert_eq!(browse(&engine, None), (vec!["Docs".into()], 1));
        assert_eq!(findings(&engine), 0);
    }

    #[test]
    fn a_restore_brings_the_rows_and_the_findings_back() {
        let (engine, _) = scanned();
        ignore(&engine, "/home/Old");
        ignore(&engine, "/home/Docs/movie.mov");

        restore(&engine, "/home/Old");
        restore(&engine, "/home/Docs/movie.mov");

        assert_eq!(files(&engine), ["disk.img", "movie.mov", "keep.bin"]);
        assert_eq!(folders(&engine), ["Old"]);
        assert_eq!(browse(&engine, None), (vec!["Docs".into(), "Old".into()], 2));
        assert_eq!(findings(&engine), 1);
    }
}
