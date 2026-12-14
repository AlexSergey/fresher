//! The storage map's shares within their budget (plan 012, design section 7: 50 ms and 5 MB) over a state the real
//! scanner committed on the generated `LARGE` tree, with the claims of a real scan's shape: every dependency tree and
//! every cache folder. Run by hand, in release:
//! `cargo nextest run -p fresher-e2e --release --run-ignored only --no-capture shares_of_the_large_tree`.

#[cfg(test)]
mod positive {
    use std::collections::BTreeMap;
    use std::num::NonZeroUsize;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::time::Instant;

    use fresher_core::{
        ActionKind, BeginRecord, BundleId, ByteSize, CancelToken, CategoryIcon, CategoryId, ChildOrder, Claim,
        ClaimedPath, CleanupJournal, DangerLevel, DiskState, DiskWalk, EndRecord, Ended, Interest, InterestSet,
        ItemRecord, ItemRule, JournalItem, KnownFolder, LeftAlone, Method, ModuleId, NodeId, NodeInfo, NodePage,
        Pattern, PointApp, PointCategory, PointFolder, PointOutcome, PointRest, PointSize, RecordedOutcome, ScanPoint,
        ScanPoints, Sizes, StateId, SystemPorts, SystemVersion, Text, TextKey, Timestamp, UnreadablePlace, VolumeFacts,
        VolumeId, WalkMode, WalkRequest,
    };
    use fresher_engine::bench::{PointBench, SharesBench};
    use fresher_scanner::{Scanner, ScannerOptions, StdReader, home_anchor};
    use fresher_store::{DataFolder, FileCleanupJournal, FileScanPoints};
    use fresher_testing::{
        FakeChangeJournal, FakeInstalledApps, FakeVolumes, LargeTree, MemoryScanCache, TreeSpec, fake_system,
        installed_app,
    };

    const MOST_MILLIS: u128 = 50;
    const MOST_HEAP: usize = 5 * 1024 * 1024;
    const MOST_MILLIS_OF_HISTORY: u128 = 100;

    /// The interests of a real scan's shape, as the footprint test has them.
    fn interests() -> InterestSet {
        let interest = |pattern, claim, siblings: &[&str]| {
            Interest::new(pattern, claim, siblings.iter().map(|&name| name.into()).collect()).unwrap()
        };
        let mut set = InterestSet::new();
        set.add(
            ModuleId::new("bench").unwrap(),
            &[
                interest(Pattern::FolderName("node_modules".into()), Claim::Whole, &["package.json"]),
                interest(Pattern::MarkerFile("CACHEDIR.TAG".into()), Claim::Whole, &[]),
                interest(Pattern::Under(KnownFolder::Home, "Library/Caches/*".into()), Claim::Item, &[]),
            ],
        );
        set
    }

    /// The state the real scanner commits on the `LARGE` tree with the claims of a real scan's shape, the tree's root
    /// and the number of claims.
    fn large_state() -> (Arc<dyn DiskState>, PathBuf, usize) {
        large_state_claiming(0)
    }

    /// The category of the claims [`large_state_claiming`] adds.
    fn ignored() -> CategoryId {
        CategoryId::new(ModuleId::new("bench").unwrap(), "bench.ignored").unwrap()
    }

    /// Up to `count` folders below `folder` that hold no folder, none in a dependency tree or under `Library`.
    fn leaves(folder: &Path, count: usize, found: &mut Vec<PathBuf>) {
        let inner: Vec<PathBuf> = std::fs::read_dir(folder)
            .unwrap()
            .map(Result::unwrap)
            .filter(|entry| entry.file_type().unwrap().is_dir())
            .map(|entry| entry.path())
            .collect();
        if inner.is_empty() && found.len() < count {
            found.push(folder.to_path_buf());
        }
        for folder in inner.iter().filter(|path| !path.ends_with("node_modules") && !path.ends_with("Library")) {
            if found.len() < count {
                leaves(folder, count, found);
            }
        }
    }

