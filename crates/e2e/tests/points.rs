//! The scan points end to end: the engine with the real scanner on a fixture home and the real `points.jsonl` in a
//! temporary data folder. A scan over the whole scope keeps one point, with the categories and the home's top-level
//! folders and nothing below them; a cancelled scan, a scan of a narrower root and what is ignored keep nothing.

#[cfg(test)]
#[expect(dead_code, reason = "the points flows write no golden file")]
mod support;

#[cfg(test)]
#[path = "app/mod.rs"]
#[expect(dead_code, reason = "the fixture home is shared; the points flows use its engine and scan only")]
mod app;

#[cfg(test)]
mod points {
    use std::collections::BTreeSet;
    use std::path::Path;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    use fresher_core::{
        Access, Capability, ChangeJournal, Event, FolderIdentity, FolderListing, FolderReader, ReadError, ScanOutcome,
        SettingUpdate, SettingValue,
    };
    use fresher_engine::Engine;
    use fresher_scanner::StdReader;
    use fresher_store::{DataFolder, FileScanPoints, PointsRead, StoredPoint};
    use fresher_testing::{FakeAccess, FakeChangeJournal};

    use crate::app::{Home, engine_with_points, home};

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
        let journal: Arc<dyn ChangeJournal> = Arc::new(FakeChangeJournal::default());
        let home = home("scan-basic.toml", Arc::clone(&journal));
        fill(&home);
        let points = Arc::new(FileScanPoints::new(&DataFolder::open(home.data.path()).unwrap()));
        let access = FakeAccess::with(&[(Capability::AllFiles, Access::Unknown)]);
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

    pub(super) fn plain_reader() -> Arc<dyn FolderReader> {
        Arc::new(StdReader::new())
    }
}

mod negative {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use fresher_core::{IgnoreTarget, ScanOutcome, SettingUpdate, SettingValue};

    use super::points::{Gated, barrier, finished, kept, plain_reader, read_until};
    use crate::app::scan;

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
    use fresher_core::{PointOutcome, ScanOutcome};
    use fresher_store::StoredFolder;

    use super::points::{children, finished, kept, plain_reader, read_until, texts};
    use crate::app::scan;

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
