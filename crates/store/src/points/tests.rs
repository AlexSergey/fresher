//! The points file through its port, on temporary data folders.

use std::fs;
use std::path::PathBuf;

use fresher_core::{
    BundleId, ByteSize, CategoryIcon, CategoryId, ModuleGroup, ModuleId, PointApp, PointCategory, PointEmpty,
    PointFolder, PointModule, PointOutcome, PointRest, PointSize, PointVolume, ScanPoint, Timestamp,
};
use tempfile::TempDir;

use super::FileScanPoints;
use super::lines::{StoredPoint, to_line};
use crate::DataFolder;

const HEADER: &[u8] = b"{\"format\":\"scan-points\",\"version\":1}\n";

struct Folder {
    root: TempDir,
}

impl Folder {
    fn new() -> Self {
        Self { root: TempDir::new().unwrap() }
    }

    fn data(&self) -> DataFolder {
        DataFolder::open(self.root.path()).unwrap()
    }

    fn points(&self) -> FileScanPoints {
        FileScanPoints::new(&self.data())
    }

    fn points_with_limit(&self, limit: u64) -> FileScanPoints {
        FileScanPoints::with_limit(&self.data(), limit)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    fn file(&self) -> Vec<u8> {
        fs::read(self.path("points.jsonl")).unwrap()
    }

    fn write(&self, bytes: &[u8]) {
        fs::write(self.path("points.jsonl"), bytes).unwrap();
    }

    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.root.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    /// Fills the file with points of `at` from 1 until one more of `padding` would pass `limit`; their count.
    fn fill(&self, limit: u64, padding: usize) -> u64 {
        let mut bytes = HEADER.to_vec();
        let mut at = 0;
        loop {
            let line = line(&point(at + 1, padding));
            if (bytes.len() + line.len()) as u64 > limit {
                break;
            }
            bytes.extend_from_slice(&line);
            at += 1;
        }
        self.write(&bytes);
        at
    }
}

/// A point at `at` with one folder whose name is `padding` letters long: its line grows with `padding`.
fn point(at: u64, padding: usize) -> ScanPoint {
    ScanPoint {
        at: Timestamp::from_secs(at),
        app_version: "0.3.0".into(),
        macos: None,
        outcome: PointOutcome::Completed,
        volume: None,
        categories: Vec::new(),
        empty: Vec::new(),
        modules: Vec::new(),
        apps: Vec::new(),
        folders: vec![PointFolder { name: "f".repeat(padding.max(1)), size: size(at), without: None }],
        rest: PointRest::default(),
    }
}

/// A point with every part filled.
fn full_point() -> ScanPoint {
    let module = ModuleId::new("demo").unwrap();
    ScanPoint {
        at: Timestamp::from_secs(1_700_000_000),
        app_version: "0.3.0".into(),
        macos: None,
        outcome: PointOutcome::Partial,
        volume: Some(PointVolume {
            used: ByteSize::new(300),
            free: ByteSize::new(700),
            capacity: ByteSize::new(1_000),
        }),
        categories: vec![PointCategory {
            id: CategoryId::new(module, "demo.caches").unwrap(),
            revision: 2,
            name: "Demo caches".into(),
            kind: CategoryIcon::Cache,
            module,
            size: PointSize { bytes: ByteSize::new(40), partial: true },
            whole: PointSize { bytes: ByteSize::new(70), partial: true },
            without: Some(u32::MAX),
        }],
        empty: vec![PointEmpty { id: CategoryId::new(module, "demo.logs").unwrap(), revision: 3 }],
        modules: vec![PointModule {
            id: module,
            name: "Demo".into(),
            group: ModuleGroup::Debug,
            size: PointSize { bytes: ByteSize::new(40), partial: true },
        }],
        apps: vec![PointApp {
            id: BundleId::new("com.example.Editor").unwrap(),
            name: "Editor \"Pro\"\nTwo".into(),
            installed: false,
            size: size(25),
            data: PointSize { bytes: ByteSize::new(20), partial: true },
            without: Some(7),
            names: Some(9),
        }],
        folders: vec![PointFolder { name: "Library".into(), size: size(90), without: Some(8) }],
        rest: PointRest { apps: ByteSize::new(5), folders: ByteSize::new(6) },
    }
}

fn size(bytes: u64) -> PointSize {
    PointSize { bytes: ByteSize::new(bytes), partial: false }
}

fn line(point: &ScanPoint) -> Vec<u8> {
    to_line(&StoredPoint::new(point)).unwrap()
}

fn times(points: &FileScanPoints) -> Vec<u64> {
    points.read().unwrap().points().iter().map(|point| point.at().secs()).collect()
}

mod negative {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use fresher_core::{PointsError, ScanPoints};
    use proptest::prelude::*;