    /// [`large_state`] with `more` folders that hold none claimed by [`ignored`].
    fn large_state_claiming(more: usize) -> (Arc<dyn DiskState>, PathBuf, usize) {
        let under = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/bench-trees");
        let tree = LargeTree::build(&TreeSpec::LARGE, &under).unwrap();
        let root = std::fs::canonicalize(tree.root()).unwrap();
        let volumes = FakeVolumes::default()
            .with("/", VolumeFacts { id: VolumeId::new(1), device: 1, case_sensitive: false, used: ByteSize::new(1) });
        let threads = std::thread::available_parallelism().map_or(1, NonZeroUsize::get).min(16);
        let options = ScannerOptions { threads: NonZeroUsize::new(threads).unwrap(), ..ScannerOptions::default() };
        let scanner = Scanner::new(
            Arc::new(StdReader::new()),
            Arc::new(volumes),
            Arc::new(FakeChangeJournal::default()),
            Arc::new(MemoryScanCache::with_cap(ByteSize::new(1 << 30))),
            home_anchor(&root),
            options,
        );
        let module = ModuleId::new("bench").unwrap();
        let deps = CategoryId::new(module, "bench.deps").unwrap();
        let caches = CategoryId::new(module, "bench.caches").unwrap();
        let (roots, interests) = ([root], interests());
        let request =
            WalkRequest { roots: &roots, interests: &interests, avoid: &[], places: &[], mode: WalkMode::Full };
        let mut claimed: BTreeMap<PathBuf, CategoryId> = BTreeMap::new();
        scanner
            .walk(
                &request,
                &CancelToken::new(),
                &mut |found| {
                    let category = if found.path.ends_with("node_modules") { deps } else { caches };
                    claimed.entry(found.path).or_insert(category);
                },
                &mut |_| {},
            )
            .unwrap();
        let mut extra = Vec::new();
        if more > 0 {
            leaves(&roots[0], more, &mut extra);
            // No finding names the apps here: an unclaimed cache is its app's own data.
            claimed.retain(|_, category| *category != caches);
        }
        claimed.extend(extra.into_iter().map(|path| (path, ignored())));
        let claims: Vec<ClaimedPath> =
            claimed.into_iter().map(|(path, category)| ClaimedPath { path, category }).collect();
        let [root] = roots;
        (scanner.commit(&claims).unwrap(), root, claims.len())
    }

    #[test]
    #[ignore = "the large tree, run by hand in release"]
    fn shares_of_the_large_tree_stay_within_the_budget() {
        let (state, _, claims) = large_state();

        let started = Instant::now();
        let shares = SharesBench::build(&*state);
        let elapsed = started.elapsed();

        let heap = shares.heap_bytes();
        let owners = state.owned().len();
        eprintln!("Shares::of over {claims} claims, {owners} owned nodes: {elapsed:.1?}, {heap} heap bytes");
        assert!(owners >= 1_000, "{owners} owners");
        assert!(elapsed.as_millis() <= MOST_MILLIS, "{elapsed:?}");
        assert!(heap <= MOST_HEAP, "{heap} bytes");
    }

    /// The time a scan's end spends on its point (plan 056): built before `ScanFinished`, appended after it. Run by
    /// hand, in release: `cargo nextest run -p fresher-e2e --release --run-ignored only --no-capture point_of`.
    #[test]
    #[ignore = "the large tree, run by hand in release"]
    fn point_of_the_large_tree_is_measured() {
        let (state, root, _) = large_state();
        let data = tempfile::tempdir().unwrap();
        let points = FileScanPoints::new(&DataFolder::open(data.path()).unwrap());

        let started = Instant::now();
        SharesBench::build(&*state);
        let shares = started.elapsed();
        let started = Instant::now();
        let point = fresher_engine::bench::point_of(state, &root).unwrap();
        let built = started.elapsed();
        let started = Instant::now();
        points.append(&point).unwrap();
        let appended = started.elapsed();

        eprintln!(
            "the point of the large tree: built in {built:.1?} (its shares alone {shares:.1?}), appended in {appended:.1?}"
        );
        assert_ne!(point.folders.len(), 0, "the tree has top-level folders");
    }

