//! What the growth flows share: one fixture sandbox holding the homes of the stale-projects, app-caches and temp flows
//! and `fixtures/homes/growth-flow.toml`, scanned by the real scanner with eight of the app's modules, the real
//! settings file, scan cache, journal and `points.jsonl` in the sandbox's data folder (the shared flow home of
//! `support/home*.rs`). A category, a folder and a part of an app's data are ignored from the start. The clock and the
//! dates of the points are what a flow sets.

#[path = "../support/events.rs"]
mod events;
#[path = "../support/home.rs"]
#[expect(dead_code, reason = "the shared flow home keeps what the flows of other modules restart")]
mod home;
#[path = "../support/home_engine.rs"]
mod home_engine;
#[path = "../support/home_rescan.rs"]
mod home_rescan;
#[path = "../support/home_scan.rs"]
mod home_scan;

use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use fresher_core::growth::{Grew, GrowthRules, compare};
use fresher_core::{
    ByteSize, DiskSpace, IgnoreTarget, InstalledApp, PastPoint, PointsError, ScanPoint, ScanPoints, SettingUpdate,
    SettingValue,
};
use fresher_module_app_caches::AppCachesModule;
use fresher_module_app_leftovers::AppLeftoversModule;
use fresher_module_dev_caches::DevCachesModule;
use fresher_module_downloads::DownloadsModule;
use fresher_module_jetbrains::JetBrainsModule;
use fresher_module_logs::LogsModule;
use fresher_module_stale_projects::StaleProjectsModule;
use fresher_module_temp::TempModule;
use fresher_sandbox::Sandbox;
use fresher_store::{DataFolder, FileScanPoints};
use fresher_testing::{
    FIXTURE_NOW, FakeClock, FakeInstalledApps, FakeRunningApps, FakeVolumes, FixtureTree, installed_app,
};
use serde_json::Value;

use crate::support::fixtures;
use home::Flow;
use home_engine::{Extras, Parts, engine_with, no_installs, unknown_access};

pub(crate) const DAY: u64 = 86_400;
/// Above the smallest growth told, and on the disk for real.
pub(crate) const LARGE: usize = 101_000_000;
/// The folder of the home ignored from the start.
pub(crate) const KEEP: &str = "home/Media/keep";
/// The category ignored from the start.
pub(crate) const IGNORED: &str = "dev-caches.npm";

/// The real history of the data folder, which also keeps each point as the engine made it.
#[derive(Debug)]
struct Recorded {
    file: FileScanPoints,
    made: Mutex<Vec<ScanPoint>>,
}

impl ScanPoints for Recorded {
    fn append(&self, point: &ScanPoint) -> Result<(), PointsError> {
        let kept = self.file.append(point);
        self.made.lock().unwrap().push(point.clone());
        kept
    }

    fn past(&self) -> Result<Vec<PastPoint>, PointsError> {
        self.file.past()
    }
}

/// The sandbox, its engine, its clock and the points its scans made.
pub(crate) struct Home {
    pub(crate) flow: Flow,
    pub(crate) clock: Arc<FakeClock>,
    points: Arc<Recorded>,
}

impl Home {
    /// The sandbox with its engine, what is ignored from the start ignored, nothing scanned. The change journal
    /// answers one rescan, that nothing changed.
    pub(crate) fn new() -> Self {
        Self::over(FakeInstalledApps::new, None)
    }

    /// [`Home::new`] on a Mac with one more app, whose bundle cannot be read: the list of apps is not complete.
    pub(crate) fn with_an_unreadable_app() -> Self {
        Self::over(|apps| FakeInstalledApps::partial(apps, &["/Applications/Broken.app"]), None)
    }

    /// [`Home::new`] on a disk whose space is read: each point keeps its volume, 500 GB, 200 GB of it used.
    pub(crate) fn on_a_disk() -> Self {
        let gb = |count: u64| ByteSize::new(count * 1_000_000_000);
        Self::over(FakeInstalledApps::new, Some(FakeVolumes::disk("Macintosh HD", gb(500), gb(200), gb(300))))
    }

    fn over(installed: impl Fn(Vec<InstalledApp>) -> FakeInstalledApps, space: Option<DiskSpace>) -> Self {
        let parts = |sandbox: &Sandbox, clock: &Arc<FakeClock>| parts(sandbox, clock, &installed);
        let homes = ["stale-projects-flow", "app-caches-flow", "temp-flow", "growth-flow"]
            .map(|home| fs::read_to_string(fixtures().join("homes").join(format!("{home}.toml"))).unwrap());
        let tree = FixtureTree::from_toml_str(&homes.join("\n")).unwrap();
        let clock = Arc::new(FakeClock::at(FIXTURE_NOW));
        let mut flow = Flow::open(tree, |sandbox| parts(sandbox, &clock));
        let folder = DataFolder::open(flow.sandbox.data_folder()).unwrap();
        let points = Arc::new(Recorded { file: FileScanPoints::new(&folder), made: Mutex::default() });
        let extras = Extras { points: Some(Arc::clone(&points) as _), space, ..Extras::default() };
        flow.engine = engine_with(&flow.sandbox, &flow.stated, &flow.open_files, parts(&flow.sandbox, &clock), extras);
        let home = Self { flow, clock, points };
        home.ignore_paths(&[KEEP, "home/Library/Application Support/com.example.Editor/old"]);
        home.flow.engine.ignore(&IgnoreTarget::Category { category: IGNORED.into() }).unwrap();
        home
    }

