//! Tests of the scan point: which scans leave one, and what it holds of the home, the ignore lists left out.

use std::path::PathBuf;
use std::sync::Arc;

use fresher_core::growth::{self, GrowthRules};
use fresher_core::{
    Access, ByteSize, Capability, CategoryDescriptor, CategoryIcon, Claim, DangerLevel, Event, FindingSink,
    GuardedFolder, InstallRecords, InstalledApp, Interest, KnownFolder, LeftOutItem, ModuleGroup, NodeKind,
    PastCategory, PastPoint, Pattern, PlaceSeen, PointApp, PointCategory, PointFolder, PointModule, PointOutcome,
    PointSize, ScanOutcome, ScanPoint, Sizes, StateId, SystemPorts, TextKey, Timestamp,
};
use fresher_testing::{FakeAccess, FakeInstallRecords, FakeInstalledApps, FakeVolumes, FixedDiskState, installed_app};

use crate::testing::{
    Fixture, MemorySettings, RecordingPoints, ScriptedWalk, TestModule, category, finding, points_after, scan, text,
    wait_for_finish,
};
use crate::{Engine, ScanMode};

const KB: u64 = 1_000;
const APP: &str = "com.example.app";
const CACHE: &str = "/home/Library/Caches/com.example.app";
const SUPPORT: &str = "/home/Library/Application Support/com.example.app";
const OLD: &str = "/home/Library/Application Support/com.example.app/old";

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
    home_with(&[])
        .with_owner("/home/Library/Caches/com.example.app".as_ref(), category("alpha.caches", DangerLevel::Safe).id())
        .with_owner("/home/Projects/node_modules".as_ref(), category("beta.deps", DangerLevel::Safe).id())
}

/// The nodes of [`home`] and then `more`, nothing claimed.
fn home_with(more: &[(&str, NodeKind, u64)]) -> FixedDiskState {
    let nodes = [
        ("/home", NodeKind::Folder, 10_010),
        ("/home/Library", NodeKind::Folder, 6_000),
        ("/home/Library/Caches", NodeKind::Folder, 3_000),
        ("/home/Library/Caches/com.example.app", NodeKind::Folder, 2_000),
        ("/home/Library/Application Support", NodeKind::Folder, 1_000),
        ("/home/Library/Application Support/com.example.app", NodeKind::Folder, 800),
        (OLD, NodeKind::Folder, 300),
        ("/home/Projects", NodeKind::Folder, 3_000),
        ("/home/Projects/node_modules", NodeKind::Folder, 1_000),
        ("/home/.cache", NodeKind::Folder, 1_000),
        ("/home/notes.txt", NodeKind::File, 10),
    ];
    let nodes = nodes.iter().chain(more).map(|&(path, kind, bytes)| {
        (PathBuf::from(path), kind, Sizes::complete(ByteSize::new(bytes), ByteSize::new(bytes)))
    });
    FixedDiskState::new(StateId::new(1), Timestamp::from_secs(0), nodes)
}

/// The point of a scan of `state` under `settings`, with `installed`.
fn point_over(state: FixedDiskState, settings: MemorySettings, installed: Vec<InstalledApp>) -> ScanPoint {
    let walk = ScriptedWalk::new().committing(vec![Arc::new(state)]);
    point(fixture_of(walk, "Example", settings).system(system(installed)))
}

/// The app of the home, installed.
fn example() -> InstalledApp {
    installed_app(APP, "Example", "1.0").unwrap()
}

/// The system of `/home` with `apps` installed.
fn system(apps: Vec<InstalledApp>) -> SystemPorts {
    SystemPorts { apps: Arc::new(FakeInstalledApps::new(apps)), ..fresher_testing::fake_system("/home".as_ref()) }
}

/// `fixture` over a system whose install records are `installs`.
fn with_installs(fixture: Fixture, installs: &Arc<FakeInstallRecords>) -> Fixture {
    let system = SystemPorts {
        installs: Arc::clone(installs) as Arc<dyn InstallRecords>,
        ..system(vec![installed_app(APP, "Example", "1.0").unwrap()])
    };
    fixture.system(system)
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
    texts.extend(point.empty.iter().map(|empty| empty.id.as_str().to_owned()));
    for module in &point.modules {
        texts.extend([module.id.as_str().to_owned(), module.name.clone()]);
    }
    for app in &point.apps {
        texts.extend([app.id.as_str().to_owned(), app.name.clone()]);
    }
    texts.extend(point.folders.iter().map(|folder| folder.name.clone()));
    texts
}

/// What the module `alpha` of [`alpha_point`] reports at the scan's end.
type Report = fn(&CategoryDescriptor, &mut dyn FindingSink);

/// A fixture with the one module `alpha`, whose categories `alpha.caches` (revision 2, as `caches` describes it) and
/// `alpha.logs` are found by `report`, over the home of `walk()`.
fn alpha(caches: CategoryDescriptor, settings: MemorySettings, report: Report) -> Fixture {
    alpha_over(walk(), caches, settings, report)
}

/// [`alpha`] over `walk`.
fn alpha_over(walk: ScriptedWalk, caches: CategoryDescriptor, settings: MemorySettings, report: Report) -> Fixture {
    let caches = caches.with_revision(2);
    let found = caches.clone();
    let module = TestModule::builder("alpha")
        .walking()
        .described(caches)
        .category("alpha.logs", DangerLevel::Safe)
        .problems(&["alpha.left-out.open", "alpha.left-out.current"])
        .kept(&["alpha.left-out.current"])
        .on_finish(move |_, out| {
            report(&found, out);
            Ok(())
        });
    let walk = walk.walked(&[ONE, TWO, INSIDE]);
    Fixture::new(walk).module(module).system(system(Vec::new())).volumes(volumes()).settings(settings)
}

/// The one point of a scan of [`alpha`] during which, with the walk held, `change` is made.
fn changed_during(settings: MemorySettings, report: Report, change: impl Fn(&Engine)) -> ScanPoint {
    let (held, gate) = walk().hold();
    let fixture = alpha_over(held, caches(), settings, report);
    let points = Arc::clone(&fixture.points);
    let engine = fixture.engine();
    let events = engine.subscribe();
    engine.start_scan(ScanMode::Auto).unwrap();
    // The scan is past its plan: it read the ignore lists.
    while !matches!(events.recv().unwrap(), Event::ScanStarted { .. }) {}
    change(&engine);
    gate.release();
    wait_for_finish(&events);
    let mut points = points_after(engine, &points);
    assert_eq!(points.len(), 1);
    points.remove(0)
}

