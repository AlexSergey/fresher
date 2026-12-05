//! Tests of the scan point: which scans leave one, and what it holds of the home, the ignore lists left out.

use std::path::PathBuf;
use std::sync::Arc;

use fresher_core::{
    ByteSize, CategoryIcon, DangerLevel, Event, InstalledApp, ModuleGroup, NodeKind, PointApp, PointCategory,
    PointFolder, PointModule, PointSize, ScanOutcome, ScanPoint, Sizes, StateId, SystemPorts, Timestamp,
};
use fresher_testing::{FakeInstalledApps, FakeVolumes, FixedDiskState, installed_app};

use crate::testing::{
    Fixture, MemorySettings, RecordingPoints, ScriptedWalk, TestModule, category, finding, points_after, scan,
};

const KB: u64 = 1_000;
const APP: &str = "com.example.app";

fn kb(size: u64) -> Sizes {
    Sizes::complete(ByteSize::new(size * KB), ByteSize::new(size * KB))
}

fn size(size: u64) -> PointSize {
    PointSize { bytes: ByteSize::new(size * KB), partial: false }
}

/// The home `/home` (10 KB and a file): `Library` (6 KB) holding the app's cache (2 KB, claimed by `alpha.caches`)
/// and its support folder (0.8 KB), `Projects` (3 KB) holding `node_modules` (1 KB, claimed by `beta.deps`), `.cache`
/// (1 KB) and `notes.txt`.
fn home() -> FixedDiskState {
    let nodes = [
        ("/home", NodeKind::Folder, 10_010),
        ("/home/Library", NodeKind::Folder, 6_000),
        ("/home/Library/Caches", NodeKind::Folder, 3_000),
        ("/home/Library/Caches/com.example.app", NodeKind::Folder, 2_000),
        ("/home/Library/Application Support", NodeKind::Folder, 1_000),
        ("/home/Library/Application Support/com.example.app", NodeKind::Folder, 800),
        ("/home/Library/Application Support/com.example.app/old", NodeKind::Folder, 300),
        ("/home/Projects", NodeKind::Folder, 3_000),
        ("/home/Projects/node_modules", NodeKind::Folder, 1_000),
        ("/home/.cache", NodeKind::Folder, 1_000),
        ("/home/notes.txt", NodeKind::File, 10),
    ];
    let nodes = nodes.map(|(path, kind, bytes)| {
        (PathBuf::from(path), kind, Sizes::complete(ByteSize::new(bytes), ByteSize::new(bytes)))
    });
    FixedDiskState::new(StateId::new(1), Timestamp::from_secs(0), nodes)
        .with_owner("/home/Library/Caches/com.example.app".as_ref(), category("alpha.caches", DangerLevel::Safe).id())
        .with_owner("/home/Projects/node_modules".as_ref(), category("beta.deps", DangerLevel::Safe).id())
}

/// The system of `/home` with `apps` installed.
fn system(apps: Vec<InstalledApp>) -> SystemPorts {
    SystemPorts { apps: Arc::new(FakeInstalledApps::new(apps)), ..fresher_testing::fake_system("/home".as_ref()) }
}

/// The disk of the home: 1 MB, 400 KB used.
fn volumes() -> FakeVolumes {
    let disk =
        FakeVolumes::disk("Test disk", ByteSize::new(1_000 * KB), ByteSize::new(400 * KB), ByteSize::new(600 * KB));
    FakeVolumes::default().with_space("/home", disk)
}