    /// A point of a full home: 60 categories, and as many apps and folders as a point keeps.
    fn full_point(at: u64) -> ScanPoint {
        let module = ModuleId::new("bench").unwrap();
        let size = PointSize { bytes: ByteSize::new(123_456_789_012), partial: false };
        let category = CategoryId::new(module, "bench.a-category-of-some-length").unwrap();
        let category = PointCategory {
            id: category,
            revision: 1,
            name: "The caches of some apps".into(),
            kind: CategoryIcon::Cache,
            module,
            size,
            whole: size,
            without: Some(u32::MAX),
        };
        let app = |index: usize| PointApp {
            id: BundleId::new(format!("com.vendor{index}.application")).unwrap(),
            name: format!("Application {index}"),
            installed: true,
            size,
            data: size,
            without: None,
            names: Some(u32::MAX),
        };
        let folder = |index: usize| PointFolder { name: format!("A folder {index}"), size, without: None };
        ScanPoint {
            at: Timestamp::from_secs(at),
            app_version: "0.5.0".into(),
            macos: Some(SystemVersion { major: 27, minor: 2 }),
            outcome: PointOutcome::Completed,
            volume: None,
            categories: vec![category; 60],
            empty: Vec::new(),
            modules: Vec::new(),
            apps: (0..fresher_core::TOP_APPS).map(app).collect(),
            folders: (0..fresher_core::TOP_FOLDERS).map(folder).collect(),
            rest: PointRest { apps: ByteSize::ZERO, folders: ByteSize::ZERO },
        }
    }

    /// The record of a cleanup of 500 items begun at `at`.
    fn begun(at: u64) -> BeginRecord {
        let sizes = Sizes::complete(ByteSize::new(123_456_789), ByteSize::new(123_456_789));
        let item = |index: u32| JournalItem {
            index,
            path: Some(format!("/Users/someone/Library/Caches/com.vendor{index}.application/Cache").into()),
            identity: None,
            more: Vec::new(),
            action: ActionKind::Remove,
            category: "bench.a-category-of-some-length".into(),
            key: format!("com.vendor{index}.application"),
            reason: Text::new(TextKey::new("bench.finding.reason").unwrap()),
            danger: DangerLevel::Safe,
            sizes,
        };
        BeginRecord {
            at: Timestamp::from_secs(at),
            method: Method::Trash,
            roots: vec!["/Users/someone".into()],
            space: Vec::new(),
            items: (0..500).map(item).collect(),
        }
    }

    /// What a scan's end reads for its growth (plan 010, design section 8): the whole history and the whole journal.
    /// Run by hand, in release:
    /// `cargo nextest run -p fresher-e2e --release --run-ignored only --no-capture the_history_of_a_full_file`.
    #[test]
    #[ignore = "a full history, run by hand in release"]
    fn the_history_of_a_full_file_is_read_within_its_budget() {
        const POINTS: u64 = 1 << 20;
        const JOURNAL: u64 = 4 << 20;
        let data = tempfile::tempdir().unwrap();
        let folder = DataFolder::open(data.path()).unwrap();
        let length = |name: &str| std::fs::metadata(data.path().join(name)).map_or(0, |file| file.len());
        let points = FileScanPoints::new(&folder);
        let mut grown = 0;
        // Until the next point would be trimmed, then no more: the file is as full as it gets.
        for at in 1.. {
            points.append(&full_point(at)).unwrap();
            let now = length("points.jsonl");
            if now <= grown || now + (now - grown) > POINTS {
                break;
            }
            grown = now;
        }
        let journal = FileCleanupJournal::open(&folder);
        for at in 1.. {
            let cleanup = journal.begin(&begun(at)).unwrap();
            for index in 0..500 {
                let outcome = RecordedOutcome::Moved;
                journal.item(&ItemRecord { cleanup, index, outcome, trashed: Vec::new(), went: None }).unwrap();
            }
            let end = EndRecord { cleanup, at: Timestamp::from_secs(at), ended: Ended::Completed, space: Vec::new() };
            journal.end(&end).unwrap();
            if length("cleanups.jsonl") >= JOURNAL {
                break;
            }
        }

        // The quickest of a few reads: what else the Mac does at that moment is no part of the cost.
        let timed = || {
            let started = Instant::now();
            let past = points.past().unwrap();
            let history = started.elapsed();
            let cleanups = journal.since(Timestamp::from_secs(0)).unwrap();
            (started.elapsed(), history, past.len(), cleanups.len())
        };
        let (all, history, past, cleanups) = (0..10).map(|_| timed()).min().unwrap();

        let (points, journal) = (length("points.jsonl"), length("cleanups.jsonl"));
        eprintln!("{past} points of {points} bytes, {cleanups} cleanups of {journal} bytes");
        eprintln!("read in {all:.1?} (the points alone {history:.1?})");
        assert!(points > POINTS * 9 / 10 && journal >= JOURNAL, "{points} and {journal} bytes");
        assert!(all.as_millis() <= MOST_MILLIS_OF_HISTORY, "{all:?}");
    }

