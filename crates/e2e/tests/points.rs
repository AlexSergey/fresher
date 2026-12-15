//! The scan points end to end: the engine with the real scanner on a fixture home and the real `points.jsonl` in a
//! temporary data folder. A scan over the whole scope keeps one point, with the categories and the home's top-level
//! folders and nothing below them; a cancelled scan, a scan of a narrower root and what is ignored keep nothing.
//! And what grew since an earlier point (plan 010), on a home with every way to tell a wrong growth.

#[cfg(test)]
#[expect(dead_code, reason = "the points flows write no golden file")]
mod support;

#[cfg(test)]
#[path = "app/mod.rs"]
#[expect(dead_code, reason = "the fixture home is shared; the points flows use its engine and scan only")]
mod app;

#[cfg(test)]
#[path = "growth_home/mod.rs"]
#[expect(dead_code, reason = "the growth flows' home is shared; the points flows scan no home on a disk")]
mod growth_home;

#[cfg(test)]
mod points {
    use std::collections::BTreeSet;
    use std::path::Path;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    use fresher_core::{
        Access, Capability, ChangeJournal, Event, FindingOrder, FindingSet, FindingsQuery, FolderIdentity,
        FolderListing, FolderReader, PointOutcome, ReadError, ScanOutcome, ScanPoint, SettingUpdate, SettingValue,
    };
    use fresher_engine::Engine;
    use fresher_scanner::StdReader;
    use fresher_store::{DataFolder, FileScanPoints, PointsRead, StoredPoint};
    use fresher_testing::{FakeAccess, FakeChangeJournal};

    use crate::app::{Home, engine_with_points, home};
    use crate::growth_home::{Home as GrowthHome, IGNORED};

    /// The reader behind a gate: while it is closed, a read waits and says so.
    #[derive(Debug)]
    pub(super) struct Gated {
        pub(super) open: AtomicBool,
        pub(super) waiting: AtomicBool,
    }

    impl FolderReader for Gated {
        fn identify(&self, path: &Path) -> Result<FolderIdentity, ReadError> {
            StdReader::new().identify(path)
        }

        fn access(&self, path: &Path) -> Result<fresher_core::EntryAccess, ReadError> {
            StdReader::new().access(path)
        }

        fn read(&self, path: &Path, expected: FolderIdentity, out: &mut FolderListing) -> Result<(), ReadError> {
            let deadline = Instant::now() + Duration::from_secs(30);
            while !self.open.load(Ordering::Acquire) && Instant::now() < deadline {
                self.waiting.store(true, Ordering::Release);
                std::thread::sleep(Duration::from_millis(10));
            }
            StdReader::new().read(path, expected, out)
        }

        fn head(&self, folder: &Path, name: &str, limit: usize) -> Result<Vec<u8>, ReadError> {
            StdReader::new().head(folder, name, limit)
        }
    }

    /// Real bytes in two files of the fixture home, which the fixture's files are sparse and a point counts allocated bytes.
    fn fill(home: &Home) {
        for file in ["Library/Caches/com.example.editor/Cache.db", "Projects/app/package.json"] {
            std::fs::write(home.root.join(file), vec![1_u8; 65_536]).unwrap();
        }
    }

    /// The fixture home with an engine that keeps its points in the home's data folder, the reader as given.
    pub(super) fn kept(reader: Arc<dyn FolderReader>) -> Home {
        kept_with(reader, |_| FakeAccess::with(&[(Capability::AllFiles, Access::Unknown)]))
    }

    /// [`kept`] with the access `access` gives for the home's path.
    pub(super) fn kept_with(reader: Arc<dyn FolderReader>, access: impl Fn(&Path) -> FakeAccess) -> Home {
        let journal: Arc<dyn ChangeJournal> = Arc::new(FakeChangeJournal::default());
        let home = home("scan-basic.toml", Arc::clone(&journal));
        fill(&home);
        let points = Arc::new(FileScanPoints::new(&DataFolder::open(home.data.path()).unwrap()));
        let access = access(&home.root);
        let engine: Engine = engine_with_points(&home.root, home.data.path(), journal, reader, access, points);
        Home { engine, ..home }
    }