    /// Makes `paths`, relative to the sandbox, all that is ignored by path.
    pub(crate) fn ignore_paths(&self, paths: &[&str]) {
        let value = SettingValue::Paths(paths.iter().map(|path| self.flow.path(path)).collect());
        self.flow.engine.update_setting(SettingUpdate { key: "core.ignore.paths".into(), value }).unwrap();
    }

    /// Writes a real file of [`LARGE`] bytes at `path`, relative to the sandbox.
    pub(crate) fn add_large(&self, path: &str) {
        let path = self.flow.path(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![1_u8; LARGE]).unwrap();
    }

    /// The point of a scan in full, once it is in the history.
    pub(crate) fn scanned(&self) -> ScanPoint {
        self.point_of(|| {
            self.flow.scan();
        })
    }

    /// The point of a scan that reads only what changed, which is nothing.
    pub(crate) fn rescanned(&self) -> ScanPoint {
        self.point_of(|| {
            self.flow.rescan();
        })
    }

    /// The point the scan `run` makes: it is kept just after `ScanFinished`, so it is waited for, up to 30 s.
    fn point_of(&self, run: impl FnOnce()) -> ScanPoint {
        let before = self.points.made.lock().unwrap().len();
        run();
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            if let Some(point) = self.points.made.lock().unwrap().get(before) {
                return point.clone();
            }
            assert!(Instant::now() < deadline, "the scan kept no point");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    pub(crate) fn history(&self) -> PathBuf {
        self.flow.sandbox.data_folder().join("points.jsonl")
    }

    /// Rewrites the history by hand: its one point as `edit` leaves the line, dated eight days before the clock's
    /// first moment. Gives that date.
    pub(crate) fn backdated(&self, edit: impl FnOnce(&mut Value)) -> u64 {
        let text = fs::read_to_string(self.history()).unwrap();
        let (header, line) = text.trim_end().split_once('\n').unwrap();
        // One point: a second line would not parse with the first.
        let mut point: Value = serde_json::from_str(line).unwrap();
        let at = FIXTURE_NOW - 8 * DAY;
        point["at"] = at.into();
        edit(&mut point);
        fs::write(self.history(), format!("{header}\n{point}\n")).unwrap();
        at
    }

    /// What grew from the reference to `now` by `min` bytes or more, by the history as it was before `now`, the last
    /// point kept: the comparison of the app, without the limit that hides what is small. With no byte at all it lists
    /// everything that is compared and did not shrink.
    pub(crate) fn grew_by(&self, min: u64, now: &ScanPoint) -> Grew {
        let mut past = self.points.past().unwrap();
        past.pop().unwrap();
        let rules = GrowthRules { min: ByteSize::new(min), ..GrowthRules::DEFAULT };
        let (then, between) = rules.reference(now.at, &past).unwrap();
        let by_status: Vec<_> = self
            .flow
            .engine
            .modules()
            .into_iter()
            .flat_map(|module| module.categories)
            .filter(|info| info.descriptor.by_status())
            .map(|info| info.descriptor.id())
            .collect();
        compare(now, then, between, &rules, |category| by_status.contains(&category))
    }
}

/// The engine's parts: eight modules in the app's order, `Editor` and `WebStorm` 2025.3 installed, nothing open.
fn parts(
    sandbox: &Sandbox,
    clock: &Arc<FakeClock>,
    installed: impl Fn(Vec<InstalledApp>) -> FakeInstalledApps,
) -> Parts {
    Parts {
        modules: vec![
            Box::new(JetBrainsModule::new().unwrap()),
            Box::new(TempModule::new().unwrap()),
            Box::new(DevCachesModule::new().unwrap()),
            Box::new(AppLeftoversModule::new().unwrap()),
            Box::new(AppCachesModule::new().unwrap()),
            Box::new(LogsModule::new().unwrap()),
            Box::new(DownloadsModule::new().unwrap()),
            Box::new(StaleProjectsModule::new().unwrap()),
        ],
        clock: Arc::clone(clock),
        journal: home_rescan::journal(sandbox, &[vec![]]),
        installed: installed(vec![
            installed_app("com.example.Editor", "Editor", "1.0").unwrap(),
            installed_app("com.jetbrains.WebStorm", "WebStorm", "2025.3.1").unwrap(),
        ]),
        running: FakeRunningApps::default(),
        access: unknown_access(),
        installs: no_installs(),
        threads: 2.try_into().unwrap(),
        avoid: Vec::new(),
    }
}