    use super::{Folder, HEADER, full_point, line, point, size, times};
    use crate::points::lines::{StoredPoint, to_line};
    use crate::points::{LIMIT, POINT_LIMIT};

    #[test]
    fn a_newer_file_is_never_written_or_renamed() {
        let folder = Folder::new();
        let newer = b"{\"format\":\"scan-points\",\"version\":2}\n{\"at\":1,\"more\":true}\n";
        folder.write(newer);

        assert_eq!(folder.points().append(&point(2, 10)), Err(PointsError::NewerVersion));
        assert_eq!(folder.file(), newer);
        assert_eq!(folder.names(), ["points.jsonl"]);
    }

    #[test]
    fn the_past_of_a_newer_file_is_an_error_and_the_file_is_untouched() {
        let folder = Folder::new();
        let newer = b"{\"format\":\"scan-points\",\"version\":2}\n{\"at\":1,\"more\":true}\n";
        folder.write(newer);

        assert_eq!(folder.points().past(), Err(PointsError::NewerVersion));
        assert_eq!(folder.file(), newer);
        assert_eq!(folder.names(), ["points.jsonl"]);
    }

    #[test]
    fn no_file_has_no_past() {
        let folder = Folder::new();

        assert_eq!(folder.points().past(), Ok(Vec::new()));
        assert_eq!(folder.names(), [] as [&str; 0]);
    }

    #[test]
    fn a_line_without_a_volume_is_a_past_point_without_one() {
        let folder = Folder::new();
        folder.write(&[HEADER, &line(&point(1, 5))].concat());

        let past = folder.points().past().unwrap();

        assert_eq!(past[0].volume, None);
    }

    #[test]
    fn a_broken_line_is_in_no_past() {
        let folder = Folder::new();
        folder.write(&[HEADER, &line(&point(1, 5)), b"{\"at\":2,\n", &line(&point(3, 5))].concat());

        let past = folder.points().past().unwrap();

        assert_eq!(past.iter().map(|point| point.at.secs()).collect::<Vec<_>>(), [1, 3]);
    }

    #[test]
    fn a_broken_header_is_renamed_never_deleted() {
        let folder = Folder::new();
        fs::write(folder.path("points.broken.jsonl"), b"an older broken file").unwrap();
        for broken in [
            &b"not json\n{\"at\":1}\n"[..],
            b"{\"format\":\"settings\",\"version\":1}\n",
            b"{\"format\":\"scan-points\",\"version\":0}\n",
            b"{\"format\":\"scan-points\"}\n",
        ] {
            folder.write(broken);

            folder.points().append(&point(7, 10)).unwrap();

            assert_eq!(fs::read(folder.path("points.broken.jsonl")).unwrap(), broken);
            assert_eq!(folder.file(), [HEADER, &line(&point(7, 10))].concat());
        }
        assert_eq!(folder.names(), ["points.broken.jsonl", "points.jsonl"]);
    }

