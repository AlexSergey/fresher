//! Tests of the growth: a scan of a home compared with the point an earlier scan of it left, and what a cleanup, a put
//! back and the ignore lists do to it.

use std::path::PathBuf;
use std::sync::Arc;

use fresher_core::growth::{GrownItem, GrownKind, GrownSince, Growth};
use fresher_core::{
    Access, AppSummary, AppsQuery, Capability, CleanupId, DangerLevel, Event, GuardedFolder, InstalledApp, LeftOutItem,
    NodeKind, PastApp, PastCategory, PastEmpty, PastFolder, PastPoint, ScanPoint, Sizes, StateId, SystemPorts,
    SystemVersion, TextKey, Timestamp,
};
use fresher_testing::{FakeAccess, FakeCleaner, FakeInstallRecords, FakeInstalledApps, FixedDiskState};
use serde_json::{Value, json};

use crate::Engine;
use crate::apps::fixture::{app, at, facts, idle, system};
use crate::cleanup::testing::{echo, select, wait_for_cleanup};
use crate::testing::{
    Fixture, MemorySettings, RecordingPoints, START, ScriptedWalk, TestModule, bytes, category, finding, points_after,
    scan, text,
};

const MB: u64 = 1_000_000;
const HOUR: u64 = 3_600;
const DAY: u64 = 24 * HOUR;
/// When the earlier scan of most tests ended.
const THEN: u64 = START - 8 * DAY;

const APP: &str = "com.example.app";
const APPLE: &str = "com.apple.Photos";
const OUTSIDE: &str = "com.example.tool";
const CACHE: &str = "/home/Library/Caches/com.example.app";
const SUPPORT: &str = "/home/Library/Application Support/com.example.app";
/// What the module `alpha` left out of its logs, in the folder Recordings.
const LOG: &str = "/home/Recordings/log";
/// The log it found, in no folder of the home that is told.
const FOUND_LOG: &str = "/home/.logs";
const DEPS: &str = "/home/Projects/node_modules";