/// The point of a scan of [`alpha`] with nothing ignored and every access given.
fn alpha_point(report: Report) -> ScanPoint {
    point(alpha(caches(), MemorySettings::default(), report))
}

fn caches() -> CategoryDescriptor {
    category("alpha.caches", DangerLevel::Safe)
}

const ONE: &str = "/home/Library/Caches/one";
const TWO: &str = "/home/Library/Caches/two";
const INSIDE: &str = "/home/Library/Caches/one/inside";

/// An item of `category` left out for `reason`, `size` KB large.
fn left_out(category: &CategoryDescriptor, reason: &str, size: u64) -> LeftOutItem {
    LeftOutItem {
        category: category.id(),
        reason: TextKey::new(reason).unwrap(),
        sizes: kb(size),
        path: TWO.into(),
        title: text("alpha.finding.title"),
        subject: None,
    }
}

/// The point of a scan of [`seeing`].
fn point_seeing(seen: PlaceSeen, place: (KnownFolder, &str)) -> ScanPoint {
    point(seeing(seen, place))
}

/// [`point_seeing`] with the apps' containers passed over, since their access was never asked for.
fn point_passing_over(seen: PlaceSeen, place: (KnownFolder, &str)) -> ScanPoint {
    let states = [(Capability::AllFiles, Access::Denied), (Capability::OtherAppsData, Access::NotAsked)];
    let access = FakeAccess::with(&states).home("/home").guard("Library/Containers", Capability::OtherAppsData);
    let settings = MemorySettings::with(&[("core.scan.roots", serde_json::json!(["/home"]))]);
    point(seeing(seen, place).access(access).settings(settings))
}

/// A fixture whose walk saw the place of `alpha`'s first interest, `under` in `folder`, as `seen`. `alpha` finds an
/// item of `alpha.caches` and nothing of `alpha.logs`; `beta`, whose own place was read, finds nothing of `beta.deps`.
fn seeing(seen: PlaceSeen, (folder, under): (KnownFolder, &str)) -> Fixture {
    let interest =
        |folder, under: &str| Interest::new(Pattern::Under(folder, under.into()), Claim::Whole, Vec::new()).unwrap();
    let alpha = TestModule::builder("alpha")
        .described(caches())
        .category("alpha.logs", DangerLevel::Safe)
        .interest(interest(folder, under))
        .quiet_on_match()
        .on_finish(|_, out| {
            out.push(finding(&caches(), ONE, kb(2)));
            Ok(())
        });
    let beta =
        TestModule::builder("beta").category("beta.deps", DangerLevel::Safe).interest(interest(KnownFolder::Logs, "*"));
    let walk = walk().under(folder, under, ONE, kb(2)).seeing(0, seen).seeing(1, PlaceSeen::Read);
    Fixture::new(walk).module(alpha).module(beta).system(system(Vec::new())).volumes(volumes())
}

/// The point of a scan of the home with `documents` as the access to Documents, opted into. `beta` finds every
/// `node_modules`: one in Projects and, when Documents are read, a larger one there. `alpha` looks in one place.
fn point_with_documents(documents: Access) -> ScanPoint {
    let walk = match documents {
        Access::Granted => walk().folder("node_modules", "/home/Documents/app/node_modules", kb(200_000)),
        _ => walk(),
    };
    let folder = Capability::Folder(GuardedFolder::Documents);
    let access = FakeAccess::with(&[(Capability::AllFiles, Access::Denied), (folder, documents)])
        .home("/home")
        .guard("Documents", folder)
        .answering("Documents", documents);
    let settings = MemorySettings::with(&[
        ("core.scan.roots", serde_json::json!(["/home"])),
        ("core.access.documents", serde_json::json!(true)),
    ]);
    let place = Pattern::Under(KnownFolder::AppCaches, "*".into());
    let alpha = TestModule::builder("alpha")
        .described(caches())
        .interest(Interest::new(place, Claim::Whole, Vec::new()).unwrap())
        .on_finish(|_, out| {
            out.left_out(left_out(&caches(), "alpha.left-out.open", 3));
            Ok(())
        })
        .problems(&["alpha.left-out.open"]);
    let beta = TestModule::builder("beta").category("beta.deps", DangerLevel::Safe).folder("node_modules");
    let fixture = Fixture::new(walk.seeing(0, PlaceSeen::Read)).module(alpha).module(beta).system(system(Vec::new()));
    point(fixture.volumes(volumes()).access(access).settings(settings))
}

/// What grew in the categories from the point `then`, a day earlier, to `now`.
fn grown_categories(now: &ScanPoint, then: &ScanPoint) -> Vec<(&'static str, u64)> {
    let categories = then.categories.iter().map(|category| PastCategory {
        id: category.id.as_str().to_owned(),
        revision: category.revision,
        size: category.size,
        whole: Some(category.whole),
        without: category.without,
    });
    let then = PastPoint {
        at: then.at,
        macos: then.macos,
        outcome: PointOutcome::Completed,
        volume: None,
        categories: categories.collect(),
        empty: Vec::new(),
        apps: Vec::new(),
        folders: Vec::new(),
    };
    let grew = growth::compare(now, &then, &[], &GrowthRules::DEFAULT, |_| false);
    grew.categories.iter().map(|(id, by)| (id.as_str(), by.bytes())).collect()
}

/// The ids of the categories a point says hold nothing.
fn empty_ids(point: &ScanPoint) -> Vec<&str> {
    point.empty.iter().map(|empty| empty.id.as_str()).collect()
}

/// `bytes` bytes, known in full.
fn whole(bytes: u64) -> PointSize {
    PointSize { bytes: ByteSize::new(bytes), partial: false }
}

/// The number of the reasons given, as a point keeps it.
fn number(reasons: &[&str]) -> Option<u32> {
    let number = crate::fingerprint::fingerprint(&reasons.iter().map(|&reason| reason.to_owned()).collect());
    assert!(number.is_some());
    number
}

/// Each folder's name and its number.
fn numbers(point: &ScanPoint) -> Vec<(&str, Option<u32>)> {
    point.folders.iter().map(|folder| (folder.name.as_str(), folder.without)).collect()
}