    #[test]
    fn an_unreadable_file_writes_nothing() {
        let folder = Folder::new();
        let before = [HEADER, &line(&point(1, 10))].concat();
        folder.write(&before);
        fs::set_permissions(folder.path("points.jsonl"), fs::Permissions::from_mode(0o000)).unwrap();

        let result = folder.points().append(&point(2, 10));

        fs::set_permissions(folder.path("points.jsonl"), fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(result, Err(PointsError::Unreadable));
        assert_eq!(folder.file(), before);
        assert_eq!(folder.names(), ["points.jsonl"]);
    }

    #[test]
    fn a_point_over_the_point_limit_is_refused_and_the_file_is_kept() {
        let folder = Folder::new();
        let before = [HEADER, &line(&point(1, 10))].concat();
        folder.write(&before);
        let large = point(2, POINT_LIMIT);

        assert_eq!(folder.points().append(&large), Err(PointsError::TooLarge));
        assert_eq!(folder.file(), before);
    }

    #[test]
    fn a_point_over_the_point_limit_creates_no_file() {
        let folder = Folder::new();

        assert_eq!(folder.points().append(&point(1, POINT_LIMIT)), Err(PointsError::TooLarge));
        assert_eq!(folder.names(), Vec::<String>::new());
    }

    #[test]
    fn a_read_only_folder_fails_with_no_path_and_leaves_the_file() {
        let folder = Folder::new();
        folder.fill(LIMIT, 4_000);
        let before = folder.file();
        fs::set_permissions(folder.root.path(), fs::Permissions::from_mode(0o500)).unwrap();

        let trimmed = folder.points().append(&point(1_000, 4_000));
        fs::set_permissions(folder.root.path(), fs::Permissions::from_mode(0o700)).unwrap();

        let error = trimmed.unwrap_err();
        assert!(matches!(error, PointsError::Failed { .. }), "{error:?}");
        assert!(!error.to_string().contains('/'), "{error}");
        assert_eq!(folder.file(), before);
        assert_eq!(folder.names(), ["points.jsonl"]);
    }

    #[test]
    fn a_read_only_folder_creates_no_file() {
        let folder = Folder::new();
        fs::set_permissions(folder.root.path(), fs::Permissions::from_mode(0o500)).unwrap();

        let result = folder.points().append(&point(1, 10));

        fs::set_permissions(folder.root.path(), fs::Permissions::from_mode(0o700)).unwrap();
        let error = result.unwrap_err();
        assert!(!error.to_string().contains('/'), "{error}");
        assert_eq!(folder.names(), Vec::<String>::new());
    }

    #[test]
    fn a_line_without_macos_reads_as_none() {
        let folder = Folder::new();
        let old = b"{\"at\":7,\"app\":\"0.4.0\",\"outcome\":\"completed\",\"volume\":null,\"categories\":[],\"modules\":[],\"apps\":[],\"folders\":[],\"rest\":{\"apps\":0,\"folders\":0}}\n";
        folder.write(&[HEADER, old.as_slice()].concat());

        let read = folder.points().read().unwrap();

        assert_eq!((read.points().len(), read.skipped()), (1, 0));
        assert_eq!(read.points()[0].macos(), None);
    }

    #[test]
    fn an_old_category_line_reads_without_a_whole() {
        let folder = Folder::new();
        let old = b"{\"at\":7,\"app\":\"0.4.0\",\"outcome\":\"completed\",\"volume\":null,\"categories\":[{\"id\":\"demo.caches\",\"revision\":1,\"name\":\"Demo caches\",\"kind\":\"cache\",\"module\":\"demo\",\"size\":{\"bytes\":40,\"partial\":false}}],\"modules\":[],\"apps\":[],\"folders\":[],\"rest\":{\"apps\":0,\"folders\":0}}\n";
        folder.write(&[HEADER, old.as_slice()].concat());

        let read = folder.points().read().unwrap();

        assert_eq!((read.points().len(), read.skipped()), (1, 0));
        let category = &read.points()[0].categories()[0];
        assert_eq!(category.size(), size(40));
        assert_eq!((category.whole(), category.without()), (None, None));
        assert_eq!(read.points()[0].empty(), []);
    }

    #[test]
    fn an_old_app_line_reads_without_data() {
        let folder = Folder::new();
        let old = b"{\"at\":7,\"app\":\"0.4.0\",\"outcome\":\"completed\",\"volume\":null,\"categories\":[],\"modules\":[],\"apps\":[{\"id\":\"com.example.Editor\",\"name\":\"Editor\",\"installed\":true,\"size\":{\"bytes\":25,\"partial\":false}}],\"folders\":[{\"name\":\"Library\",\"size\":{\"bytes\":90,\"partial\":false}}],\"rest\":{\"apps\":0,\"folders\":0}}\n";
        folder.write(&[HEADER, old.as_slice()].concat());

        let read = folder.points().read().unwrap();

        assert_eq!((read.points().len(), read.skipped()), (1, 0));
        let (app, top) = (&read.points()[0].apps()[0], &read.points()[0].folders()[0]);
        assert_eq!((app.size(), app.data(), app.without(), app.names()), (size(25), None, None, None));
        assert_eq!((top.size(), top.without()), (size(90), None));
    }

    #[test]
    fn a_point_with_nothing_ignored_and_no_empty_category_writes_no_such_field() {
        let folder = Folder::new();
        let mut plain = full_point();
        plain.categories[0].without = None;
        plain.apps[0].without = None;
        plain.folders[0].without = None;
        plain.empty.clear();

        folder.points().append(&plain).unwrap();

        let text = String::from_utf8(folder.file()).unwrap();
        assert!(!text.contains("\"without\"") && !text.contains("\"empty\""), "{text}");
    }

    #[test]
    fn a_macos_text_that_is_no_version_reads_as_none_and_keeps_the_point() {
        let folder = Folder::new();
        let mut stored = StoredPoint::new(&point(7, 10));
        stored.macos = Some("sonoma".into());
        folder.write(&[HEADER, &to_line(&stored).unwrap()].concat());

        let read = folder.points().read().unwrap();

        assert_eq!((read.points().len(), read.skipped()), (1, 0));
        assert_eq!(read.points()[0].macos(), None);
        assert_eq!(read.points()[0].at().secs(), 7);
    }

    #[test]
    fn a_point_without_macos_writes_no_such_field() {
        let folder = Folder::new();

        folder.points().append(&point(1, 10)).unwrap();

        assert!(!String::from_utf8(folder.file()).unwrap().contains("macos"));
    }

    #[test]
    fn a_broken_line_is_skipped_on_read_and_gone_after_the_next_trim() {
        let folder = Folder::new();
        let limit = 2_000;
        let mut bytes = [HEADER, b"{\"at\":\n", &line(&point(1, 100))].concat();
        bytes.extend_from_slice(&line(&point(2, 100)));
        folder.write(&bytes);
        let points = folder.points_with_limit(limit);

        let read = points.read().unwrap();
        assert_eq!((read.points.len(), read.skipped), (2, 1));

        points.append(&point(3, 1_700)).unwrap();

        let read = points.read().unwrap();
        assert_eq!(read.skipped, 0);
        assert!(!folder.file().windows(7).any(|window| window == b"{\"at\":\n"));
        assert_eq!(times(&points), [3]);
    }

    #[test]
    fn a_file_found_over_the_limit_is_trimmed_to_the_limit_and_ends_with_the_new_point() {
        let folder = Folder::new();
        let mut bytes = HEADER.to_vec();
        for at in 1..=50 {
            bytes.extend_from_slice(&line(&point(at, 60_000)));
        }
        bytes.extend_from_slice(b"{\"at\":");
        bytes.extend_from_slice(&vec![b'x'; 2 * 1_048_576]);
        assert!(bytes.len() as u64 > 5 * 1_048_576 / 2);
        folder.write(&bytes);
        let points = folder.points();

        points.append(&point(99, 10)).unwrap();

        assert!(fs::metadata(folder.path("points.jsonl")).unwrap().len() <= LIMIT);
        assert_eq!(times(&points).last(), Some(&99));
    }

    #[test]
    fn a_torn_last_line_is_closed() {
        let folder = Folder::new();
        folder.write(&[HEADER, &line(&point(1, 10)), b"{\"at\":2,\"ap"].concat());
        let points = folder.points();

        points.append(&point(3, 10)).unwrap();

        assert_eq!(folder.file(), [HEADER, &line(&point(1, 10)), b"{\"at\":2,\"ap\n", &line(&point(3, 10))].concat());
        let read = points.read().unwrap();
        assert_eq!((read.points.len(), read.skipped), (2, 1));
    }

    #[test]
    fn one_point_nearly_the_limit_replaces_the_whole_history() {
        let folder = Folder::new();
        let limit = 64_000;
        let kept = folder.fill(limit, 50);
        assert!(kept > 100, "{kept}");
        // Ten bytes short of the limit: less room than any other point needs.
        let overhead = line(&point(10_000, 1)).len() - 1;
        let large = point(10_000, usize::try_from(limit).unwrap() - HEADER.len() - overhead - 10);
        let points = folder.points_with_limit(limit);

        points.append(&large).unwrap();

        assert_eq!(folder.file(), [HEADER, &line(&large)].concat());
        assert_eq!(times(&points), [10_000]);
    }

    #[test]
    fn a_trim_keeps_the_file_private_and_leaves_no_temporary_file() {
        let folder = Folder::new();
        let limit = 10_000;
        folder.fill(limit, 500);
        fs::set_permissions(folder.path("points.jsonl"), fs::Permissions::from_mode(0o600)).unwrap();
        let points = folder.points_with_limit(limit);

        points.append(&point(500, 500)).unwrap();

        let mode = fs::metadata(folder.path("points.jsonl")).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        assert_eq!(folder.names(), ["points.jsonl"]);
        assert_eq!(times(&points).last(), Some(&500));
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 2, ..ProptestConfig::default() })]