    /// The large tree's files are sparse and take no room, and a point lists no folder without a byte: here each node
    /// takes the room its length says.
    struct Filled(Arc<dyn DiskState>);

    fn filled(mut node: NodeInfo) -> NodeInfo {
        node.sizes.allocated = node.sizes.logical;
        node
    }

    impl DiskState for Filled {
        fn id(&self) -> StateId {
            self.0.id()
        }

        fn taken(&self) -> Timestamp {
            self.0.taken()
        }

        fn roots(&self) -> Vec<NodeId> {
            self.0.roots()
        }

        fn node(&self, id: NodeId) -> Option<NodeInfo> {
            self.0.node(id).map(filled)
        }

        fn children(&self, id: NodeId, order: ChildOrder, offset: u32, limit: u32) -> Option<NodePage> {
            let page = self.0.children(id, order, offset, limit)?;
            Some(NodePage { nodes: page.nodes.into_iter().map(filled).collect(), ..page })
        }

        fn largest_files(&self, limit: u32) -> Vec<NodeInfo> {
            self.0.largest_files(limit)
        }

        fn search(&self, query: &str, limit: u32) -> Vec<NodeInfo> {
            self.0.search(query, limit)
        }

        fn unreadable(&self, limit: u32) -> Vec<UnreadablePlace> {
            self.0.unreadable(limit)
        }

        fn path(&self, id: NodeId) -> Option<PathBuf> {
            self.0.path(id)
        }

        fn owned(&self) -> Vec<(NodeId, CategoryId)> {
            self.0.owned()
        }

        fn find(&self, path: &Path) -> Option<NodeId> {
            self.0.find(path)
        }

        fn listed_in_full(&self, id: NodeId) -> bool {
            self.0.listed_in_full(id)
        }

        fn items(&self, root: NodeId, rule: &dyn ItemRule, min: ByteSize, limit: u32) -> Option<Vec<NodeId>> {
            self.0.items(root, rule, min, limit)
        }

        fn left_alone(
            &self,
            root: NodeId,
            rule: &dyn ItemRule,
            min: ByteSize,
            before: Timestamp,
        ) -> Option<Vec<LeftAlone>> {
            self.0.left_alone(root, rule, min, before)
        }
    }

    /// The same build with much to leave out (plan 010, step 03): 5 000 ignored claims and 500 installed apps, each
    /// with a data folder. The state's shares are part of it.
    #[test]
    #[ignore = "the large tree, run by hand in release"]
    fn point_of_the_large_tree_with_much_ignored_stays_within_the_budget() {
        let (state, root, _) = large_state_claiming(5_000);
        let state: Arc<dyn DiskState> = Arc::new(Filled(state));
        let hidden = state.owned().into_iter().filter(|&(_, category)| category == ignored()).count();
        let apps = (0..500)
            .map(|index| installed_app(&format!("com.vendor{index}.app"), &format!("App {index}"), "1.0").unwrap())
            .collect();
        let system = SystemPorts { apps: Arc::new(FakeInstalledApps::new(apps)), ..fake_system(&root) };

        // The quickest of a few builds: what else the Mac does at that moment is no part of the cost.
        let timed = || {
            let started = Instant::now();
            let shares = SharesBench::build(&*state);
            let alone = started.elapsed();
            drop(shares);
            let bench = PointBench::ignoring(Arc::clone(&state), &root, &system, ignored());
            let started = Instant::now();
            let point = bench.point().unwrap();
            (started.elapsed(), alone, point)
        };
        let (built, alone, point) = (0..10).map(|_| timed()).min_by_key(|(built, ..)| *built).unwrap();

        eprintln!("the point with {hidden} ignored claims: built in {built:.1?} (its shares alone {alone:.1?})");
        assert_eq!(hidden, 5_000);
        assert!(point.folders.iter().any(|folder| folder.without.is_some()));
        assert_eq!(point.apps.len(), fresher_core::TOP_APPS);
        assert!(built.as_millis() <= MOST_MILLIS, "{built:?}");
    }
}