/// The listed category `id` of `point`.
fn category_of<'a>(point: &'a ScanPoint, id: &str) -> &'a PointCategory {
    point.categories.iter().find(|category| category.id.as_str() == id).unwrap()
}

mod negative {
    use std::sync::Arc;

    use fresher_core::{
        Access, Capability, Completeness, DangerLevel, HighLevel, IgnoredEntry, KnownFolder, LeftOutItem, ModuleGroup,
        Need, PlaceSeen, PointOutcome, PointsError, ScanOutcome, VolumeKind, WalkError,
    };
    use fresher_testing::{FakeAccess, FakeInstallRecords};
    use serde_json::json;

    use super::{
        CACHE, Fixture, INSIDE, MemorySettings, OLD, ONE, RecordingPoints, SUPPORT, TWO, alpha, alpha_over,
        alpha_point, apps, caches, category_ids, category_of, changed_during, empty_ids, example, finding, fixture,
        fixture_of, folders, grown_categories, home, home_with, ignoring, kb, left_out, module_ids, number, numbers,
        point, point_over, point_passing_over, point_seeing, point_with_documents, scan_outcome, scanned, size, texts,
        walk, whole, with_installs,
    };
    use crate::testing::{ScriptedWalk, points_after, wait_for_finish};

    /// Access to everything but the files Full Disk Access opens.
    fn denied() -> FakeAccess {
        FakeAccess::with(&[(Capability::AllFiles, Access::Denied)])
    }

    #[test]
    fn an_ignored_category_is_neither_listed_nor_empty() {
        for report in [
            (|_, _| {}) as super::Report,
            |caches, out| out.push(finding(caches, ONE, kb(2))),
            |caches, out| out.left_out(left_out(caches, "alpha.left-out.open", 3)),
        ] {
            let point = point(alpha(caches(), ignoring("core.ignore.categories", json!(["alpha.caches"])), report));

            assert_eq!(category_ids(&point), [] as [&str; 0]);
            assert_eq!(empty_ids(&point), ["alpha.logs"]);
        }
    }

    #[test]
    fn a_limited_category_without_a_finding_is_not_empty() {
        let limited = caches().with_needs(vec![Need::sees_more(Capability::AllFiles)]);

        let point = point(alpha(limited, MemorySettings::default(), |_, _| {}).access(denied()));

        assert_eq!(empty_ids(&point), ["alpha.logs"]);
        let nothing_known = fresher_core::PointSize { partial: true, ..size(0) };
        let limited = category_of(&point, "alpha.caches");
        assert_eq!((limited.size, limited.whole), (nothing_known, nothing_known));
    }

    #[test]
    fn an_unavailable_category_is_not_empty() {
        let unavailable = caches().with_needs(vec![Need::required(Capability::AllFiles)]);

        let point = point(alpha(unavailable, MemorySettings::default(), |_, _| {}).access(denied()));

        assert_eq!(category_ids(&point), [] as [&str; 0]);
        assert_eq!(empty_ids(&point), ["alpha.logs"]);
    }

    #[test]
    fn an_unavailable_category_with_a_finding_is_not_known_whole() {
        let unavailable = caches().with_needs(vec![Need::required(Capability::AllFiles)]);
        let report: super::Report = |caches, out| out.push(finding(caches, ONE, kb(2)));

        let point = point(alpha(unavailable, MemorySettings::default(), report).access(denied()));

        let whole = category_of(&point, "alpha.caches").whole;
        assert_eq!(whole, fresher_core::PointSize { partial: true, ..size(2) });
    }

    #[test]
    fn a_partial_scan_proves_no_category_empty() {
        let report: super::Report = |caches, out| out.push(finding(caches, ONE, kb(2)));

        let point = point(alpha_over(walk().unreadable(1), caches(), MemorySettings::default(), report));

        assert_eq!(point.outcome, PointOutcome::Partial);
        assert_eq!(category_of(&point, "alpha.caches").whole, size(2), "what has something in it stays");
        assert_eq!(empty_ids(&point), [] as [&str; 0]);
    }

    #[test]
    fn a_left_out_under_an_ignored_path_is_in_no_whole_and_gives_a_number() {
        let report: super::Report = |caches, out| {
            out.push(finding(caches, ONE, kb(2)));
            out.left_out(left_out(caches, "alpha.left-out.open", 3));
        };
        let point = point(alpha(caches(), ignoring("core.ignore.paths", json!([TWO])), report));

        let caches = category_of(&point, "alpha.caches");
        assert_eq!((caches.size, caches.whole), (size(2), size(2)));
        assert_eq!(caches.without, crate::fingerprint::fingerprint(&["path:Library/Caches/two".to_owned()].into()));
        assert!(caches.without.is_some());
    }

    #[test]
    fn a_category_restored_during_the_scan_is_neither_listed_nor_empty() {
        let reports: [super::Report; 3] = [
            |_, _| {},
            |caches, out| out.push(finding(caches, ONE, kb(2))),
            |caches, out| out.left_out(left_out(caches, "alpha.left-out.open", 3)),
        ];
        let entry = IgnoredEntry::Category { category: "alpha.caches".into() };
        for report in reports {
            let settings = ignoring("core.ignore.categories", json!(["alpha.caches"]));
            let point = changed_during(settings, report, |engine| engine.restore_ignored(&entry).unwrap());

            assert_eq!(category_ids(&point), [] as [&str; 0]);
            assert_eq!(empty_ids(&point), ["alpha.logs"]);
        }
    }

    #[test]
    fn a_module_or_a_group_restored_during_the_scan_is_in_no_entry() {
        let lists = [
            ("core.ignore.modules", json!(["alpha"]), IgnoredEntry::Module { module: "alpha".into() }),
            ("core.ignore.groups", json!(["development"]), IgnoredEntry::Group { group: ModuleGroup::Development }),
        ];
        for (key, value, entry) in lists {
            let report: super::Report = |caches, out| out.push(finding(caches, ONE, kb(2)));
            let restore = |engine: &crate::Engine| engine.restore_ignored(&entry).unwrap();
            let point = changed_during(ignoring(key, value), report, restore);

            assert_eq!(
                (category_ids(&point), empty_ids(&point), module_ids(&point)),
                (vec![], vec![], vec![]),
                "{key}"
            );
        }
    }