        #[test]
        fn the_file_never_passes_the_limit_and_holds_the_newest_points_in_order(
            paddings in prop::collection::vec(1_usize..30_000, 200..=220),
        ) {
            let folder = Folder::new();
            let points = folder.points();
            let lines: Vec<usize> =
                paddings.iter().enumerate().map(|(at, padding)| line(&point(at as u64, *padding)).len()).collect();

            for (at, padding) in paddings.iter().enumerate() {
                points.append(&point(at as u64, *padding)).unwrap();
                prop_assert!(fs::metadata(folder.path("points.jsonl")).unwrap().len() <= LIMIT);
            }

            let kept = times(&points);
            let first = paddings.len() - kept.len();
            prop_assert_eq!(kept, (first as u64..paddings.len() as u64).collect::<Vec<_>>());
            let total = HEADER.len() + lines[first..].iter().sum::<usize>();
            prop_assert_eq!(folder.file().len(), total);
            // Only the oldest points needed were dropped: one more would not fit.
            if first > 0 {
                prop_assert!((total + lines[first - 1]) as u64 > LIMIT);
            }
        }
    }
}

mod positive {
    use fresher_core::{
        BundleId, ByteSize, CategoryId, ModuleId, PastApp, PastCategory, PastEmpty, PastFolder, PastPoint, PointFolder,
        PointOutcome, PointSize, PointVolume, ScanPoint, ScanPoints, SystemVersion, TOP_APPS, TOP_FOLDERS, Timestamp,
    };