/// The modules `alpha` (Development: `alpha.caches`, revision 2, which finds the app's cache in `finish`) and `beta`
/// (Debug: `beta.deps`, which finds every `node_modules`), over `walk`, with `app_name` installed, under `settings`.
fn fixture_of(walk: ScriptedWalk, app_name: &str, settings: MemorySettings) -> Fixture {
    let caches = category("alpha.caches", DangerLevel::Safe).with_icon(CategoryIcon::Cache).with_revision(2);
    let found = caches.clone();
    let alpha = TestModule::builder("alpha")
        .walking()
        .described(caches)
        .locales(r#"{"alpha.caches.name": "Alpha caches", "alpha.enabled.label": "Alpha"}"#)
        .on_finish(move |_, out| {
            let app = fresher_core::BundleId::new(APP).unwrap();
            out.push(finding(&found, "/home/Library/Caches/com.example.app", kb(2)).for_app(app));
            Ok(())
        });
    let beta = TestModule::builder("beta")
        .group(ModuleGroup::Debug)
        .category("beta.deps", DangerLevel::Safe)
        .locales(r#"{"beta.deps.name": "Beta deps", "beta.enabled.label": "Beta"}"#)
        .folder("node_modules");
    Fixture::new(walk)
        .module(alpha)
        .module(beta)
        .system(system(vec![installed_app(APP, app_name, "1.0").unwrap()]))
        .volumes(volumes())
        .settings(settings)
}

/// The walk of `home()`: `node_modules` matched, the app's cache walked, the state committed.
fn walk() -> ScriptedWalk {
    ScriptedWalk::new()
        .folder("node_modules", "/home/Projects/node_modules", kb(1))
        .walked(&["/home/Library/Caches/com.example.app"])
        .committing(vec![Arc::new(home())])
}

fn fixture(settings: MemorySettings) -> Fixture {
    fixture_of(walk(), "Example", settings)
}

/// The points a scan of `fixture` leaves, and the scan's events.
fn scanned(fixture: Fixture) -> (Vec<ScanPoint>, Vec<Event>) {
    let points = Arc::clone(&fixture.points);
    let engine = fixture.engine();
    let events = scan(&engine);
    (points_after(engine, &points), events)
}

/// The one point a scan of `fixture` leaves.
fn point(fixture: Fixture) -> ScanPoint {
    let (mut points, _) = scanned(fixture);
    assert_eq!(points.len(), 1);
    points.remove(0)
}

fn scan_outcome(events: &[Event]) -> Option<ScanOutcome> {
    events.iter().find_map(|event| match event {
        Event::ScanFinished { outcome, .. } => Some(outcome.clone()),
        _ => None,
    })
}

fn ignoring(key: &str, value: serde_json::Value) -> MemorySettings {
    MemorySettings::with(&[(key, value)])
}

fn category_ids(point: &ScanPoint) -> Vec<&str> {
    point.categories.iter().map(|category| category.id.as_str()).collect()
}

fn module_ids(point: &ScanPoint) -> Vec<&str> {
    point.modules.iter().map(|module| module.id.as_str()).collect()
}

/// Each app's name and bytes.
fn apps(point: &ScanPoint) -> Vec<(&str, u64)> {
    point.apps.iter().map(|app| (app.name.as_str(), app.size.bytes.bytes())).collect()
}

/// Each folder's name and bytes.
fn folders(point: &ScanPoint) -> Vec<(&str, u64)> {
    point.folders.iter().map(|folder| (folder.name.as_str(), folder.size.bytes.bytes())).collect()
}

/// Every text of `point`.
fn texts(point: &ScanPoint) -> Vec<String> {
    let mut texts = vec![point.app_version.clone()];
    for category in &point.categories {
        texts.extend([category.id.as_str().to_owned(), category.name.clone(), category.module.as_str().to_owned()]);
    }
    for module in &point.modules {
        texts.extend([module.id.as_str().to_owned(), module.name.clone()]);
    }
    for app in &point.apps {
        texts.extend([app.id.as_str().to_owned(), app.name.clone()]);
    }
    texts.extend(point.folders.iter().map(|folder| folder.name.clone()));
    texts
}

mod negative {
    use fresher_core::{PointsError, ScanOutcome, WalkError};
    use serde_json::json;

    use super::{
        Fixture, MemorySettings, RecordingPoints, apps, category_ids, fixture, fixture_of, folders, ignoring, kb,
        module_ids, point, scan_outcome, scanned, size, texts, walk,
    };
    use crate::testing::{points_after, wait_for_finish};

    #[test]
    fn a_cancelled_scan_writes_no_point_even_after_a_kept_state() {
        let (held, gate) = walk().hold();
        gate.release();
        let fixture = fixture_of(held, "Example", MemorySettings::default());
        let points = std::sync::Arc::clone(&fixture.points);
        let engine = fixture.engine();
        crate::testing::scan(&engine);
        gate.close();
        let events = engine.subscribe();
        engine.start_scan(crate::ScanMode::Auto).unwrap();

        engine.cancel_scan().unwrap();

        assert_eq!(scan_outcome(&wait_for_finish(&events)), Some(ScanOutcome::Stopped));
        assert_eq!(points_after(engine, &points).len(), 1, "the first scan's point only");
    }

    #[test]
    fn a_stopped_walk_writes_no_point() {
        let root = WalkError::RootUnreadable { index: 0, kind: std::io::ErrorKind::PermissionDenied };
        let (points, events) = scanned(fixture_of(walk().failing(root), "Example", MemorySettings::default()));

        assert_eq!(scan_outcome(&events), Some(ScanOutcome::Stopped));
        assert_eq!(points, []);
    }

    #[test]
    fn a_failed_commit_writes_no_point() {
        let failing = walk().failing_commit(WalkError::Commit { kind: std::io::ErrorKind::Other });
        let (points, events) = scanned(fixture_of(failing, "Example", MemorySettings::default()));

        assert_eq!(scan_outcome(&events), Some(ScanOutcome::Stopped));
        assert_eq!(points, []);
    }

    #[test]
    fn a_scan_of_narrower_roots_writes_no_point() {
        let (points, events) = scanned(fixture(ignoring("core.scan.roots", json!(["~/Projects"]))));

        assert_eq!(scan_outcome(&events), Some(ScanOutcome::Completed));
        assert_eq!(points, []);
    }

    #[test]
    fn a_failing_port_leaves_the_outcome_and_comes_after_scan_finished() {
        let fixture: Fixture =
            fixture(MemorySettings::default()).points(RecordingPoints::failing(PointsError::NoSpace));
        let points = std::sync::Arc::clone(&fixture.points);
        let engine = fixture.engine();
        points.watch(engine.subscribe());

        let events = crate::testing::scan(&engine);

        assert_eq!(scan_outcome(&events), Some(ScanOutcome::Completed));
        assert_eq!(engine.overview().unwrap().last_scan.unwrap().outcome, ScanOutcome::Completed);
        assert_eq!(points_after(engine, &points).len(), 1);
        assert_eq!(points.finished_first(), [true]);
    }

    #[test]
    fn an_ignored_category_is_in_no_entry_and_no_total() {
        let point = point(fixture(ignoring("core.ignore.categories", json!(["alpha.caches"]))));

        assert_eq!(category_ids(&point), ["beta.deps"]);
        assert_eq!(point.modules[0].size.bytes.bytes(), 0, "alpha keeps nothing");
        assert_eq!(apps(&point), [("Example", 800)], "only the support folder");
        assert_eq!(folders(&point), [("Library", 4_000), ("Projects", 3_000), (".cache", 1_000)]);
    }

    #[test]
    fn an_ignored_module_or_its_group_is_in_no_entry_and_no_total() {
        let lists = [("core.ignore.modules", json!(["beta"])), ("core.ignore.groups", json!(["debug"]))];
        for (key, value) in lists {
            let point = point(fixture(ignoring(key, value)));

            assert_eq!(category_ids(&point), ["alpha.caches"], "{key}");
            assert_eq!(module_ids(&point), ["alpha"], "{key}");
            assert_eq!(folders(&point), [("Library", 6_000), ("Projects", 2_000), (".cache", 1_000)], "{key}");
        }
    }

    #[test]
    fn an_ignored_path_inside_an_app_and_a_folder_leaves_their_totals() {
        let point =
            point(fixture(ignoring("core.ignore.paths", json!(["/home/Library/Application Support/com.example.app"]))));

        assert_eq!(apps(&point), [("Example", 2_000)]);
        assert_eq!(folders(&point), [("Library", 5_200), ("Projects", 3_000), (".cache", 1_000)]);
    }

    #[test]
    fn an_ignored_folder_above_an_apps_data_leaves_them_out_of_the_app() {
        let point = point(fixture(ignoring("core.ignore.paths", json!(["/home/Library/Application Support"]))));

        assert_eq!(apps(&point), [("Example", 2_000)], "the cache only");
        assert_eq!(folders(&point), [("Library", 5_000), ("Projects", 3_000), (".cache", 1_000)]);
    }

    #[test]
    fn an_ignored_path_inside_an_apps_data_is_taken_out_once() {
        let point = point(fixture(ignoring(
            "core.ignore.paths",
            json!(["/home/Library/Application Support/com.example.app/old"]),
        )));

        assert_eq!(apps(&point), [("Example", 2_500)]);
        assert_eq!(folders(&point), [("Library", 5_700), ("Projects", 3_000), (".cache", 1_000)]);
    }

    #[test]
    fn a_root_beside_the_home_is_in_no_category_or_module() {
        let walk = walk().folder("node_modules", "/data/node_modules", kb(5));
        let point = point(fixture_of(walk, "Example", ignoring("core.scan.roots", json!(["~", "/data"]))));

        let deps = point.categories.iter().find(|category| category.id.as_str() == "beta.deps").unwrap();
        assert_eq!(deps.size, size(1));
        let beta = point.modules.iter().find(|module| module.id.as_str() == "beta").unwrap();
        assert_eq!(beta.size, size(1));
    }

    #[test]
    fn an_app_whose_data_are_all_ignored_has_no_entry() {
        let paths =
            json!(["/home/Library/Caches/com.example.app", "/home/Library/Application Support/com.example.app"]);
        let point = point(fixture(ignoring("core.ignore.paths", paths)));

        assert_eq!(apps(&point), []);
        assert_eq!(category_ids(&point), ["beta.deps"]);
        assert_eq!(folders(&point), [("Library", 3_200), ("Projects", 3_000), (".cache", 1_000)]);
    }

    #[test]
    fn an_ignored_top_level_folder_has_no_entry() {
        let point = point(fixture(ignoring("core.ignore.paths", json!(["/home/.cache"]))));

        assert_eq!(folders(&point), [("Library", 6_000), ("Projects", 3_000)]);
    }

    #[test]
    fn no_text_of_the_point_holds_a_slash() {
        let point = point(fixture_of(walk(), "AC/DC", MemorySettings::default()));

        assert_eq!(point.apps[0].name, "AC-DC");
        for text in texts(&point) {
            assert!(!text.contains('/'), "{text}");
        }
    }
}

mod positive {
    use std::path::PathBuf;
    use std::sync::Arc;

    use fresher_core::{
        BundleId, ByteSize, CategoryIcon, InstalledApp, ModuleGroup, ModuleId, NodeKind, PointOutcome, PointRest,
        PointVolume, ScanPoint, StateId, TOP_APPS, TOP_FOLDERS, Timestamp,
    };
    use fresher_testing::{FixedDiskState, installed_app};

    use super::{
        KB, MemorySettings, PointApp, PointCategory, PointFolder, PointModule, fixture, fixture_of, kb, point, size,
        system, volumes,
    };
    use crate::testing::{Fixture, START, ScriptedWalk, TestModule};

    #[test]
    fn a_full_scan_writes_one_point_with_its_totals() {
        let point = point(fixture(MemorySettings::default()));

        let alpha = ModuleId::new("alpha").unwrap();
        let beta = ModuleId::new("beta").unwrap();
        let expected = ScanPoint {
            at: Timestamp::from_secs(START),
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            outcome: PointOutcome::Completed,
            volume: Some(PointVolume {
                used: ByteSize::new(400 * KB),
                free: ByteSize::new(600 * KB),
                capacity: ByteSize::new(1_000 * KB),
            }),
            categories: vec![
                PointCategory {
                    id: super::category("alpha.caches", fresher_core::DangerLevel::Safe).id(),
                    revision: 2,
                    name: "Alpha caches".into(),
                    kind: CategoryIcon::Cache,
                    module: alpha,
                    size: size(2),
                },
                PointCategory {
                    id: super::category("beta.deps", fresher_core::DangerLevel::Safe).id(),
                    revision: 1,
                    name: "Beta deps".into(),
                    kind: CategoryIcon::Generic,
                    module: beta,
                    size: size(1),
                },
            ],
            modules: vec![
                PointModule { id: alpha, name: "Alpha".into(), group: ModuleGroup::Development, size: size(2) },
                PointModule { id: beta, name: "Beta".into(), group: ModuleGroup::Debug, size: size(1) },
            ],
            apps: vec![PointApp {
                id: BundleId::new(super::APP).unwrap(),
                name: "Example".into(),
                installed: true,
                size: fresher_core::PointSize { bytes: ByteSize::new(2_800), partial: false },
            }],
            folders: vec![
                PointFolder { name: "Library".into(), size: size(6) },
                PointFolder { name: "Projects".into(), size: size(3) },
                PointFolder { name: ".cache".into(), size: size(1) },
            ],
            rest: PointRest::default(),
        };
        assert_eq!(point, expected);
    }

    #[test]
    fn a_partial_scan_writes_one_point_marked_partial() {
        let walk = super::walk().unreadable(3);

        let point = point(fixture_of(walk, "Example", MemorySettings::default()));

        assert_eq!(point.outcome, PointOutcome::Partial);
    }

    #[test]
    fn past_the_top_counts_the_largest_are_kept_and_the_rest_summed() {
        let apps = 32;
        let folders = 21;
        let support = "/home/Library/Application Support";
        let total: u64 = (1..=apps).sum();
        let mut nodes = vec![
            ("/home".to_owned(), NodeKind::Folder, 10_000),
            ("/home/Library".to_owned(), NodeKind::Folder, total + 100),
            (support.to_owned(), NodeKind::Folder, total),
        ];
        nodes.extend((1..=apps).map(|n| (format!("{support}/com.example.app{n}"), NodeKind::Folder, n)));
        nodes.extend((1..=folders).map(|n| (format!("/home/folder{n}"), NodeKind::Folder, n)));
        let nodes = nodes.into_iter().map(|(path, kind, n)| (PathBuf::from(path), kind, kb(n)));
        let state = FixedDiskState::new(StateId::new(1), Timestamp::from_secs(0), nodes);
        let installed: Vec<InstalledApp> = (1..=apps)
            .map(|n| installed_app(&format!("com.example.app{n}"), &format!("App {n}"), "1.0").unwrap())
            .collect();
        let walk = ScriptedWalk::new().committing(vec![Arc::new(state)]);
        let fixture: Fixture = Fixture::new(walk)
            .module(TestModule::builder("alpha"))
            .system(system(installed))
            .volumes(volumes())
            .settings(MemorySettings::default());

        let point = point(fixture);

        assert_eq!((point.apps.len(), point.folders.len()), (TOP_APPS, TOP_FOLDERS));
        assert_eq!((point.apps[0].name.as_str(), point.apps[0].size), ("App 32", size(32)));
        assert_eq!(point.apps[TOP_APPS - 1].size, size(3));
        assert_eq!(point.folders[0].name, "Library");
        assert_eq!(point.folders[TOP_FOLDERS - 1].size, size(3));
        assert_eq!(point.rest, PointRest { apps: ByteSize::new(3 * KB), folders: ByteSize::new(3 * KB) });
    }
}