    #[test]
    fn a_category_with_an_item_not_judged_has_a_number_and_is_not_empty() {
        let nothing = alpha_point(|caches, out| out.not_judged(caches.id(), TWO.as_ref()));
        let some = alpha_point(|caches, out| {
            out.push(finding(caches, ONE, kb(2)));
            out.not_judged(caches.id(), TWO.as_ref());
            out.not_judged(caches.id(), TWO.as_ref());
        });

        assert_eq!((category_ids(&nothing), empty_ids(&nothing)), (vec![], vec!["alpha.logs"]));
        assert_eq!(nothing.outcome, PointOutcome::Completed);
        let caches = category_of(&some, "alpha.caches");
        assert_eq!((caches.size, caches.whole), (size(2), size(2)));
        assert_eq!(caches.without, number(&["unjudged:Library/Caches/two"]));
        assert!(!serde_json::to_string(&texts(&some)).unwrap().contains("two"), "the item is in no text");
    }

    #[test]
    fn another_item_not_judged_is_never_told_as_growth() {
        let then = alpha_point(|caches, out| {
            out.push(finding(caches, ONE, kb(2)));
            out.not_judged(caches.id(), TWO.as_ref());
        });
        let judged: super::Report = |caches, out| {
            out.push(finding(caches, ONE, kb(2)));
            out.push(finding(caches, TWO, kb(400_000)));
        };
        let another: super::Report = |caches, out| {
            out.push(finding(caches, ONE, kb(400_000)));
            out.not_judged(caches.id(), INSIDE.as_ref());
        };
        for report in [judged, another] {
            let now = alpha_point(report);

            assert!(category_of(&now, "alpha.caches").whole.bytes.bytes() >= 400_000_000);
            assert_eq!(grown_categories(&now, &then), []);
        }
    }

    #[test]
    fn a_category_known_in_part_is_partial_and_not_empty() {
        let nothing_known = fresher_core::PointSize { partial: true, ..size(0) };
        let nothing = alpha_point(|caches, out| out.known_in_part(caches.id()));
        let some = alpha_point(|caches, out| {
            out.push(finding(caches, ONE, kb(2)));
            out.known_in_part(caches.id());
        });

        assert_eq!(empty_ids(&nothing), ["alpha.logs"]);
        assert_eq!(category_of(&nothing, "alpha.caches").whole, nothing_known);
        assert_eq!(nothing.outcome, PointOutcome::Completed);
        let caches = category_of(&some, "alpha.caches");
        assert_eq!((caches.size, caches.whole), (size(2), fresher_core::PointSize { partial: true, ..size(2) }));
        assert!(!some.modules[0].size.partial);
    }

    #[test]
    fn an_item_not_judged_of_another_modules_category_is_dropped() {
        let point = alpha_point(|_, out| {
            let deps = super::category("beta.deps", DangerLevel::Safe).id();
            out.not_judged(deps, TWO.as_ref());
            out.known_in_part(deps);
        });

        assert_eq!(empty_ids(&point), ["alpha.caches", "alpha.logs"]);
    }

    /// `kilobytes` KB, not known in full.
    fn partial(kilobytes: u64) -> fresher_core::PointSize {
        fresher_core::PointSize { partial: true, ..size(kilobytes) }
    }

    #[test]
    fn a_place_not_read_makes_its_modules_categories_partial_and_not_empty() {
        let point = point_seeing(PlaceSeen::Unread, (KnownFolder::AppCaches, "*"));

        let (caches, logs) = (category_of(&point, "alpha.caches"), category_of(&point, "alpha.logs"));
        assert_eq!((caches.size, caches.whole), (size(2), partial(2)));
        assert_eq!((logs.size, logs.whole), (size(0), partial(0)));
        assert_eq!(empty_ids(&point), ["beta.deps"], "another module's category is untouched");
        assert_eq!(point.outcome, PointOutcome::Completed);
    }

    #[test]
    fn a_place_passed_over_for_access_makes_its_modules_categories_partial() {
        let point = point_passing_over(PlaceSeen::NotScanned, (KnownFolder::Containers, "com.example.vm/Data/disk"));

        assert_eq!(category_of(&point, "alpha.caches").whole, partial(2));
        assert_eq!(category_of(&point, "alpha.logs").whole, partial(0));
        assert_eq!(category_ids(&point), ["alpha.caches", "alpha.logs"], "another module's category is untouched");
    }

    #[test]
    fn access_to_a_place_given_between_two_scans_gives_another_number() {
        let given = point_with_documents(Access::Granted);
        assert_eq!(category_of(&given, "beta.deps").without, None);

        for closed in [Access::NotAsked, Access::Denied] {
            let point = point_with_documents(closed);

            let deps = category_of(&point, "beta.deps");
            assert_eq!((deps.without, deps.whole), (number(&["access:Documents"]), size(1)), "{closed:?}");
        }
    }

    #[test]
    fn access_given_between_two_scans_is_never_told_as_growth() {
        let (then, now) = (point_with_documents(Access::Denied), point_with_documents(Access::Granted));

        assert!(category_of(&now, "beta.deps").whole.bytes > category_of(&then, "beta.deps").whole.bytes);
        assert_eq!(grown_categories(&now, &then), []);
    }

    #[test]
    fn a_module_whose_interests_all_have_places_gets_no_number_for_access() {
        let point = point_with_documents(Access::Denied);

        let caches = category_of(&point, "alpha.caches");
        assert_eq!((caches.without, caches.whole), (None, size(3)));
    }

    #[test]
    fn a_pattern_with_a_star_on_the_way_counts_only_the_places_it_may_match_in() {
        for (place, reason) in [
            ((KnownFolder::AppCaches, "*/Cache"), None),
            ((KnownFolder::Containers, "*/Cache"), number(&["access:Library/Containers"])),
            ((KnownFolder::Containers, "com.example.vm/*/Cache"), number(&["access:Library/Containers"])),
            ((KnownFolder::Library, "*/Cache"), number(&["access:Library/Containers"])),
        ] {
            let point = point_passing_over(PlaceSeen::Unknown, place);

            assert_eq!(category_of(&point, "alpha.caches").without, reason, "{place:?}");
        }
    }

    #[test]
    fn a_volume_passed_over_gives_no_number() {
        let volume = Capability::Volume(VolumeKind::Removable);
        let access = FakeAccess::with(&[(Capability::AllFiles, Access::Denied), (volume, Access::Denied)])
            .guard("/Volumes/Disk", volume)
            .answering("/Volumes/Disk", Access::Denied);
        let settings = ignoring("core.scan.roots", json!(["/home", "/Volumes/Disk"]));

        let point = point(fixture(settings).access(access));

        assert_eq!(point.outcome, PointOutcome::Partial, "the volume was passed over");
        assert_eq!(category_of(&point, "beta.deps").without, None);
    }