    use super::{Folder, HEADER, full_point, line, point, size, times};
    use crate::StoredPoint;
    use crate::points::POINT_LIMIT;
    use crate::{CachePolicy, atomically_written_files};

    #[test]
    fn a_new_file_starts_with_its_header() {
        let folder = Folder::new();

        folder.points().append(&point(1, 10)).unwrap();

        assert_eq!(folder.file(), [HEADER, &line(&point(1, 10))].concat());
    }

    #[test]
    fn new_touches_no_file() {
        let folder = Folder::new();

        let _points = folder.points();

        assert_eq!(folder.names(), Vec::<String>::new());
    }

    #[test]
    fn a_full_point_reads_back_as_written() {
        let folder = Folder::new();
        let points = folder.points();
        let written = full_point();

        points.append(&written).unwrap();

        let read = points.read().unwrap();
        assert_eq!(read.skipped(), 0);
        assert_eq!(read.count(), 1);
        let stored = &read.points()[0];
        assert_eq!(stored, &StoredPoint::new(&written));
        assert_eq!(stored.at(), written.at);
        assert_eq!(stored.app_version(), written.app_version);
        assert_eq!(stored.outcome(), written.outcome);
        assert_eq!(stored.volume(), written.volume);
        assert_eq!(stored.rest(), written.rest);
        let (stored_category, category) = (&stored.categories()[0], &written.categories[0]);
        assert_eq!(stored.categories().len(), 1);
        assert_eq!(stored_category.id(), category.id.as_str());
        assert_eq!(stored_category.revision(), category.revision);
        assert_eq!(stored_category.name(), category.name);
        assert_eq!(stored_category.kind(), category.kind);
        assert_eq!(stored_category.module(), category.module.as_str());
        assert_eq!(stored_category.size(), category.size);
        let (stored_module, module) = (&stored.modules()[0], &written.modules[0]);
        assert_eq!(stored.modules().len(), 1);
        assert_eq!(stored_module.id(), module.id.as_str());
        assert_eq!(stored_module.name(), module.name);
        assert_eq!(stored_module.group(), module.group);
        assert_eq!(stored_module.size(), module.size);
        let (stored_app, app) = (&stored.apps()[0], &written.apps[0]);
        assert_eq!(stored.apps().len(), 1);
        assert_eq!(stored_app.id(), app.id.as_str());
        assert_eq!(stored_app.name(), app.name);
        assert_eq!(stored_app.installed(), app.installed);
        assert_eq!(stored_app.size(), app.size);
        let (stored_folder, written_folder) = (&stored.folders()[0], &written.folders[0]);
        assert_eq!(stored.folders().len(), 1);
        assert_eq!(stored_folder.name(), written_folder.name);
        assert_eq!(stored_folder.size(), written_folder.size);
        let text = String::from_utf8(folder.file()).unwrap();
        assert!(text.contains("\"outcome\":\"partial\""), "{text}");
        assert!(text.contains("\"kind\":\"cache\""), "{text}");
        assert!(text.contains("\"group\":\"debug\""), "{text}");
        assert_eq!(text.lines().count(), 2);
    }