/// What the home holds, in MB: the app's cache (found by `alpha.caches`) and its support folder, the dependencies of
/// Projects (found by `beta.deps`), the log of Recordings (`alpha.logs` finds half of its size elsewhere
/// and leaves the other half out), what else is in Recordings, and more folders by name.
#[derive(Clone)]
struct Home {
    /// With 0 there is no cache at all.
    cache: u64,
    support: u64,
    deps: u64,
    log: u64,
    recordings: u64,
    more: Vec<(&'static str, u64)>,
    /// The app runs: its cache is left out, not found.
    open: bool,
    /// `alpha.logs` fills up by a change of status.
    by_status: bool,
    /// The dependencies in Documents, seen only with `documents`.
    documents: Option<Access>,
    settings: Vec<(&'static str, Value)>,
    macos: (u16, u16),
    apps: Vec<InstalledApp>,
}

impl Home {
    /// The home every test's earlier scan saw.
    fn then() -> Self {
        Self {
            cache: 100,
            support: 100,
            deps: 100,
            log: 100,
            recordings: 100,
            more: Vec::new(),
            open: false,
            by_status: false,
            documents: None,
            settings: Vec::new(),
            macos: (27, 1),
            apps: vec![app(APP, "Example")],
        }
    }

    /// [`Home::then`] with 300 MB more in the cache, 400 in the dependencies and 900 in Recordings, 400 of them log.
    fn grown() -> Self {
        Self { cache: 400, deps: 500, log: 500, recordings: 600, ..Self::then() }
    }

    fn ignoring(mut self, list: &'static str, entry: &str) -> Self {
        self.settings.push((list, json!([entry])));
        self
    }

    fn state(&self) -> FixedDiskState {
        let documents = if self.documents == Some(Access::Granted) { 500 } else { 0 };
        let more: u64 = self.more.iter().map(|(_, size)| size).sum();
        let app = self.cache + self.support;
        let mut nodes = vec![
            ("/home".to_owned(), app + self.deps + self.log + self.recordings + more + documents),
            ("/home/Library".into(), app),
            ("/home/Library/Caches".into(), self.cache),
            (CACHE.into(), self.cache),
            ("/home/Library/Application Support".into(), self.support),
            (SUPPORT.into(), self.support),
            ("/home/Projects".into(), self.deps),
            (DEPS.into(), self.deps),
            ("/home/Recordings".into(), self.log + self.recordings),
            (LOG.into(), self.log),
        ];
        nodes.extend(self.more.iter().map(|(name, size)| (format!("/home/{name}"), *size)));
        let nodes = nodes.into_iter().filter(|(path, _)| path != CACHE || self.cache > 0).map(|(path, size)| {
            let kind = if path == LOG { NodeKind::File } else { NodeKind::Folder };
            (PathBuf::from(path), kind, bytes(size * MB))
        });
        let caches = category("alpha.caches", DangerLevel::Safe).id();
        let deps = category("beta.deps", DangerLevel::Safe).id();
        let state =
            FixedDiskState::new(StateId::new(1), Timestamp::from_secs(0), nodes).with_owner(DEPS.as_ref(), deps);
        if self.open || self.cache == 0 { state } else { state.with_owner(CACHE.as_ref(), caches) }
    }

    fn walk(&self) -> ScriptedWalk {
        let walk = ScriptedWalk::new().folder("node_modules", DEPS, bytes(self.deps * MB)).walked(&[CACHE, FOUND_LOG]);
        let walk = match self.documents {
            Some(Access::Granted) => walk.folder("node_modules", "/home/Documents/node_modules", bytes(500 * MB)),
            _ => walk,
        };
        let state = Arc::new(self.state());
        walk.committing(vec![Arc::clone(&state) as _, Arc::clone(&state) as _, state])
    }

    fn fixture(&self) -> Fixture {
        self.fixture_over(self.walk())
    }

    fn fixture_over(&self, walk: ScriptedWalk) -> Fixture {
        let (cache, log, open) = (bytes(self.cache * MB), bytes(self.log / 2 * MB), self.open);
        let logs = category("alpha.logs", DangerLevel::Safe);
        let logs = if self.by_status { logs.counted_by_status() } else { logs };
        let alpha = TestModule::builder("alpha")
            .walking()
            .category("alpha.caches", DangerLevel::Safe)
            .described(logs.clone())
            .problems(&["alpha.left-out.open"])
            .on_finish(move |_, out| {
                let caches = category("alpha.caches", DangerLevel::Safe);
                if open {
                    out.left_out(left_out("alpha.caches", CACHE, cache));
                } else if cache != Sizes::ZERO {
                    let id = fresher_core::BundleId::new(APP).unwrap();
                    out.push(finding(&caches, CACHE, cache).for_app(id));
                }
                out.push(finding(&logs, FOUND_LOG, log));
                out.left_out(left_out("alpha.logs", LOG, log));
                Ok(())
            });
        let beta = TestModule::builder("beta").category("beta.deps", DangerLevel::Safe).folder("node_modules");
        let installed = self.apps.iter().fold(FakeInstalledApps::new(self.apps.clone()), |apps, app| {
            apps.with_bundle(&app.path, Ok(facts(MB, None)))
        });
        let system = SystemPorts {
            installs: Arc::new(FakeInstallRecords::default().with_version(self.macos.0, self.macos.1)),
            ..system(Arc::new(installed), idle())
        };
        let mut settings = self.settings.clone();
        let fixture = Fixture::new(walk).module(alpha).module(beta).system(system);
        let Some(documents) = self.documents else { return fixture.settings(MemorySettings::with(&settings)) };
        settings.push(("core.scan.roots", json!(["/home"])));
        settings.push(("core.access.documents", json!(true)));
        let folder = Capability::Folder(GuardedFolder::Documents);
        let access = FakeAccess::with(&[(Capability::AllFiles, Access::Denied), (folder, documents)])
            .home("/home")
            .guard("Documents", folder)
            .answering("Documents", documents);
        fixture.settings(MemorySettings::with(&settings)).access(access)
    }

    /// The point a scan of this home leaves, as the history gives it back, made at `at`.
    fn left(&self, at: u64) -> PastPoint {
        let fixture = self.fixture();
        let points = Arc::clone(&fixture.points);
        let engine = fixture.engine();
        scan(&engine);
        let points = points_after(engine, &points);
        assert_eq!(points.len(), 1);
        past(&points[0], at)
    }

    /// An engine after a scan of this home with `past` in the history.
    fn scanned(&self, past: Vec<PastPoint>) -> Engine {
        scanned(self.fixture().points(RecordingPoints::with_past(past)))
    }
}

/// An item of `category` at `path` left out because its app is open.
fn left_out(of: &'static str, path: &str, sizes: Sizes) -> LeftOutItem {
    LeftOutItem {
        category: category(of, DangerLevel::Safe).id(),
        reason: TextKey::new("alpha.left-out.open").unwrap(),
        sizes,
        path: path.into(),
        title: text("alpha.finding.title"),
        subject: None,
    }
}

/// `point` as the history gives it back, made at `at`.
fn past(point: &ScanPoint, at: u64) -> PastPoint {
    let categories = point.categories.iter().map(|category| PastCategory {
        id: category.id.as_str().into(),
        revision: category.revision,
        size: category.size,
        whole: Some(category.whole),
        without: category.without,
    });
    let empty = point.empty.iter().map(|empty| PastEmpty { id: empty.id.as_str().into(), revision: empty.revision });
    let apps = point.apps.iter().map(|app| PastApp {
        id: app.id.as_str().into(),
        installed: app.installed,
        size: app.size,
        data: Some(app.data),
        without: app.without,
        names: app.names,
    });
    let folders = point.folders.iter().map(|folder| PastFolder {
        name: folder.name.clone(),
        size: folder.size,
        without: folder.without,
    });
    PastPoint {
        at: Timestamp::from_secs(at),
        macos: point.macos,
        categories: categories.collect(),
        empty: empty.collect(),
        apps: apps.collect(),
        folders: folders.collect(),
    }
}

/// The history of one scan of [`Home::then`].
fn earlier() -> Vec<PastPoint> {
    vec![Home::then().left(THEN)]
}

fn scanned(fixture: Fixture) -> Engine {
    let engine = fixture.engine();
    scan(&engine);
    engine
}

fn growth(engine: &Engine) -> Option<Growth> {
    engine.overview().unwrap().growth
}

/// The name and the MB of each app and folder listed.
fn listed(growth: &Growth) -> Vec<(&str, u64)> {
    growth.largest.iter().map(|item| (item.name.as_str(), item.by.bytes() / MB)).collect()
}

/// The MB each category grew by and the MB cleaned of it.
fn categories(growth: &Growth) -> Vec<(&str, u64, u64)> {
    let row = |of: &fresher_core::growth::CategoryGrowth| (of.by.bytes() / MB, of.cleaned.bytes() / MB);
    growth.categories.iter().map(|of| (of.category.as_str(), row(of).0, row(of).1)).collect()
}

/// Every row with no filter.
fn rows(engine: &Engine) -> Vec<AppSummary> {
    engine.apps(AppsQuery::default()).unwrap().apps
}

/// Cleans every finding of `category`, to the Trash.
fn clean(engine: &Engine, category: &str) -> CleanupId {
    let events = engine.subscribe();
    let view = engine.prepare_cleanup(&select(&[], &[(category, &[])])).unwrap();
    let id = engine.confirm_cleanup(&echo(&view, "trash")).unwrap();
    wait_for_cleanup(&events);
    id
}

mod negative {
    use std::sync::Arc;

    use fresher_core::{
        Access, FindingId, IgnoreTarget, IgnoredEntry, ItemOutcome, ModuleGroup, PointsError, PutBackOutcome,
        ScanOutcome, SkipReason, UninstallChoice, WalkError,
    };
    use fresher_testing::MemoryCleanupJournal;

    use super::*;
    use crate::cleanup::testing::{Panicking, item, record};

    #[test]
    fn a_history_that_cannot_be_read_gives_no_growth_and_the_same_events() {
        let events = |points: RecordingPoints| {
            let engine = Home::grown().fixture().points(points).engine();
            let events = scan(&engine);
            (events, growth(&engine))
        };
        let (without_history, nothing) = events(RecordingPoints::default());
        assert_eq!(nothing, None);

        for error in [PointsError::NewerVersion, PointsError::Unreadable] {
            let (seen, growth) = events(RecordingPoints::failing_past(error));

            assert_eq!(growth, None);
            assert_eq!(seen, without_history);
        }
    }

    #[test]
    fn without_a_reference_the_journal_is_not_read() {
        let too_young = Home::then().left(START - 19 * HOUR);
        let fixture = Home::grown().fixture().points(RecordingPoints::with_past(vec![too_young]));
        let (journal, points) = (Arc::clone(&fixture.journal), Arc::clone(&fixture.points));

        let engine = scanned(fixture);

        assert_eq!((points.reads(), journal.reads()), (1, 0));
        assert_eq!(growth(&engine), None);
    }

    #[test]
    fn a_stopped_scan_reads_no_history() {
        let home = Home::grown();
        let walk = home.walk().failing_commit(WalkError::Cancelled);
        let fixture = home.fixture_over(walk).points(RecordingPoints::with_past(earlier()));
        let points = Arc::clone(&fixture.points);
        let engine = fixture.engine();

        let events = scan(&engine);

        assert!(matches!(events.last(), Some(Event::ScanFinished { outcome: ScanOutcome::Stopped, .. })));
        assert_eq!((points.reads(), growth(&engine)), (0, None));
    }

    #[test]
    fn a_scan_of_narrower_roots_reads_no_history() {
        let mut home = Home::grown();
        home.settings.push(("core.scan.roots", json!(["/home/Projects"])));
        let fixture = home.fixture().points(RecordingPoints::with_past(earlier()));
        let points = Arc::clone(&fixture.points);

        let engine = scanned(fixture);

        assert_eq!((points.reads(), growth(&engine)), (0, None));
    }

    #[test]
    fn an_unchanged_home_has_no_growth() {
        assert_eq!(growth(&Home::then().scanned(earlier())), None);
    }

    #[test]
    fn a_new_scan_clears_the_growth_at_its_start() {
        let home = Home::grown();
        let (walk, gate) = home.walk().hold();
        gate.release();
        let engine = scanned(home.fixture_over(walk).points(RecordingPoints::with_past(earlier())));
        assert!(growth(&engine).is_some());

        gate.close();
        let events = engine.subscribe();
        engine.start_scan(crate::ScanMode::Auto).unwrap();
        while !matches!(events.recv().unwrap(), Event::ScanStarted { .. }) {}

        assert_eq!(growth(&engine), None);
        assert_eq!(rows_grew(&engine), []);
        gate.release();
        crate::testing::wait_for_finish(&events);
        assert!(growth(&engine).is_some());
    }

    /// What each app's row says, the last committed state's bundles measured or not.
    fn rows_grew(engine: &Engine) -> Vec<GrownSince> {
        engine
            .apps(AppsQuery::default())
            .map(|view| view.apps.iter().filter_map(|row| row.grew).collect())
            .unwrap_or_default()
    }

    #[test]
    fn an_app_closed_since_the_reference_has_no_growth() {
        let open = Home { open: true, cache: 400, ..Home::then() };
        let closed = Home { open: false, ..open.clone() };

        assert_eq!(growth(&closed.scanned(vec![open.left(THEN)])), None);
    }

    #[test]
    fn a_category_restored_since_the_reference_has_no_growth() {
        let ignored = Home::then().ignoring("core.ignore.categories", "beta.deps");
        let past = vec![Home::then().left(THEN), ignored.left(START - HOUR)];

        let grown = growth(&Home::grown().scanned(past)).unwrap();

        assert_eq!(categories(&grown), [("alpha.caches", 300, 0), ("alpha.logs", 200, 0)]);
        assert_eq!(listed(&grown), [("Recordings", 900), ("Example", 300)], "nor the folder that holds it");
    }

    #[test]
    fn a_category_that_fills_up_by_status_has_no_growth() {
        let by_status = |home| Home { by_status: true, ..home };

        let grown = growth(&by_status(Home::grown()).scanned(vec![by_status(Home::then()).left(THEN)])).unwrap();

        assert_eq!(categories(&grown), [("alpha.caches", 300, 0), ("beta.deps", 400, 0)]);
    }

    #[test]
    fn an_access_given_since_the_reference_has_no_growth() {
        let denied = Home { documents: Some(Access::Denied), ..Home::then() };
        let granted = Home { documents: Some(Access::Granted), ..Home::then() };

        assert_eq!(growth(&granted.scanned(vec![denied.left(THEN)])), None);
    }

    #[test]
    fn a_cleanup_drops_the_growth_of_what_it_touched_and_keeps_the_rest() {
        let engine = Home::grown().scanned(earlier());

        clean(&engine, "alpha.caches");

        let after = growth(&engine).unwrap();
        assert_eq!(listed(&after), [("Recordings", 900), ("Projects", 400)]);
        assert_eq!(categories(&after), [("alpha.caches", 0, 400), ("alpha.logs", 200, 0), ("beta.deps", 400, 0)]);
        assert_eq!(rows_grew(&engine), []);
    }

    #[test]
    fn a_failed_item_drops_the_growth_of_its_place_and_a_skipped_one_keeps_it() {
        let failed = ItemOutcome::Failed { reason: text("test.failed") };
        let skipped = ItemOutcome::Skipped { reason: SkipReason::Protected };
        for (outcome, kept) in [(failed, false), (skipped, true)] {
            // Finding 1 is the dependencies: the walk finds them before any `finish`.
            let cleaner = FakeCleaner::default().ending(FindingId::new(1), outcome);
            let points = RecordingPoints::with_past(earlier());
            let engine = scanned(Home::grown().fixture().cleaner(Arc::new(cleaner)).points(points));

            clean(&engine, "beta.deps");

            let after = growth(&engine).unwrap();
            assert_eq!(listed(&after).contains(&("Projects", 400)), kept);
            assert_eq!(categories(&after).contains(&("beta.deps", 400, 0)), kept);
        }
    }

    #[test]
    fn a_cleanup_that_never_told_how_its_item_ended_drops_the_growth_of_its_place() {
        let cleaner = Arc::new(Panicking(FakeCleaner::default()));
        let engine = scanned(Home::grown().fixture().cleaner(cleaner).points(RecordingPoints::with_past(earlier())));

        clean(&engine, "beta.deps");

        let after = growth(&engine).unwrap();
        assert_eq!(listed(&after), [("Recordings", 900), ("Example", 300)]);
        assert_eq!(categories(&after), [("alpha.caches", 300, 0), ("alpha.logs", 200, 0)]);
    }

    /// Uninstalls the one app of `engine` and keeps its data.
    fn uninstall(engine: &Engine) {
        let events = engine.subscribe();
        let view = engine.prepare_uninstall(rows(engine)[0].app, UninstallChoice::KeepData).unwrap();
        engine.confirm_cleanup(&echo(&view, "trash")).unwrap();
        wait_for_cleanup(&events);
    }

    #[test]
    fn an_uninstall_that_keeps_the_data_drops_the_growth_of_the_app() {
        let then = Home { cache: 0, ..Home::then() };
        let cleaner = Arc::new(FakeCleaner::default());
        let fixture = Home { support: 400, ..then.clone() }.fixture().cleaner(Arc::clone(&cleaner));
        let engine = scanned(fixture.points(RecordingPoints::with_past(vec![then.left(THEN)])));
        assert_eq!(listed(&growth(&engine).unwrap()), [("Example", 300)]);

        uninstall(&engine);

        let moved: Vec<PathBuf> = cleaner.executed()[0].items[0].action().parts().to_vec();
        assert_eq!(moved, [PathBuf::from("/Applications/Example.app")], "none of its data went");
        let after = growth(&engine).unwrap();
        assert_eq!((listed(&after), after.cleaned.bytes()), (vec![], MB));
    }

    #[test]
    fn cleaning_a_pick_of_largest_drops_the_growth_of_the_folder_that_holds_it() {
        let engine = Home::grown().scanned(earlier());
        let log = engine.disk_state().unwrap().unwrap().find(LOG.as_ref()).unwrap();
        let pick = engine.pick_own_item(log).unwrap();

        let events = engine.subscribe();
        let view = engine.prepare_cleanup(&select(&[pick.id().get()], &[])).unwrap();
        engine.confirm_cleanup(&echo(&view, "trash")).unwrap();
        wait_for_cleanup(&events);

        let after = growth(&engine).unwrap();
        assert_eq!(listed(&after), [("Projects", 400), ("Example", 300)]);
        assert_eq!(categories(&after), [("alpha.caches", 300, 0), ("beta.deps", 400, 0)]);
        assert_eq!(after.cleaned.bytes(), 500 * MB);
    }

    #[test]
    fn ignoring_a_module_or_a_group_drops_the_growth_of_its_categories_and_what_holds_them() {
        let module = IgnoreTarget::Module { module: "alpha".into() };
        let group = IgnoreTarget::Group { group: ModuleGroup::Development };
        for (target, folders, told) in [
            (module, vec![("Recordings", 900), ("Projects", 400)], vec![("beta.deps", 400, 0)]),
            (group, vec![("Recordings", 900)], vec![]),
        ] {
            let engine = Home::grown().scanned(earlier());

            engine.ignore(&target).unwrap();

            let after = growth(&engine).unwrap();
            assert_eq!((listed(&after), categories(&after)), (folders, told), "{target:?}");
        }
    }

    #[test]
    fn a_put_back_drops_the_growth_of_the_places_it_fills_again() {
        let engine = Home::grown().scanned(earlier());
        let id = clean(&engine, "beta.deps");
        // The next scan sees them there again, so it tells their growth.
        scan(&engine);
        assert!(listed(&growth(&engine).unwrap()).contains(&("Projects", 400)));

        assert_eq!(engine.put_back(id, None).unwrap().items[0].outcome, PutBackOutcome::PutBack);

        let after = growth(&engine).unwrap();
        assert_eq!(listed(&after), [("Recordings", 900), ("Example", 300)]);
        assert_eq!(categories(&after), [("alpha.caches", 300, 0), ("alpha.logs", 200, 0)]);
    }

    #[test]
    fn ignoring_a_path_drops_the_growth_of_the_folder_that_holds_it() {
        let engine = Home::grown().scanned(earlier());

        engine.ignore(&IgnoreTarget::Finding { finding: FindingId::new(1) }).unwrap();

        let after = growth(&engine).unwrap();
        assert_eq!(listed(&after), [("Recordings", 900), ("Example", 300)]);
        assert_eq!(categories(&after), [("alpha.caches", 300, 0), ("alpha.logs", 200, 0)]);
    }

    #[test]
    fn ignoring_a_folder_drops_the_growth_of_what_lies_in_it() {
        // No finding is in the support folder: only its place tells that it is ignored.
        let engine = Home { support: 400, ..Home::then() }.scanned(earlier());
        assert_eq!(listed(&growth(&engine).unwrap()), [("Example", 300)]);

        engine.update_setting(ignored_path("/home/Library/Application Support")).unwrap();

        assert_eq!(growth(&engine), None);
    }

    #[test]
    fn ignoring_the_path_of_a_left_out_item_drops_the_growth_of_its_category() {
        let engine = Home::grown().scanned(earlier());

        engine.update_setting(ignored_path(LOG)).unwrap();

        let after = growth(&engine).unwrap();
        assert_eq!(categories(&after), [("alpha.caches", 300, 0), ("beta.deps", 400, 0)]);
        assert_eq!(listed(&after), [("Projects", 400), ("Example", 300)]);
    }

    fn ignored_path(path: &str) -> fresher_core::SettingUpdate {
        let value = json!({ "kind": "paths", "value": [path] });
        serde_json::from_value(json!({ "key": "core.ignore.paths", "value": value })).unwrap()
    }

    #[test]
    fn ignoring_a_category_drops_its_growth_its_sums_and_the_app_that_holds_it() {
        let journal = MemoryCleanupJournal::default();
        record(&journal, THEN + DAY, vec![item(0, "alpha.caches", CACHE, 30 * MB), item(1, "beta.deps", DEPS, MB)]);
        let points = RecordingPoints::with_past(earlier());
        let engine = scanned(Home::grown().fixture().journal(journal).points(points));

        engine.ignore(&IgnoreTarget::Category { category: "alpha.caches".into() }).unwrap();

        let after = growth(&engine).unwrap();
        assert_eq!(listed(&after), [("Recordings", 900), ("Projects", 400)]);
        assert_eq!(categories(&after), [("alpha.logs", 200, 0), ("beta.deps", 400, 1)]);
        assert_eq!(after.cleaned.bytes(), MB);
    }

    #[test]
    fn ignoring_a_path_takes_what_was_cleaned_there_out_of_the_sums() {
        let journal = MemoryCleanupJournal::default();
        let old = "/home/Projects/old/node_modules";
        record(&journal, THEN + DAY, vec![item(0, "beta.deps", old, 30 * MB), item(1, "beta.deps", "/home/x", MB)]);
        let points = RecordingPoints::with_past(earlier());
        let engine = scanned(Home::grown().fixture().journal(journal).points(points));
        assert_eq!(growth(&engine).unwrap().cleaned.bytes(), 31 * MB);

        engine.update_setting(ignored_path("/home/Projects/old")).unwrap();

        let after = growth(&engine).unwrap();
        assert_eq!((after.cleaned.bytes(), categories(&after)[2]), (MB, ("beta.deps", 400, 1)));
    }

    #[test]
    fn a_change_of_the_ignore_lists_without_a_growth_or_of_another_setting_reads_no_journal() {
        let ignored = IgnoreTarget::Category { category: "alpha.caches".into() };
        let motion = json!({ "key": "core.motion", "value": { "kind": "choice", "value": "reduced" } });
        let nothing = Home::grown().fixture();
        let grown = Home::grown().fixture().points(RecordingPoints::with_past(earlier()));
        let journals = [Arc::clone(&nothing.journal), Arc::clone(&grown.journal)];
        let (nothing, grown) = (scanned(nothing), scanned(grown));
        let reads = journals.each_ref().map(|journal| journal.reads());

        nothing.ignore(&ignored).unwrap();
        grown.update_setting(serde_json::from_value(motion).unwrap()).unwrap();

        assert_eq!(journals.map(|journal| journal.reads()), reads);
    }

    #[test]
    fn an_app_without_a_row_on_apps_is_named_and_not_listed() {
        let apple = at(app(APPLE, "Photos"), "/Applications/Photos.app");
        let outside = at(app(OUTSIDE, "Tool"), "/home/Tools/Tool.app");
        let places = [APPLE, OUTSIDE].map(|id| format!("Library/Application Support/{id}"));
        let with = |size| Home {
            more: places.clone().map(|place| (&*place.leak(), size)).into(),
            apps: vec![app(APP, "Example"), apple.clone(), outside.clone()],
            ..Home::then()
        };
        let grown = growth(&Home { cache: 400, ..with(401) }.scanned(vec![with(1).left(THEN)])).unwrap();

        let rows: Vec<_> = grown.largest.iter().map(|item| (item.name.as_str(), item.listed)).collect();
        assert_eq!(rows, [("Photos", false), ("Tool", false), ("Example", true)]);
    }

    #[test]
    fn restoring_it_does_not_bring_it_back() {
        let engine = Home::grown().scanned(earlier());
        engine.ignore(&IgnoreTarget::Finding { finding: FindingId::new(1) }).unwrap();
        let ignored = growth(&engine);

        engine.restore_ignored(&IgnoredEntry::Path { path: DEPS.into() }).unwrap();

        assert_eq!(growth(&engine), ignored);
    }

    #[test]
    fn what_is_ignored_while_the_growth_is_worked_out_is_not_told() {
        let engine = Home::grown().scanned(earlier());
        let worked_out = engine.shared.results.lock().unwrap().growth().unwrap().clone();
        engine.ignore(&IgnoreTarget::Category { category: "beta.deps".into() }).unwrap();

        engine.shared.results.lock().unwrap().keep_growth(Some(worked_out));

        let kept = growth(&engine).unwrap();
        assert_eq!(listed(&kept), [("Recordings", 900), ("Example", 300)]);
        assert_eq!(categories(&kept), [("alpha.caches", 300, 0), ("alpha.logs", 200, 0)]);
    }

    #[test]
    fn another_copy_of_an_app_has_no_growth() {
        let copy = at(app(APP, "Example"), "/Applications/Old/Example.app");
        let home = Home { apps: vec![app(APP, "Example"), copy], ..Home::grown() };
        let engine = home.scanned(vec![Home { apps: home.apps.clone(), ..Home::then() }.left(THEN)]);

        let rows = rows(&engine);

        let copies: Vec<(bool, bool)> = rows.iter().map(|row| (row.copy_of.is_some(), row.grew.is_some())).collect();
        assert_eq!(copies, [(false, true), (true, false)]);
    }

    #[test]
    fn a_serialized_growth_holds_no_path() {
        let engine = Home::grown().scanned(earlier());

        let json = serde_json::to_string(&growth(&engine).unwrap()).unwrap();

        assert!(json.contains("Recordings"));
        assert!(!json.contains('/'), "{json}");
    }
}

mod positive {
    use fresher_core::{IgnoreTarget, IgnoredEntry, PutBackOutcome};
    use fresher_testing::MemoryCleanupJournal;

    use super::*;
    use crate::cleanup::testing::{item, record};

    #[test]
    fn an_app_a_folder_and_a_category_that_grew_are_in_the_first_overview_after_the_scan() {
        let fixture = Home::grown().fixture().points(RecordingPoints::with_past(earlier()));
        let (journal, points) = (Arc::clone(&fixture.journal), Arc::clone(&fixture.points));
        let engine = scanned(fixture);
        let reads = (points.reads(), journal.reads());

        let grown = growth(&engine).unwrap();

        let item = |kind, name: &str, by: u64| GrownItem {
            kind,
            name: name.into(),
            by: bytes(by * MB).allocated,
            listed: kind == GrownKind::App,
        };
        assert_eq!(
            grown.largest,
            [
                item(GrownKind::Folder, "Recordings", 900),
                item(GrownKind::Folder, "Projects", 400),
                item(GrownKind::App, "Example", 300)
            ]
        );
        assert_eq!(categories(&grown), [("alpha.caches", 300, 0), ("alpha.logs", 200, 0), ("beta.deps", 400, 0)]);
        assert_eq!((grown.since, grown.macos, grown.more), (Timestamp::from_secs(THEN), None, 0));
        assert_eq!((points.reads(), journal.reads()), reads, "an overview reads no file");
    }

    #[test]
    fn the_point_is_compared_before_it_is_appended() {
        let fixture = Home::grown().fixture().points(RecordingPoints::with_past(earlier()));
        let points = Arc::clone(&fixture.points);

        points_after(scanned(fixture), &points);

        assert_eq!(points.reads_before_appends(), [1]);
    }

    #[test]
    fn past_five_the_rest_are_counted() {
        let names = ["A", "B", "C", "D", "E"];
        let with = |size| Home { more: names.map(|name| (name, size)).into(), ..Home::then() };
        let home = Home { cache: 400, ..with(301) };

        let grown = growth(&home.scanned(vec![with(1).left(THEN)])).unwrap();

        assert_eq!(listed(&grown), [("A", 300), ("B", 300), ("C", 300), ("D", 300), ("E", 300)]);
        assert_eq!(grown.more, 1);
    }

    #[test]
    fn the_macos_update_in_between_is_named() {
        let home = Home { macos: (27, 2), ..Home::grown() };
        let past = earlier();
        assert_eq!(past[0].macos, Some(SystemVersion { major: 27, minor: 1 }));

        assert_eq!(growth(&home.scanned(past)).unwrap().macos.as_deref(), Some("27.2"));
    }

    /// An engine after a scan of `home`, after the earlier one, with 30 MB of the caches cleaned in between and 1 MB
    /// before both.
    fn cleaned_before(home: &Home) -> Engine {
        let journal = MemoryCleanupJournal::default();
        record(&journal, THEN - 1, vec![item(0, "alpha.caches", CACHE, MB)]);
        record(&journal, THEN + DAY, vec![item(0, "alpha.caches", CACHE, 30 * MB)]);
        scanned(home.fixture().journal(journal).points(RecordingPoints::with_past(earlier())))
    }

    #[test]
    fn a_cleanup_since_the_reference_is_summed_by_category() {
        let grown = growth(&cleaned_before(&Home::grown())).unwrap();

        assert_eq!(categories(&grown)[0], ("alpha.caches", 300, 30));
        assert_eq!(grown.cleaned.bytes(), 30 * MB);
    }

    #[test]
    fn a_cleanup_after_the_scan_adds_to_the_sums() {
        let engine = cleaned_before(&Home::grown());

        clean(&engine, "alpha.caches");
        clean(&engine, "beta.deps");

        let after = growth(&engine).unwrap();
        assert_eq!(categories(&after), [("alpha.caches", 0, 430), ("alpha.logs", 200, 0), ("beta.deps", 0, 500)]);
        assert_eq!(after.cleaned.bytes(), 930 * MB);
    }

    #[test]
    fn a_put_back_takes_its_item_out_of_the_sums() {
        let engine = cleaned_before(&Home::grown());
        let id = clean(&engine, "alpha.caches");

        assert_eq!(engine.put_back(id, None).unwrap().items[0].outcome, PutBackOutcome::PutBack);

        let after = growth(&engine).unwrap();
        assert_eq!(categories(&after)[0], ("alpha.caches", 0, 30));
        assert_eq!(after.cleaned.bytes(), 30 * MB);
    }

    #[test]
    fn restoring_a_category_brings_what_was_cleaned_of_it_back_and_not_its_growth() {
        let engine = cleaned_before(&Home::grown());
        engine.ignore(&IgnoreTarget::Category { category: "alpha.caches".into() }).unwrap();
        assert_eq!(growth(&engine).unwrap().cleaned.bytes(), 0);

        engine.restore_ignored(&IgnoredEntry::Category { category: "alpha.caches".into() }).unwrap();

        let after = growth(&engine).unwrap();
        assert_eq!(categories(&after)[0], ("alpha.caches", 0, 30));
        assert_eq!(after.cleaned.bytes(), 30 * MB);
    }

    #[test]
    fn nothing_grown_and_something_cleaned_is_told() {
        let grown = growth(&cleaned_before(&Home::then())).unwrap();

        assert_eq!(grown.largest, []);
        assert_eq!(categories(&grown), [("alpha.caches", 0, 30)]);
    }

    #[test]
    fn an_apps_row_says_how_much_its_data_grew_and_since_when() {
        let engine = Home::grown().scanned(earlier());

        let row = rows(&engine).remove(0);

        let grew = GrownSince { by: bytes(300 * MB).allocated, since: Timestamp::from_secs(THEN) };
        assert_eq!(row.grew, Some(grew));
        assert_eq!(engine.app(row.app).unwrap().summary.grew, Some(grew), "its page says the same");
    }
}