    #[test]
    fn a_withheld_category_is_neither_listed_nor_empty() {
        let high = super::category("alpha.caches", DangerLevel::High);
        for report in [(|_, _| {}) as super::Report, |caches, out| out.push(finding(caches, ONE, kb(2)))] {
            let fixture = alpha(high.clone(), MemorySettings::default(), report).high(HighLevel::Withheld);
            let point = point(fixture);

            assert_eq!(category_ids(&point), [] as [&str; 0]);
            assert_eq!(empty_ids(&point), ["alpha.logs"]);
        }
    }

    #[test]
    fn a_module_that_is_off_has_no_empty_category() {
        let point = point(alpha(caches(), ignoring("alpha.enabled", json!(false)), |_, _| {}));

        assert_eq!((category_ids(&point), empty_ids(&point)), (vec![], vec![]));
    }

    #[test]
    fn a_category_emptied_by_an_ignored_path_is_not_empty() {
        let report: super::Report = |caches, out| out.push(finding(caches, ONE, kb(2)));

        let point = point(alpha(caches(), ignoring("core.ignore.paths", json!([ONE])), report));

        assert_eq!(category_ids(&point), [] as [&str; 0]);
        assert_eq!(empty_ids(&point), ["alpha.logs"]);
    }

    #[test]
    fn a_finding_inside_another_of_its_category_counts_once_in_the_whole() {
        // The one inside is found first: the order of the findings does not matter.
        let point = alpha_point(|caches, out| {
            out.push(finding(caches, INSIDE, kb(1)));
            out.push(finding(caches, ONE, kb(3)));
        });

        assert_eq!(category_of(&point, "alpha.caches").whole, size(3));
    }