    #[test]
    fn the_whole_the_number_and_the_empty_categories_round_trip() {
        let folder = Folder::new();
        let points = folder.points();
        let written = full_point();

        points.append(&written).unwrap();

        let read = points.read().unwrap();
        let stored = &read.points()[0];
        let (stored_category, category) = (&stored.categories()[0], &written.categories[0]);
        assert_eq!(stored_category.whole(), Some(category.whole));
        assert_eq!(stored_category.without(), category.without);
        assert_eq!(stored.empty().len(), 1);
        assert_eq!(stored.empty()[0].id(), written.empty[0].id.as_str());
        assert_eq!(stored.empty()[0].revision(), written.empty[0].revision);
    }

    #[test]
    fn the_data_and_the_numbers_round_trip() {
        let folder = Folder::new();
        let points = folder.points();
        let written = full_point();

        points.append(&written).unwrap();

        let read = points.read().unwrap();
        let stored = &read.points()[0];
        assert_eq!(stored.apps()[0].data(), Some(written.apps[0].data));
        assert_eq!(stored.apps()[0].without(), Some(7));
        assert_eq!(stored.apps()[0].names(), Some(9));
        assert_eq!(stored.folders()[0].without(), Some(8));
    }

    #[test]
    fn past_gives_every_field_of_a_point_oldest_first() {
        let folder = Folder::new();
        let points = folder.points();
        let version = SystemVersion { major: 27, minor: 2 };
        points.append(&point(1, 1)).unwrap();
        points.append(&ScanPoint { macos: Some(version), ..full_point() }).unwrap();

        let past = points.past().unwrap();

        let size = |bytes, partial| PointSize { bytes: ByteSize::new(bytes), partial };
        let (caches, logs) = ("demo.caches".to_owned(), "demo.logs".to_owned());
        assert_eq!(past.len(), 2);
        assert_eq!(past[0].at, Timestamp::from_secs(1));
        assert_eq!(
            past[1],
            PastPoint {
                at: Timestamp::from_secs(1_700_000_000),
                macos: Some(version),
                outcome: PointOutcome::Partial,
                volume: Some(PointVolume {
                    used: ByteSize::new(300),
                    free: ByteSize::new(700),
                    capacity: ByteSize::new(1_000),
                }),
                categories: vec![PastCategory {
                    id: caches,
                    revision: 2,
                    size: size(40, true),
                    whole: Some(size(70, true)),
                    without: Some(u32::MAX),
                }],
                empty: vec![PastEmpty { id: logs, revision: 3 }],
                apps: vec![PastApp {
                    id: "com.example.Editor".into(),
                    name: "Editor \"Pro\"\nTwo".into(),
                    installed: false,
                    size: size(25, false),
                    data: Some(size(20, true)),
                    without: Some(7),
                    names: Some(9),
                }],
                folders: vec![PastFolder { name: "Library".into(), size: size(90, false), without: Some(8) }],
            }
        );
    }