    pub(super) fn read(home: &Home) -> PointsRead {
        FileScanPoints::new(&DataFolder::open(home.data.path()).unwrap()).read().unwrap()
    }

    /// The points once there are `count` of them: a point is written just after `ScanFinished`, so the read waits for
    /// it, up to 30 s.
    pub(super) fn read_until(home: &Home, count: usize) -> PointsRead {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let points = read(home);
            if points.count() >= count || Instant::now() >= deadline {
                return points;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Runs a whole scan over a home that now holds a `Barrier` folder and waits for the point that shows it. A point
    /// is appended by the scan's own thread just after `ScanFinished`, and the store's lock serialises appends: a
    /// stray point of an earlier scan, which cannot show `Barrier`, would be appended long before this scan finishes
    /// its walk, so once this one is read every point there is is read.
    pub(super) fn barrier(home: &Home) -> PointsRead {
        std::fs::create_dir(home.root.join("Barrier")).unwrap();
        std::fs::write(home.root.join("Barrier/data.bin"), vec![1_u8; 65_536]).unwrap();
        let whole = SettingValue::Folders(vec!["~".into()]);
        home.engine.update_setting(SettingUpdate { key: "core.scan.roots".into(), value: whole }).unwrap();
        crate::app::scan(&home.engine);
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let points = read(home);
            let seen = points.points().iter().any(|point| point.folders().iter().any(|f| f.name() == "Barrier"));
            if seen || Instant::now() >= deadline {
                return points;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    pub(super) fn finished(events: &[Event]) -> ScanOutcome {
        events
            .iter()
            .find_map(|event| match event {
                Event::ScanFinished { outcome, .. } => Some(outcome.clone()),
                _ => None,
            })
            .unwrap()
    }

    /// Every text a point holds.
    pub(super) fn texts(point: &StoredPoint) -> Vec<String> {
        let mut texts = vec![point.app_version().to_owned()];
        for category in point.categories() {
            texts.extend([category.id(), category.name(), category.module()].map(str::to_owned));
        }
        texts.extend(point.empty().iter().map(|empty| empty.id().to_owned()));
        for module in point.modules() {
            texts.extend([module.id(), module.name()].map(str::to_owned));
        }
        for app in point.apps() {
            texts.extend([app.id(), app.name()].map(str::to_owned));
        }
        texts.extend(point.folders().iter().map(|folder| folder.name().to_owned()));
        texts
    }

    /// The names of the fixture home's own children.
    pub(super) fn children(home: &Home) -> BTreeSet<String> {
        std::fs::read_dir(&home.root)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }

    /// The point of the rich home shows what `two_scans_of_an_unchanged_home_tell_no_growth` stands on: several
    /// modules, an app with data, projects, an ignored folder, an ignored category and an item held back.
    pub(super) fn assert_rich(home: &GrowthHome, point: &ScanPoint) {
        assert_eq!(point.outcome, PointOutcome::Completed);
        let modules: BTreeSet<&str> = point.categories.iter().map(|category| category.module.as_str()).collect();
        for module in
            ["app-caches", "app-leftovers", "dev-caches", "downloads", "jetbrains", "logs", "stale-projects", "temp"]
        {
            assert!(modules.contains(module), "{module}: {modules:?}");
        }
        assert!(point.categories.iter().all(|category| !category.whole.partial), "{:?}", point.categories);
        let editor = point.apps.iter().find(|app| app.name == "Editor").unwrap();
        assert!(editor.data.bytes.bytes() > 0 && !editor.data.partial, "{editor:?}");
        assert!(editor.names.is_some() && editor.without.is_some(), "{editor:?}");
        let folder = |name: &str| point.folders.iter().find(|folder| folder.name == name).unwrap();
        assert!(folder("Media").without.is_some() && folder("Recordings").without.is_none());
        assert!(!folder("Code").size.partial);
        assert!(point.categories.iter().all(|category| category.id.as_str() != IGNORED));
        assert!(point.empty.iter().all(|category| category.id.as_str() != IGNORED));
        let held = FindingsQuery::new(None, None, FindingOrder::Found, 0, 100).of_set(FindingSet::HeldBack);
        assert!(home.flow.engine.findings(&held).unwrap().total > 0);
    }

    /// Nothing of the rich home grew up to `now`, the last scan, and not because it was silenced: each entry named here
    /// is compared, and grew by no byte. The other categories fill up by a change of status, so they are never
    /// compared.
    pub(super) fn assert_compared_and_unchanged(home: &GrowthHome, now: &ScanPoint) {
        let grew = home.grew_by(1, now);
        assert!(grew.apps.is_empty() && grew.folders.is_empty() && grew.categories.is_empty(), "{grew:?}");
        assert_eq!(home.flow.engine.overview().unwrap().growth, None);

        let compared = home.grew_by(0, now);
        let apps: Vec<_> = compared.apps.iter().map(|app| (app.name.as_str(), app.by.bytes())).collect();
        assert_eq!(apps, [("Editor", 0)]);
        let folders: Vec<_> = compared.folders.iter().map(|folder| (folder.name.as_str(), folder.by.bytes())).collect();
        assert_eq!(folders, ["Code", "Documents", "Downloads", "Media", "Recordings"].map(|name| (name, 0)));
        let categories: BTreeSet<_> = compared.categories.iter().map(|(id, by)| (id.as_str(), by.bytes())).collect();
        let expected = [
            "app-caches.library-caches",
            "dev-caches.yarn",
            "downloads.unfinished",
            "jetbrains.caches",
            "logs.app-logs",
            "stale-projects.build-output",
            "stale-projects.dependencies",
            "stale-projects.python-environments",
            "stale-projects.tool-caches",
            "temp.old-files",
        ];
        assert_eq!(categories, expected.map(|id| (id, 0)).into());
    }

    pub(super) fn plain_reader() -> Arc<dyn FolderReader> {
        Arc::new(StdReader::new())
    }
}

mod negative {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use fresher_core::{
        Access, Capability, GuardedFolder, IgnoreTarget, ScanOutcome, ScanPoint, SettingUpdate, SettingValue,
    };

    use super::points::{
        Gated, assert_compared_and_unchanged, assert_rich, barrier, finished, kept, kept_with, plain_reader, read_until,
    };
    use crate::app::scan;
    use crate::growth_home::{DAY, Home, KEEP, LARGE};
    use fresher_testing::FakeAccess;

    /// The home has each kind of thing a comparison could take for growth: it is compared by the byte, after a scan in
    /// full, after one that reads only what changed, and eight days later, when items turned old.
    #[test]
    fn two_scans_of_an_unchanged_home_tell_no_growth() {
        let home = Home::new();
        let first = home.scanned();
        assert_rich(&home, &first);
        home.backdated(|_| {});

        for scan in [Home::scanned, Home::rescanned] {
            let second = scan(&home);
            assert_eq!(second, first);
            assert_compared_and_unchanged(&home, &second);
        }

        home.clock.advance(std::time::Duration::from_secs(8 * DAY));
        let later = home.scanned();

        assert_ne!(later.categories, first.categories, "nothing turned old in eight days");
        assert_compared_and_unchanged(&home, &later);
    }

    #[test]
    fn a_broken_points_file_changes_no_scan() {
        let told = |home: &Home| -> (Vec<String>, ScanOutcome, Vec<(String, String)>) {
            let events = home.flow.scan();
            let kinds = events
                .iter()
                .map(|event| serde_json::to_value(event).unwrap()["type"].as_str().unwrap().to_owned())
                .filter(|kind| kind != "scan-progress" && kind != "findings-added")
                .collect();
            (kinds, finished(&events), home.flow.findings())
        };
        let home = Home::new();
        let whole = told(&home);

        for history in ["not a points file\n", "{\"format\":\"scan-points\",\"version\":2}\n{\"at\":1}\n"] {
            let home = Home::new();
            std::fs::write(home.history(), history).unwrap();

            assert_eq!(told(&home), whole, "{history}");
            assert_eq!(home.flow.engine.overview().unwrap().growth, None, "{history}");
        }
    }

    /// A cache no listed app owns appears: it may be the unreadable app's.
    #[test]
    fn another_item_that_could_not_be_judged_silences_its_category() {
        let home = Home::with_an_unreadable_app();
        home.scanned();
        home.backdated(|_| {});
        home.add_large("home/Library/Caches/com.example.Editor/new.db");
        std::fs::create_dir(home.flow.path("home/Library/Caches/com.example.Broken")).unwrap();
        std::fs::write(home.flow.path("home/Library/Caches/com.example.Broken/a.db"), [1_u8; 64]).unwrap();

        let now = home.scanned();

        let compared = home.grew_by(0, &now);
        assert!(compared.categories.iter().all(|(id, _)| id.as_str() != "app-caches.library-caches"), "{compared:?}");
    }

    #[test]
    fn a_path_restored_since_then_is_not_said_to_grow() {
        let home = Home::new();
        home.add_large(&format!("{KEEP}/large.bin"));
        let media =
            |point: &ScanPoint| point.folders.iter().find(|folder| folder.name == "Media").unwrap().size.bytes.bytes();
        let then = home.scanned();
        home.backdated(|_| {});
        home.ignore_paths(&[]);

        let now = home.scanned();

        assert!(media(&now) >= media(&then) + LARGE as u64, "{} {}", media(&then), media(&now));
        assert_eq!(home.flow.engine.overview().unwrap().growth, None);
        let grew = home.grew_by(1, &now);
        assert!(grew.apps.is_empty() && grew.folders.is_empty() && grew.categories.is_empty(), "{grew:?}");
    }

    #[test]
    fn a_cancelled_scan_keeps_no_point() {
        let reader = Arc::new(Gated { open: AtomicBool::new(false), waiting: AtomicBool::new(false) });
        let home = kept(Arc::clone(&reader) as _);
        let events = home.engine.subscribe();

        home.engine.start_scan(fresher_engine::ScanMode::Auto).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while !reader.waiting.load(Ordering::Acquire) && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(reader.waiting.load(Ordering::Acquire), "the scan never reached the gated read");
        home.engine.cancel_scan().unwrap();
        reader.open.store(true, Ordering::Release);

        let mut seen = Vec::new();
        while let Ok(event) = events.recv_timeout(std::time::Duration::from_secs(30)) {
            let done = matches!(event, fresher_core::Event::ScanFinished { .. });
            seen.push(event);
            if done {
                break;
            }
        }
        assert_eq!(finished(&seen), ScanOutcome::Stopped);
        let points = barrier(&home);
        assert_eq!(points.count(), 1);
    }

    #[test]
    fn a_scan_of_a_narrower_root_keeps_no_point() {
        let home = kept(plain_reader());
        let narrower = SettingValue::Folders(vec![home.root.join("Projects")]);
        home.engine.update_setting(SettingUpdate { key: "core.scan.roots".into(), value: narrower }).unwrap();

        let events = scan(&home.engine);

        assert_eq!(finished(&events), ScanOutcome::Completed);
        let points = barrier(&home);
        assert_eq!(points.count(), 1);
    }

    /// Growth needs a folder known in full in both points, so access given later is no growth of a folder.
    #[test]
    fn a_folder_passed_over_for_access_is_missing_and_one_above_it_is_partial() {
        let documents = Capability::Folder(GuardedFolder::Documents);
        let home = kept_with(plain_reader(), |root| {
            FakeAccess::with(&[(Capability::AllFiles, Access::Denied), (documents, Access::NotAsked)])
                .home(root)
                .guard("Downloads", documents)
                .guard("Projects/app", documents)
        });
        for file in ["Projects/notes.bin", "Downloads/notes.bin"] {
            std::fs::write(home.root.join(file), vec![1_u8; 65_536]).unwrap();
        }
        // The fake access knows the guarded places of a root by its whole path.
        let root = SettingValue::Folders(vec![home.root.clone()]);
        home.engine.update_setting(SettingUpdate { key: "core.scan.roots".into(), value: root }).unwrap();

        assert_eq!(finished(&scan(&home.engine)), ScanOutcome::Partial);

        let points = read_until(&home, 1);
        let folder = |name: &str| points.points()[0].folders().iter().find(|folder| folder.name() == name);
        assert!(folder("Downloads").is_none());
        assert!(folder("Projects").is_some_and(|projects| projects.size().partial));
        assert!(folder("Library").is_some_and(|library| !library.size().partial));
    }

    #[test]
    fn an_ignored_category_is_in_no_entry_of_the_point() {
        let home = kept(plain_reader());
        home.engine.ignore(&IgnoreTarget::Category { category: "probe.found".into() }).unwrap();

        scan(&home.engine);

        let points = read_until(&home, 1);
        assert_eq!(points.count(), 1);
        let point = &points.points()[0];
        assert!(point.categories().iter().all(|category| category.id() != "probe.found"));
        assert!(point.categories().iter().all(|category| category.module() != "probe"));
        // The module was not ignored: it stays, with nothing of the ignored category in its total.
        let probe = point.modules().iter().find(|module| module.id() == "probe").unwrap();
        assert_eq!(probe.size().bytes.bytes(), 0);
        let full = home.engine.overview().unwrap();
        assert!(full.totals.iter().all(|total| total.category.as_str() != "probe.found"));
    }
}

mod positive {
    use fresher_core::growth::{GrownItem, GrownKind};
    use fresher_core::{PointOutcome, ScanOutcome};
    use fresher_store::StoredFolder;

    use super::points::{children, finished, kept, plain_reader, read_until, texts};
    use crate::app::scan;
    use crate::growth_home::{Home, LARGE};

    /// The apps and folders the overview says grew, by name.
    fn listed(largest: &[GrownItem]) -> Vec<(GrownKind, &str)> {
        let mut listed: Vec<_> = largest.iter().map(|item| (item.kind, item.name.as_str())).collect();
        listed.sort_by_key(|&(_, name)| name);
        listed
    }

    /// The files of the fixture are small: what each grew by is the new file and nothing else.
    #[test]
    fn a_folder_with_a_new_large_file_is_said_to_grow_since_the_earlier_scan() {
        let home = Home::new();
        home.scanned();
        let since = home.backdated(|_| {});
        for path in ["home/Recordings/new.bin", "home/Media/new.bin", "home/Library/Caches/com.example.Editor/new.db"] {
            home.add_large(path);
        }

        let now = home.scanned();

        let growth = home.flow.engine.overview().unwrap().growth.unwrap();
        assert_eq!(growth.since.secs(), since);
        assert_eq!((growth.more, growth.cleaned.bytes()), (0, 0));
        let expected = [(GrownKind::App, "Editor"), (GrownKind::Folder, "Media"), (GrownKind::Folder, "Recordings")];
        assert_eq!(listed(&growth.largest), expected);
        let categories: Vec<_> = growth.categories.iter().map(|category| category.category.as_str()).collect();
        assert_eq!(categories, ["app-caches.library-caches"]);
        let large = LARGE as u64;
        let sizes = growth.largest.iter().map(|item| item.by).chain(growth.categories.iter().map(|grown| grown.by));
        assert!(sizes.into_iter().all(|by| (large..large + 65_536).contains(&by.bytes())), "{growth:?}");
        // Nothing else grew, not by a byte.
        let grew = home.grew_by(1, &now);
        assert_eq!((grew.apps.len(), grew.folders.len(), grew.categories.len()), (1, 2, 1), "{grew:?}");
    }

    /// `com.example.Gone` is of no listed app, so each scan leaves it unjudged: the caches that are known still
    /// compare.
    #[test]
    fn an_app_that_cannot_be_read_does_not_silence_the_caches_of_the_others() {
        const CACHES: &str = "app-caches.library-caches";
        let home = Home::with_an_unreadable_app();
        let then = home.scanned();
        let caches = then.categories.iter().find(|category| category.id.as_str() == CACHES).unwrap();
        assert!(caches.without.is_some() && !caches.whole.partial, "{caches:?}");
        home.backdated(|_| {});
        home.add_large("home/Library/Caches/com.example.Editor/new.db");

        home.scanned();

        let growth = home.flow.engine.overview().unwrap().growth.unwrap();
        let grown: Vec<_> = growth.categories.iter().map(|grown| grown.category.as_str()).collect();
        assert_eq!(grown, [CACHES]);
        assert!((LARGE as u64..LARGE as u64 + 65_536).contains(&growth.categories[0].by.bytes()), "{growth:?}");
        assert!(!std::fs::read_to_string(home.history()).unwrap().contains("com.example.Gone"));
    }

    #[test]
    fn a_category_proven_empty_then_is_said_to_grow() {
        const GRADLE: &str = "dev-caches.gradle";
        let home = Home::new();
        let then = home.scanned();
        assert_eq!(then.outcome, PointOutcome::Completed);
        assert!(then.empty.iter().any(|empty| empty.id.as_str() == GRADLE), "{:?}", then.empty);
        home.backdated(|_| {});
        home.add_large("home/.gradle/caches/modules-2/files-2.1/x.jar");
        std::fs::write(
            home.flow.path("home/.gradle/caches/CACHEDIR.TAG"),
            "Signature: 8a477f597d28d172789f06886806bc55\n",
        )
        .unwrap();

        home.scanned();

        let growth = home.flow.engine.overview().unwrap().growth.unwrap();
        assert_eq!(growth.largest, []);
        let grown: Vec<_> = growth.categories.iter().map(|grown| grown.category.as_str()).collect();
        assert_eq!(grown, [GRADLE]);
        assert!(growth.categories[0].by.bytes() >= LARGE as u64, "{growth:?}");
    }

    /// A line of 0.4.0: no macOS version, no empty category, no whole, no data folders, no trace of what was ignored.
    #[test]
    fn a_point_of_the_older_form_serves_folders() {
        let home = Home::new();
        home.scanned();
        home.backdated(|point| {
            point["app"] = "0.4.0".into();
            let fields = point.as_object_mut().unwrap();
            fields.remove("macos");
            fields.remove("empty");
            for (list, newer) in [
                ("categories", ["whole", "without"].as_slice()),
                ("apps", ["data", "without", "names"].as_slice()),
                ("folders", ["without"].as_slice()),
            ] {
                for entry in point[list].as_array_mut().unwrap() {
                    entry.as_object_mut().unwrap().retain(|field, _| !newer.contains(&field.as_str()));
                }
            }
        });
        for path in ["home/Recordings/new.bin", "home/Media/new.bin", "home/Library/Caches/com.example.Editor/new.db"] {
            home.add_large(path);
        }

        home.scanned();

        // `Media` holds what is ignored: the older point cannot say whether it was ignored then.
        let growth = home.flow.engine.overview().unwrap().growth.unwrap();
        assert_eq!(listed(&growth.largest), [(GrownKind::Folder, "Recordings")]);
        assert_eq!(growth.categories, []);
    }

    #[test]
    fn a_scan_keeps_one_point_with_the_categories_and_the_top_level_folders_only() {
        let home = kept(plain_reader());

        let events = scan(&home.engine);

        assert_eq!(finished(&events), ScanOutcome::Completed);
        let points = read_until(&home, 1);
        assert_eq!((points.count(), points.skipped()), (1, 0));
        let point = &points.points()[0];
        assert_eq!(point.outcome(), PointOutcome::Completed);
        let probe = point.categories().iter().find(|category| category.id() == "probe.found").unwrap();
        assert_eq!(probe.module(), "probe");
        assert!(probe.size().bytes.bytes() > 0);
        let names: Vec<&str> = point.folders().iter().map(StoredFolder::name).collect();
        let own = children(&home);
        assert!(names.iter().all(|name| own.contains(*name)), "{names:?} against {own:?}");
        assert!(names.contains(&"Library") && names.contains(&"Projects"), "{names:?}");
        let every_text = texts(point);
        assert!(every_text.iter().all(|text| !text.contains('/')), "{every_text:?}");
        let file = std::fs::read_to_string(home.data.path().join("points.jsonl")).unwrap();
        let root = home.root.display().to_string();
        assert!(!file.contains(&root), "the file holds the home's path");
    }

    #[test]
    fn a_second_scan_appends_a_second_point() {
        let home = kept(plain_reader());

        scan(&home.engine);
        scan(&home.engine);

        let points = read_until(&home, 2);
        assert_eq!(points.count(), 2);
    }
}