    #[test]
    fn a_cancelled_scan_writes_no_point_even_after_a_kept_state() {
        let (held, gate) = walk().hold();
        gate.release();
        let fixture = fixture_of(held, "Example", MemorySettings::default());
        let points = Arc::clone(&fixture.points);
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
    fn a_macos_version_that_cannot_be_read_leaves_the_point_without_one() {
        let installs = Arc::new(FakeInstallRecords::default());

        let point = point(with_installs(fixture(MemorySettings::default()), &installs));

        assert_eq!(point.macos, None);
        assert_eq!(point.outcome, PointOutcome::Completed);
    }

    #[test]
    fn a_scan_of_narrower_roots_never_asks_the_macos_version() {
        let installs = Arc::new(FakeInstallRecords::default().with_version(27, 2));

        let (points, _) =
            scanned(with_installs(fixture(ignoring("core.scan.roots", json!(["~/Projects"]))), &installs));

        assert_eq!(points, []);
        assert_eq!(installs.calls(), 0);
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
        let points = Arc::clone(&fixture.points);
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

        let deps = category_of(&point, "beta.deps");
        assert_eq!((deps.size, deps.whole), (size(1), size(1)));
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
    fn an_app_open_or_closed_has_another_size_and_the_same_data() {
        // What an open app leaves out has no claim in the state; closed, both are claimed and found.
        let found: super::Report = |caches, out| {
            let app = super::installed_app(super::APP, "Example", "1.0").unwrap().bundle_id;
            out.push(finding(caches, CACHE, kb(2)).for_app(app.clone()));
            out.push(finding(caches, "/home/.cache", kb(1)).for_app(app));
        };
        let left: super::Report = |caches, out| {
            for (path, size) in [(CACHE, 2), ("/home/.cache", 1)] {
                let item = left_out(caches, "alpha.left-out.open", size);
                out.left_out(LeftOutItem { path: path.into(), ..item });
            }
        };
        let claimed = [CACHE, "/home/.cache"]
            .iter()
            .fold(home_with(&[]), |state, path| state.with_owner(path.as_ref(), caches().id()));
        let [closed, open] = [(claimed, found), (home_with(&[]), left)].map(|(state, report)| {
            let walk = ScriptedWalk::new().walked(&[CACHE, "/home/.cache"]).committing(vec![Arc::new(state)]);
            let installed = super::system(vec![example()]);
            point(alpha_over(walk, caches(), MemorySettings::default(), report).system(installed))
        });

        assert_eq!((apps(&closed), apps(&open)), (vec![("Example", 3_800)], vec![("Example", 2_800)]));
        assert_eq!((closed.apps[0].data, open.apps[0].data), (whole(2_800), whole(2_800)));
        assert_eq!(closed.apps[0].names, open.apps[0].names);
    }

    #[test]
    fn one_of_two_ignored_claims_that_goes_changes_the_number() {
        let deps = super::category("beta.deps", DangerLevel::Safe).id();
        let one = || home_with(&[]).with_owner(CACHE.as_ref(), deps);
        let settings = || ignoring("core.ignore.categories", json!(["beta.deps"]));

        let both = point_over(one().with_owner(SUPPORT.as_ref(), deps), settings(), vec![example()]);
        let left = point_over(one(), settings(), vec![example()]);

        assert_eq!((folders(&both)[0], folders(&left)[0]), (("Library", 3_200), ("Library", 4_000)));
        let claims = [
            "category:beta.deps:Library/Caches/com.example.app",
            "category:beta.deps:Library/Application Support/com.example.app",
        ];
        assert_eq!((numbers(&both)[0].1, numbers(&left)[0].1), (number(&claims), number(&claims[..1])));
    }

    #[test]
    fn an_ignored_path_that_is_no_node_gives_another_number() {
        // Inside a folder claimed whole nothing is a node: the path's bytes stay in the folder's.
        let gone = "/home/Library/Application Support/com.example.app/gone";
        let settings = || ignoring("core.ignore.paths", json!([gone]));
        let there = home_with(&[(gone, super::NodeKind::Folder, 300)]);

        let there = point_over(there, settings(), vec![example()]);
        let missing = point_over(home_with(&[]), settings(), vec![example()]);

        assert_eq!((there.apps[0].data, missing.apps[0].data), (whole(2_500), whole(2_800)));
        assert!(there.apps[0].without.is_some() && missing.apps[0].without.is_some());
        assert_ne!(there.apps[0].without, missing.apps[0].without);
        assert_ne!(numbers(&there)[0], numbers(&missing)[0]);
    }

    #[test]
    fn an_apps_own_bundle_in_the_home_is_not_its_data() {
        let bundle = "/home/Applications/Example.app";
        let folder = super::NodeKind::Folder;
        let state = home_with(&[("/home/Applications", folder, 5_000), (bundle, folder, 5_000)]);
        let app = super::InstalledApp { path: bundle.into(), ..example() };

        let point = point_over(state, MemorySettings::default(), vec![app]);

        assert_eq!((point.apps[0].size, point.apps[0].data), (whole(7_800), whole(2_800)));
        assert_eq!(point.apps[0].names, number(&[super::APP]));
    }

    #[test]
    fn a_removed_apps_folder_that_falls_to_a_shorter_id_gives_another_number_of_the_names() {
        let beta = "/home/Library/Caches/com.example.app.beta";
        let state = || home_with(&[(beta, super::NodeKind::Folder, 700)]);
        let other = super::installed_app("com.example.app.beta", "Beta", "1.0").unwrap();

        let both = point_over(state(), MemorySettings::default(), vec![example(), other]);
        let removed = point_over(state(), MemorySettings::default(), vec![example()]);

        let of = |point: &super::ScanPoint| {
            point.apps.iter().find(|app| app.id.as_str() == super::APP).map(|app| (app.data, app.names))
        };
        assert_eq!(of(&both), Some((whole(2_800), number(&[super::APP]))));
        assert_eq!(of(&removed), Some((whole(3_500), number(&[super::APP, "com.example.app.beta"]))));
    }

    #[test]
    fn a_known_folder_not_listed_in_full_makes_every_apps_data_partial() {
        let caches = "/home/Library/Caches".as_ref();
        let containers = "/home/Library/Containers";
        let denied = fresher_core::NotScanned::Unreadable(fresher_core::Unreadable::NoPermission);
        let states = [
            home_with(&[(containers, super::NodeKind::Folder, 0)]).with_not_scanned(containers.as_ref(), denied),
            home_with(&[(containers, super::NodeKind::Folder, 0)])
                .with_not_scanned(containers.as_ref(), fresher_core::NotScanned::Avoided),
            home_with(&[(containers, super::NodeKind::Collapsed, 0)]),
            home_with(&[]).with_entry_unread(caches),
            // Containers may be the entry that was not read.
            home_with(&[]).with_entry_unread("/home/Library".as_ref()),
        ];
        for state in states {
            let point = point_over(state, MemorySettings::default(), vec![example()]);

            let data = fresher_core::PointSize { partial: true, ..whole(2_800) };
            assert_eq!((point.apps[0].size, point.apps[0].data), (whole(2_800), data));
        }
    }

    #[test]
    fn an_app_not_installed_has_no_data() {
        let point = point(fixture(MemorySettings::default()).system(super::system(Vec::new())));

        assert_eq!(point.apps.len(), 1);
        let app = &point.apps[0];
        assert_eq!((app.installed, app.size, app.data, app.without, app.names), (false, size(2), size(0), None, None));
    }

    #[test]
    fn an_ignored_path_inside_a_data_folder_is_not_in_the_data_and_gives_a_number() {
        let old = "Library/Application Support/com.example.app/old";
        let point = point(fixture(ignoring("core.ignore.paths", json!([format!("/home/{old}")]))));

        let number = number(&[&format!("path:{old}")]);
        assert_eq!((point.apps[0].data, point.apps[0].without), (whole(2_500), number));
        assert_eq!(numbers(&point), [("Library", number), ("Projects", None), (".cache", None)]);
    }

    #[test]
    fn a_data_folder_below_an_ignored_path_adds_nothing_and_gives_a_number() {
        let point = point(fixture(ignoring("core.ignore.paths", json!(["/home/Library/Application Support"]))));

        let app = &point.apps[0];
        assert_eq!((app.data, app.without), (size(2), number(&["path:Library/Application Support"])));
    }

    #[test]
    fn a_category_ignored_inside_a_folder_gives_the_folder_a_number() {
        let lists = [
            ("core.ignore.categories", json!(["beta.deps"])),
            ("core.ignore.modules", json!(["beta"])),
            ("core.ignore.groups", json!(["debug"])),
        ];
        for (key, value) in lists {
            let point = point(fixture(ignoring(key, value)));

            let number = number(&["category:beta.deps:Projects/node_modules"]);
            assert_eq!(numbers(&point), [("Library", None), ("Projects", number), (".cache", None)], "{key}");
            assert_eq!(point.apps[0].without, None, "{key}");
        }
    }

    #[test]
    fn a_path_ignored_deep_inside_an_ignored_category_is_in_the_number_too() {
        let support = "/home/Library/Application Support";
        let deps = super::category("beta.deps", DangerLevel::Safe).id();
        let state = || home().with_owner(support.as_ref(), deps).with_owner(SUPPORT.as_ref(), caches().id());
        let category = ("core.ignore.categories", json!(["beta.deps"]));
        let both = MemorySettings::with(&[category.clone(), ("core.ignore.paths", json!([OLD]))]);

        let both = point_over(state(), both, vec![example()]);
        let restored = point_over(state(), MemorySettings::with(&[category]), vec![example()]);

        assert_eq!((folders(&both)[0], folders(&restored)[0]), (("Library", 5_000), ("Library", 5_000)));
        let claim = "category:beta.deps:Library/Application Support";
        assert_eq!(restored.folders[0].without, number(&[claim]));
        let path = "path:Library/Application Support/com.example.app/old";
        assert_eq!(both.folders[0].without, number(&[claim, path]));
    }

    #[test]
    fn a_folder_with_nothing_ignored_has_no_number() {
        let point = point(fixture(ignoring("core.ignore.paths", json!(["/home/.cache", "/home/not-there"]))));

        assert_eq!(numbers(&point), [("Library", None), ("Projects", None)]);
        assert_eq!(point.apps[0].without, None);
    }

    #[test]
    fn a_data_folder_not_read_in_full_makes_the_data_partial() {
        let support = "/home/Library/Application Support/com.example.app";
        let part = fresher_core::Sizes { completeness: Completeness::Partial, ..kb(1) };
        let nodes = [
            ("/home", kb(10)),
            ("/home/Library", kb(6)),
            ("/home/Library/Caches", kb(3)),
            ("/home/Library/Caches/com.example.app", kb(2)),
            ("/home/Library/Application Support", kb(1)),
            (support, part),
        ];
        let nodes = nodes.map(|(path, sizes)| (path.into(), super::NodeKind::Folder, sizes));
        let state = super::FixedDiskState::new(super::StateId::new(1), super::Timestamp::from_secs(0), nodes);
        let walk = ScriptedWalk::new().committing(vec![Arc::new(state)]);

        let point = point(fixture_of(walk, "Example", MemorySettings::default()));

        assert_eq!(point.apps[0].data, fresher_core::PointSize { partial: true, ..size(3) });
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
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use fresher_core::{
        Access, BundleId, ByteSize, CategoryIcon, Hold, IgnoredEntry, InstalledApp, KnownFolder, ModuleGroup, ModuleId,
        NodeKind, PlaceSeen, PointOutcome, PointRest, PointVolume, ScanPoint, StateId, SystemVersion, TOP_APPS,
        TOP_FOLDERS, Timestamp,
    };
    use fresher_testing::{FakeInstallRecords, FixedDiskState, installed_app};

    use super::{
        KB, MemorySettings, OLD, ONE, PointApp, PointCategory, PointFolder, PointModule, SUPPORT, TWO, alpha,
        alpha_point, caches, category_of, changed_during, empty_ids, example, finding, fixture, fixture_of,
        grown_categories, home, home_with, ignoring, kb, left_out, point, point_over, point_passing_over, point_seeing,
        point_with_documents, size, system, volumes, whole, with_installs,
    };
    use crate::testing::{Fixture, START, ScriptedWalk, TestModule, points_after, scan};

    #[test]
    fn the_same_items_not_judged_in_both_scans_leave_the_growth_of_the_rest() {
        fn of(size: u64, out: &mut dyn fresher_core::FindingSink) {
            out.push(finding(&caches(), ONE, kb(size)));
            out.not_judged(caches().id(), Path::new(TWO));
        }
        let (then, now) = (alpha_point(|_, out| of(2, out)), alpha_point(|_, out| of(400_002, out)));

        assert_eq!(grown_categories(&now, &then), [("alpha.caches", 400_000 * KB)]);
    }

    #[test]
    fn a_place_below_a_folder_folded_for_the_cache_leaves_its_modules_categories_whole() {
        let point = point_seeing(PlaceSeen::Folded, (KnownFolder::AppCaches, "*"));

        assert_eq!(category_of(&point, "alpha.caches").whole, size(2));
        assert_eq!(empty_ids(&point), ["alpha.logs", "beta.deps"]);
    }

    #[test]
    fn a_place_read_absent_or_never_walked_leaves_its_modules_categories_whole() {
        for seen in [PlaceSeen::Read, PlaceSeen::Absent, PlaceSeen::Unknown, PlaceSeen::NotScanned] {
            let point = point_seeing(seen, (KnownFolder::AppCaches, "*"));

            assert_eq!(category_of(&point, "alpha.caches").whole, size(2), "{seen:?}");
            assert_eq!(empty_ids(&point), ["alpha.logs", "beta.deps"], "{seen:?}");
        }
    }

    #[test]
    fn a_place_not_scanned_beside_the_one_passed_over_leaves_the_categories_whole() {
        let point = point_passing_over(PlaceSeen::NotScanned, (KnownFolder::AppCaches, "*"));

        assert_eq!(category_of(&point, "alpha.caches").whole, size(2));
        assert_eq!(point.categories.len(), 1);
    }

    #[test]
    fn the_same_access_gives_the_same_number_and_is_compared() {
        let then = point_with_documents(Access::Denied);
        let mut now = point_with_documents(Access::NotAsked);
        let deps = now.categories.iter_mut().find(|category| category.id.as_str() == "beta.deps").unwrap();
        (deps.size, deps.whole) = (size(200_001), size(200_001));

        assert_eq!(grown_categories(&now, &then), [("beta.deps", 200_000 * KB)]);
    }

    #[test]
    fn a_path_restored_during_the_scan_gives_its_left_outs_back_to_the_whole() {
        let report: super::Report = |caches, out| {
            out.push(finding(caches, ONE, kb(2)));
            out.left_out(left_out(caches, "alpha.left-out.open", 3));
        };
        let settings = ignoring("core.ignore.paths", serde_json::json!([TWO]));
        let entry = IgnoredEntry::Path { path: TWO.into() };

        let point = changed_during(settings, report, |engine| engine.restore_ignored(&entry).unwrap());

        let caches = category_of(&point, "alpha.caches");
        assert_eq!((caches.size, caches.whole, caches.without), (size(2), size(5), None));
    }

    #[test]
    fn an_item_left_out_for_an_open_app_is_in_the_whole_and_not_in_the_size() {
        let point = alpha_point(|caches, out| {
            out.push(finding(caches, ONE, kb(2)));
            out.left_out(left_out(caches, "alpha.left-out.open", 3));
            out.left_out(left_out(caches, "alpha.left-out.current", 4));
        });

        let caches = category_of(&point, "alpha.caches");
        assert_eq!((caches.size, caches.whole), (size(2), size(9)));
        assert_eq!(point.modules[0].size, size(2), "a module's total is of what is offered");
    }

    #[test]
    fn a_held_item_is_in_the_whole_and_not_in_the_size() {
        let point = alpha_point(|caches, out| {
            out.push(finding(caches, ONE, kb(2)));
            out.push(finding(caches, TWO, kb(5)).held(Hold::Recent, Timestamp::from_secs(1)));
        });

        let caches = category_of(&point, "alpha.caches");
        assert_eq!((caches.size, caches.whole), (size(2), size(7)));
    }

    #[test]
    fn a_category_with_nothing_offered_is_listed_with_its_whole() {
        // Nothing was read of this path, so it is not Fresher's to remove.
        let point = alpha_point(|caches, out| out.push(finding(caches, "/home/elsewhere", kb(5))));

        let caches = category_of(&point, "alpha.caches");
        assert_eq!((caches.size, caches.whole, caches.without), (size(0), size(5), None));
        assert_eq!(empty_ids(&point), ["alpha.logs"]);
    }

    #[test]
    fn a_category_looked_for_in_full_with_nothing_is_empty_with_its_revision() {
        let point = alpha_point(|_, _| {});

        assert_eq!(point.categories, []);
        let empty: Vec<_> = point.empty.iter().map(|empty| (empty.id.as_str(), empty.revision)).collect();
        assert_eq!(empty, [("alpha.caches", 2), ("alpha.logs", 1)]);
    }

    #[test]
    fn an_ignored_path_gives_its_category_a_number_and_restoring_it_takes_it_away() {
        let settings = ignoring("core.ignore.paths", serde_json::json!([TWO, "/home/elsewhere"]));
        let fixture = alpha(caches(), settings, |caches, out| {
            out.push(finding(caches, ONE, kb(2)));
            out.push(finding(caches, TWO, kb(5)));
        });
        let points = Arc::clone(&fixture.points);
        let engine = fixture.engine();

        scan(&engine);
        engine.restore_ignored(&IgnoredEntry::Path { path: TWO.into() }).unwrap();
        scan(&engine);

        let points = points_after(engine, &points);
        let [ignored, restored] = [0, 1].map(|scan| category_of(&points[scan], "alpha.caches"));
        let only_two = crate::fingerprint::fingerprint(&["path:Library/Caches/two".to_owned()].into());
        assert!(only_two.is_some());
        assert_eq!((ignored.whole, ignored.without), (size(2), only_two));
        assert_eq!((restored.whole, restored.without), (size(7), None));
    }

    #[test]
    fn a_full_scan_writes_one_point_with_its_totals() {
        let point = point(fixture(MemorySettings::default()));

        let alpha = ModuleId::new("alpha").unwrap();
        let beta = ModuleId::new("beta").unwrap();
        let expected = ScanPoint {
            at: Timestamp::from_secs(START),
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            macos: None,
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
                    whole: size(2),
                    without: None,
                },
                PointCategory {
                    id: super::category("beta.deps", fresher_core::DangerLevel::Safe).id(),
                    revision: 1,
                    name: "Beta deps".into(),
                    kind: CategoryIcon::Generic,
                    module: beta,
                    size: size(1),
                    whole: size(1),
                    without: None,
                },
            ],
            empty: Vec::new(),
            modules: vec![
                PointModule { id: alpha, name: "Alpha".into(), group: ModuleGroup::Development, size: size(2) },
                PointModule { id: beta, name: "Beta".into(), group: ModuleGroup::Debug, size: size(1) },
            ],
            apps: vec![PointApp {
                id: BundleId::new(super::APP).unwrap(),
                name: "Example".into(),
                installed: true,
                size: fresher_core::PointSize { bytes: ByteSize::new(2_800), partial: false },
                data: fresher_core::PointSize { bytes: ByteSize::new(2_800), partial: false },
                without: None,
                names: super::number(&[super::APP]),
            }],
            folders: vec![
                PointFolder { name: "Library".into(), size: size(6), without: None },
                PointFolder { name: "Projects".into(), size: size(3), without: None },
                PointFolder { name: ".cache".into(), size: size(1), without: None },
            ],
            rest: PointRest::default(),
        };
        assert_eq!(point, expected);
    }

    #[test]
    fn an_apps_data_is_its_folders_whole_with_the_claimed_caches() {
        let point = point(fixture(MemorySettings::default()));

        assert_eq!((point.apps[0].data, point.apps[0].without), (whole(2_800), None));
    }

    #[test]
    fn the_same_ignored_path_gives_the_same_number_in_two_scans() {
        let old = "/home/Library/Application Support/com.example.app/old";
        let walk = super::walk().committing(vec![Arc::new(home()), Arc::new(home())]);
        let fixture = fixture_of(walk, "Example", ignoring("core.ignore.paths", serde_json::json!([old])));
        let points = Arc::clone(&fixture.points);
        let engine = fixture.engine();

        scan(&engine);
        scan(&engine);

        let points = points_after(engine, &points);
        assert_eq!(points.len(), 2);
        assert!(points[0].apps[0].without.is_some());
        assert_eq!(points[0].apps[0].without, points[1].apps[0].without);
        assert_eq!(points[0].folders, points[1].folders);
    }

    #[test]
    fn an_ignored_path_is_out_whether_a_claim_holds_it_or_not() {
        let settings = || ignoring("core.ignore.paths", serde_json::json!([OLD]));
        let claimed = home().with_owner(SUPPORT.as_ref(), caches().id());

        let [free, claimed] = [home(), claimed].map(|state| point_over(state, settings(), vec![example()]));

        assert_eq!((free.apps[0].data, claimed.apps[0].data), (whole(2_500), whole(2_500)));
        assert_eq!(free.apps[0].without, claimed.apps[0].without);
        assert_eq!(free.folders, claimed.folders);
        assert_eq!((free.folders[0].size, free.folders[0].without.is_some()), (whole(5_700), true));
    }

    #[test]
    fn the_names_are_those_of_the_folders_without_the_saved_state() {
        let library = |name: &str| format!("/home/Library/{name}");
        let (preferences, saved) = (library("Preferences"), library("Saved Application State"));
        let (file, state) =
            (format!("{preferences}/com.example.app.plist"), format!("{saved}/com.example.app.savedState"));
        let state = home_with(&[
            (&preferences, NodeKind::Folder, 5),
            (&file, NodeKind::File, 5),
            (&saved, NodeKind::Folder, 7),
            (&state, NodeKind::Folder, 7),
        ]);

        let point = point_over(state, MemorySettings::default(), vec![example()]);

        assert_eq!((point.apps[0].data, point.apps[0].names), (whole(2_812), super::number(&[super::APP])));
    }

    #[test]
    fn a_helpers_folder_is_the_apps_data() {
        let helper = BundleId::new("com.example.app").unwrap();
        let app = installed_app("com.example.main", "Main", "1.0").unwrap();
        let app = InstalledApp { helpers: vec![helper], ..app };

        let point = point(fixture(MemorySettings::default()).system(system(vec![app])));

        assert_eq!(point.apps.len(), 1);
        assert_eq!((point.apps[0].id.as_str(), point.apps[0].data), ("com.example.main", whole(2_800)));
    }

    #[test]
    fn a_point_keeps_the_macos_version_of_its_scan() {
        let installs = Arc::new(FakeInstallRecords::default().with_version(27, 2));

        let point = point(with_installs(fixture(MemorySettings::default()), &installs));

        assert_eq!(point.macos, Some(SystemVersion { major: 27, minor: 2 }));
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