    #[test]
    fn past_gives_the_volume_the_outcome_and_the_apps_names() {
        let folder = Folder::new();
        folder.points().append(&full_point()).unwrap();

        let past = folder.points().past().unwrap();

        let volume = PointVolume { used: ByteSize::new(300), free: ByteSize::new(700), capacity: ByteSize::new(1_000) };
        assert_eq!((past[0].outcome, past[0].volume), (PointOutcome::Partial, Some(volume)));
        assert_eq!(past[0].apps[0].name, "Editor \"Pro\"\nTwo");
    }

    #[test]
    fn a_line_of_the_older_form_is_of_the_older_form_once_read() {
        let folder = Folder::new();
        let old = b"{\"at\":7,\"app\":\"0.4.0\",\"outcome\":\"completed\",\"volume\":null,\"categories\":[{\"id\":\"demo.caches\",\"revision\":1,\"name\":\"Caches\",\"kind\":\"cache\",\"module\":\"demo\",\"size\":{\"bytes\":40,\"partial\":false}}],\"modules\":[],\"apps\":[],\"folders\":[],\"rest\":{\"apps\":0,\"folders\":0}}\n";
        folder.write(&[HEADER, old.as_slice()].concat());

        let past = folder.points().past().unwrap();

        assert!(past[0].is_older_form());
    }

    #[test]
    fn a_line_of_the_older_form_is_a_past_point_without_the_new_fields() {
        let folder = Folder::new();
        let old = b"{\"at\":7,\"app\":\"0.4.0\",\"outcome\":\"completed\",\"volume\":null,\"categories\":[{\"id\":\"demo.caches\",\"revision\":1,\"name\":\"Caches\",\"kind\":\"cache\",\"module\":\"demo\",\"size\":{\"bytes\":40,\"partial\":false}}],\"modules\":[],\"apps\":[{\"id\":\"com.example.Editor\",\"name\":\"Editor\",\"installed\":true,\"size\":{\"bytes\":25,\"partial\":false}}],\"folders\":[{\"name\":\"Movies\",\"size\":{\"bytes\":90,\"partial\":false}}],\"rest\":{\"apps\":0,\"folders\":0}}\n";
        folder.write(&[HEADER, old.as_slice()].concat());

        let past = folder.points().past().unwrap();

        assert_eq!(past.len(), 1);
        let point = &past[0];
        assert_eq!((point.macos, point.empty.len()), (None, 0));
        let (category, app, top) = (&point.categories[0], &point.apps[0], &point.folders[0]);
        assert_eq!((category.size, category.whole, category.without), (size(40), None, None));
        assert_eq!((app.installed, app.size, app.data, app.without, app.names), (true, size(25), None, None, None));
        assert_eq!((top.name.as_str(), top.size, top.without), ("Movies", size(90), None));
    }

    #[test]
    fn points_of_the_top_counts_stay_under_the_line_limit() {
        let mut large = full_point();
        let most = PointSize { bytes: ByteSize::new(u64::MAX), partial: false };
        let module = ModuleId::new("local-ai-models").unwrap();
        // The longest id of the catalogue.
        let id = CategoryId::new(module, "local-ai-models.hugging-face-datasets").unwrap();
        let name = "n".repeat(60);
        let category = &mut large.categories[0];
        (category.id, category.module, category.name) = (id, module, name.clone());
        (category.size, category.whole) = (most, most);
        large.empty[0].id = id;
        let app = &mut large.apps[0];
        (app.id, app.name) = (BundleId::new("a".repeat(80)).unwrap(), name.clone());
        (app.size, app.data) = (most, most);
        (app.without, app.names) = (Some(u32::MAX), Some(u32::MAX));
        large.folders[0] = PointFolder { name, size: most, without: Some(u32::MAX) };
        large.categories = vec![large.categories[0].clone(); 60];
        large.empty = vec![large.empty[0]; 60];
        large.apps = vec![large.apps[0].clone(); TOP_APPS];
        large.folders = vec![large.folders[0].clone(); TOP_FOLDERS];

        let length = line(&large).len();

        assert!(length < POINT_LIMIT, "{length} bytes");
        Folder::new().points().append(&large).unwrap();
    }

    #[test]
    fn the_macos_version_round_trips() {
        let folder = Folder::new();
        let points = folder.points();
        let mut written = point(1, 10);
        written.macos = Some(SystemVersion { major: 27, minor: 2 });

        points.append(&written).unwrap();

        assert!(String::from_utf8(folder.file()).unwrap().contains("\"macos\":\"27.2\""));
        assert_eq!(points.read().unwrap().points()[0].macos(), written.macos);
    }

    #[test]
    fn a_trim_keeps_the_macos_version_of_the_points_it_keeps() {
        let folder = Folder::new();
        let limit = 2_000;
        let mut bytes = HEADER.to_vec();
        for minor in 1..=3_u16 {
            let mut old = point(u64::from(minor), 100);
            old.macos = Some(SystemVersion { major: 26, minor });
            bytes.extend_from_slice(&line(&old));
        }
        folder.write(&bytes);
        let points = folder.points_with_limit(limit);

        points.append(&point(4, 1_000)).unwrap();

        let read = points.read().unwrap();
        let kept = read.points();
        assert!(kept.len() >= 2 && kept.len() < 4, "{}", kept.len());
        for stored in &kept[..kept.len() - 1] {
            assert_eq!(
                stored.macos(),
                Some(SystemVersion { major: 26, minor: u16::try_from(stored.at().secs()).unwrap() })
            );
        }
        assert_eq!(kept.last().unwrap().macos(), None);
    }

    #[test]
    fn points_are_appended_in_order() {
        let folder = Folder::new();
        let points = folder.points();

        for at in [3, 1, 2] {
            points.append(&point(at, 10)).unwrap();
        }

        assert_eq!(times(&points), [3, 1, 2]);
        assert_eq!(points.read().unwrap().count(), 3);
    }

    #[test]
    fn a_missing_file_reads_as_no_points() {
        let folder = Folder::new();

        let read = folder.points().read().unwrap();

        assert_eq!((read.count(), read.skipped()), (0, 0));
    }

    #[test]
    fn the_footprint_counts_the_file() {
        let folder = Folder::new();
        folder.points().append(&point(1, 10_000)).unwrap();

        let footprint = folder.data().footprint().unwrap();

        assert_eq!(footprint.files, 1);
        assert!(footprint.total.bytes() >= 10_000, "{footprint:?}");
    }

    #[test]
    fn the_file_is_written_atomically_when_trimmed() {
        assert!(atomically_written_files(CachePolicy::DEFAULT).contains(&"points.jsonl".to_owned()));
    }
}
