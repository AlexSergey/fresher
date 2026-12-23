use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use fresher_core::{
    Access, AppId, BundleFacts, CancelToken, Capability, Cleaner, CleanupContext, CleanupPlanView, Completeness,
    ConfirmedPlan, DangerLevel, Depth, Ended, FindingId, InstalledApp, InstalledApps, InstalledList, ItemDone,
    ItemOutcome, ItemProgress, NodeKind, PlanItem, Protected, PutBackOutcome, Rehearsal, RunningApp, RunningApps,
    Sizes, StateId, SystemError, TrashState, TrashedItem,
};
use fresher_testing::{FakeAccess, FakeCleaner, FakeInstalledApps, FixedDiskState, running_app};

use super::super::fixture::{app, at, facts, idle, state, system};
use crate::Engine;
use crate::cleanup::testing::{echo, select, wait_for_cleanup};
use crate::testing::{Fixture, ScriptedWalk, TestModule, bytes, scan};

const EDITOR: AppId = AppId::new(StateId::new(1), 0);
const BUNDLE: &str = "/Applications/Editor.app";
const CACHES: &str = "/home/Library/Caches/com.example.Editor";

fn editor() -> InstalledApp {
    app("com.example.Editor", "Editor")
}

/// The editor's files, one of each kind but the group container, and `more`.
fn home(more: &[(&str, NodeKind, u64)]) -> FixedDiskState {
    home_of(1, more)
}

/// [`home`] as the state `id`.
fn home_of(id: u32, more: &[(&str, NodeKind, u64)]) -> FixedDiskState {
    let mut entries = vec![
        (CACHES, NodeKind::Folder, 10),
        ("/home/Library/Logs/com.example.Editor", NodeKind::Folder, 1),
        ("/home/Library/Saved Application State/com.example.Editor.savedState", NodeKind::Folder, 2),
        ("/home/Library/LaunchAgents/com.example.Editor.plist", NodeKind::File, 1),
        ("/home/Library/HTTPStorages/com.example.Editor", NodeKind::Folder, 4),
        ("/home/Library/Preferences/com.example.Editor.plist", NodeKind::File, 3),
        ("/home/Library/Application Support/com.example.Editor", NodeKind::Folder, 20),
        ("/home/Library/Containers/com.example.Editor", NodeKind::Folder, 30),
    ];
    entries.extend_from_slice(more);
    state(id, &entries)
}

/// The editor installed, its bundle's facts `bundle`.
fn installed(bundle: BundleFacts) -> FakeInstalledApps {
    FakeInstalledApps::new(vec![editor()]).with_bundle(editor().path, Ok(bundle))
}

/// What an uninstall test is made of.
struct World {
    state: FixedDiskState,
    apps: FakeInstalledApps,
    running: Arc<dyn RunningApps>,
    cleaner: Arc<dyn Cleaner>,
    /// A module `alpha` finds the editor's caches folder as `alpha.caches`, finding 1.
    caches_finding: bool,
}

impl World {
    /// The editor's home, its bundle of 100 bytes, nothing running, the fake cleaner.
    fn new() -> Self {
        Self {
            state: home(&[]),
            apps: installed(facts(100, None)),
            running: idle(),
            cleaner: Arc::new(FakeCleaner::default()),
            caches_finding: false,
        }
    }

    fn fixture(mut self) -> Fixture {
        let state = std::mem::replace(&mut self.state, state(1, &[]));
        self.fixture_over(ScriptedWalk::new().committing(vec![Arc::new(state)]))
    }

    /// The world over `walk`, which commits its own states.
    fn fixture_over(self, mut walk: ScriptedWalk) -> Fixture {
        if self.caches_finding {
            walk = walk.folder("com.example.Editor", CACHES, bytes(10));
        }
        let mut fixture = Fixture::new(walk)
            .system(system(Arc::new(self.apps), self.running))
            .access(FakeAccess::with(&[(Capability::OtherAppsData, Access::Granted)]))
            .cleaner(Arc::new(Wrapped(self.cleaner)));
        if self.caches_finding {
            let alpha =
                TestModule::builder("alpha").category("alpha.caches", DangerLevel::Safe).folder("com.example.Editor");
            fixture = fixture.module(alpha);
        }
        fixture
    }

    /// The engine of the world after one scan.
    fn scanned(self) -> Engine {
        scanned(self.fixture())
    }
}

fn scanned(fixture: Fixture) -> Engine {
    let engine = fixture.engine();
    scan(&engine);
    engine
}

/// A cleaner the test keeps a handle on.
struct Wrapped(Arc<dyn Cleaner>);

impl Cleaner for Wrapped {
    fn rehearse(&self, roots: &[PathBuf], items: &[PlanItem], cx: &CleanupContext<'_>, depth: Depth) -> Vec<Rehearsal> {
        self.0.rehearse(roots, items, cx, depth)
    }

    fn execute(
        &self,
        plan: ConfirmedPlan,
        cx: &CleanupContext<'_>,
        cancel: &CancelToken,
        progress: &(dyn Fn(ItemProgress) + Sync),
        out: &mut dyn FnMut(ItemDone),
    ) -> Ended {
        self.0.execute(plan, cx, cancel, progress, out)
    }

    fn protection(&self) -> fresher_core::Protection {
        self.0.protection()
    }

    fn locate(&self, items: &[TrashedItem]) -> Vec<TrashState> {
        self.0.locate(items)
    }

    fn put_back(&self, item: &TrashedItem, cx: &CleanupContext<'_>) -> PutBackOutcome {
        self.0.put_back(item, cx)
    }
}

/// The fake cleaner, noting what the context's protection answers for the editor's bundle and the context's roots, at
/// each rehearsal and each execution.
#[derive(Debug, Default)]
struct Probe {
    inner: FakeCleaner,
    answers: Mutex<Vec<Result<(), Protected>>>,
    roots: Mutex<Vec<Vec<PathBuf>>>,
}

impl Probe {
    fn note(&self, cx: &CleanupContext<'_>) {
        self.answers.lock().unwrap().push(cx.protection.check(Path::new(BUNDLE)));
        self.roots.lock().unwrap().push(cx.roots.to_vec());
    }

    fn answers(&self) -> Vec<Result<(), Protected>> {
        self.answers.lock().unwrap().clone()
    }
}

impl Cleaner for Probe {
    fn rehearse(&self, roots: &[PathBuf], items: &[PlanItem], cx: &CleanupContext<'_>, depth: Depth) -> Vec<Rehearsal> {
        self.note(cx);
        self.inner.rehearse(roots, items, cx, depth)
    }

    fn execute(
        &self,
        plan: ConfirmedPlan,
        cx: &CleanupContext<'_>,
        cancel: &CancelToken,
        progress: &(dyn Fn(ItemProgress) + Sync),
        out: &mut dyn FnMut(ItemDone),
    ) -> Ended {
        self.note(cx);
        self.inner.execute(plan, cx, cancel, progress, out)
    }

    fn protection(&self) -> fresher_core::Protection {
        self.inner.protection()
    }

    fn locate(&self, items: &[TrashedItem]) -> Vec<TrashState> {
        self.inner.locate(items)
    }

    fn put_back(&self, item: &TrashedItem, cx: &CleanupContext<'_>) -> PutBackOutcome {
        self.inner.put_back(item, cx)
    }
}

/// The paths of the pending plan's one item, the bundle first.
fn planned(engine: &Engine) -> Vec<PathBuf> {
    let pending = engine.shared.pending.lock().unwrap();
    let (plan, _) = pending.pending().unwrap();
    assert_eq!(plan.items().len(), 1, "an uninstall is one item");
    plan.items()[0].action().parts().to_vec()
}

fn has_pending(engine: &Engine) -> bool {
    engine.shared.pending.lock().unwrap().pending().is_some()
}

/// The paths below `/home/Library`.
fn library(paths: &[&str]) -> Vec<PathBuf> {
    paths.iter().map(|path| PathBuf::from("/home/Library").join(path)).collect()
}

/// Confirms `view` to the Trash and waits for the cleanup's end.
fn confirm(engine: &Engine, view: &CleanupPlanView) {
    let events = engine.subscribe();
    engine.confirm_cleanup(&echo(view, "trash")).unwrap();
    wait_for_cleanup(&events);
}

/// The ids of the findings on Scan.
fn shown(engine: &Engine) -> Vec<FindingId> {
    engine.shared.results.lock().unwrap().visible().iter().map(fresher_core::Finding::id).collect()
}

/// The names of the Apps list's rows.
fn listed(engine: &Engine) -> Vec<String> {
    engine.apps(fresher_core::AppsQuery::default()).unwrap().apps.into_iter().map(|row| row.name).collect()
}

fn opened(ids: &[&str]) -> Vec<RunningApp> {
    vec![running_app("Editor", ids).unwrap()]
}

/// The copy macOS opens of two copies of the editor, first in the installed list, and the older copy.
const CARRIER: AppId = AppId::new(StateId::new(1), 0);
const OLDER: AppId = AppId::new(StateId::new(1), 1);
const HOME_BUNDLE: &str = "/home/Applications/Editor.app";
/// A helper only the older copy has.
const LEGACY: &str = "com.example.Legacy";

/// The editor at 1.1 in `carrier`, 100 bytes, and its 1.0 copy in `older`, with the helper `LEGACY`, of facts
/// `older_facts`.
fn copies(carrier: &str, older: &str, older_facts: BundleFacts) -> FakeInstalledApps {
    let newer = InstalledApp { version: Some("1.1".into()), ..at(editor(), carrier) };
    let mut old = at(editor(), older);
    old.helpers = vec![fresher_core::BundleId::new(LEGACY).unwrap()];
    FakeInstalledApps::new(vec![newer, old])
        .with_bundle(carrier, Ok(facts(100, None)))
        .with_bundle(older, Ok(older_facts))
}

/// The editor's home with the 1.1 copy in `/Applications` and the 1.0 copy, 50 bytes, in the user's apps folder.
fn twins() -> World {
    World { apps: copies(BUNDLE, HOME_BUNDLE, facts(50, None)), ..World::new() }
}

/// The pending plan's other copies; `None` when no uninstall is pending.
fn planned_copies(engine: &Engine) -> Option<Vec<PathBuf>> {
    match engine.shared.pending.lock().unwrap().pending()?.1 {
        crate::cleanup::Purpose::Uninstall { copies, .. } => Some(copies.clone()),
        crate::cleanup::Purpose::Selection => None,
    }
}

/// The installed apps of `inner`, whose bundle `path` is no longer on disk as listed once `gone` is set.
struct Vanishing {
    inner: FakeInstalledApps,
    path: PathBuf,
    gone: AtomicBool,
}

impl InstalledApps for Vanishing {
    fn list(&self) -> Result<InstalledList, SystemError> {
        self.inner.list()
    }

    fn find(&self, ids: &[fresher_core::BundleId], cancel: &CancelToken) -> Result<Vec<PathBuf>, SystemError> {
        self.inner.find(ids, cancel)
    }

    fn search_complete(&self, cancel: &CancelToken) -> Result<(), SystemError> {
        self.inner.search_complete(cancel)
    }

    fn bundle(&self, app: &InstalledApp, cancel: &CancelToken) -> Result<BundleFacts, SystemError> {
        self.inner.bundle(app, cancel)
    }

    fn is_as_listed(&self, path: &Path) -> bool {
        !(self.gone.load(Ordering::SeqCst) && path == self.path) && self.inner.is_as_listed(path)
    }
}

/// An engine whose finding 1, the editor's caches, a cleanup deleted in part; the walk commits `home` twice more.
fn stopped_caches(walk: ScriptedWalk) -> Engine {
    let cleaner = FakeCleaner::default().ending(FindingId::new(1), ItemOutcome::PartlyDeleted { gone: 3 });
    let world = World { cleaner: Arc::new(cleaner), caches_finding: true, ..World::new() };
    let engine = scanned(world.fixture_over(walk));
    let view = engine.prepare_cleanup(&select(&[1], &[])).unwrap();
    let events = engine.subscribe();
    engine.confirm_cleanup(&echo(&view, "permanent")).unwrap();
    wait_for_cleanup(&events);
    engine
}

/// The editor's home as the first scan and the second commit it.
fn two_homes() -> ScriptedWalk {
    ScriptedWalk::new().committing(vec![Arc::new(home(&[])), Arc::new(home_of(2, &[]))])
}

/// A size of which nothing is known but that it may be more.
fn not_measured() -> Sizes {
    Sizes { completeness: Completeness::Partial, ..Sizes::ZERO }
}

/// The sizes the page of app `id` shows for what is at `path`.
fn on_page(engine: &Engine, id: AppId, path: &str) -> Sizes {
    engine.app(id).unwrap().items.iter().find(|item| item.path == Path::new(path)).unwrap().sizes
}

/// The pending plan's one item: its sizes and what its growth is told from.
fn sized(engine: &Engine) -> (Sizes, u64) {
    let pending = engine.shared.pending.lock().unwrap();
    let item = &pending.pending().unwrap().0.items()[0];
    (item.sizes(), item.growth_base().bytes())
}

mod negative {
    use std::sync::Arc;

    use fresher_core::{
        Access, AppId, AppOffer, AppsQuery, BundleFacts, Capability, CommandError, Completeness, EntryFacts, Failure,
        FindingId, InstalledBy, ItemOutcome, KeptReason, Manager, NodeKind, NotOffered, Operation, Protected, Sizes,
        SkipReason, StateId, UninstallChoice,
    };
    use fresher_testing::{FakeAccess, FakeCleaner, FakeInstalledApps, FakeRunningApps};
    use serde_json::json;

    use super::super::super::fixture::facts;
    use super::super::super::fixture::idle;
    use super::{
        AtomicBool, BUNDLE, CACHES, CARRIER, EDITOR, HOME_BUNDLE, LEGACY, OLDER, Ordering, Path, PathBuf, Probe,
        Vanishing, World, confirm, copies, editor, has_pending, home, installed, library, listed, not_measured,
        on_page, opened, planned, planned_copies, scanned, shown, sized, state, stopped_caches, system, twins,
        two_homes,
    };
    use crate::cleanup::testing::{echo, select};
    use crate::testing::{MemorySettings, ScriptedWalk, bytes, engine, scan, wait_for_finish, wait_until_idle};
    use fresher_testing::running_app;

    #[test]
    fn a_part_removed_in_part_counts_no_size_and_the_uninstall_stays_possible() {
        let engine = stopped_caches(two_homes());

        assert_eq!(on_page(&engine, EDITOR, CACHES), not_measured());
        assert_eq!(on_page(&engine, EDITOR, "/home/Library/Logs/com.example.Editor"), bytes(1));
        let row = engine.apps(AppsQuery::default()).unwrap().apps.remove(0);
        assert_eq!(row.sizes, Sizes { completeness: Completeness::Partial, ..bytes(161) });
        for (choice, size) in [(UninstallChoice::Everything, 161), (UninstallChoice::KeepData, 104)] {
            let view = engine.prepare_uninstall(EDITOR, choice).unwrap();

            assert_eq!(view.left_out, [], "{choice:?}");
            // The guard tells growth from the size of the scan: what is left may be large and is no growth.
            let partial = Sizes { completeness: Completeness::Partial, ..bytes(size) };
            assert_eq!(sized(&engine), (partial, size + 10), "{choice:?}");
        }
        let view = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData).unwrap();
        confirm(&engine, &view);
        assert_eq!(listed(&engine), Vec::<String>::new());
    }

    #[test]
    fn a_part_removed_in_part_counts_no_size_after_a_scan_that_was_cancelled() {
        let (walk, gate) = two_homes().hold();
        gate.release();
        let engine = stopped_caches(walk);
        gate.close();
        let events = engine.subscribe();
        engine.start_scan(crate::ScanMode::Auto).unwrap();
        engine.cancel_scan().unwrap();
        wait_for_finish(&events);
        wait_until_idle(&engine);

        let view = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData).unwrap();

        assert_eq!(view.left_out, []);
        assert_eq!(sized(&engine).0, Sizes { completeness: Completeness::Partial, ..bytes(104) });
        assert_eq!(on_page(&engine, EDITOR, CACHES), not_measured());
    }

    #[test]
    fn a_bundle_never_measured_stays_unknown_after_it_went_in_part() {
        let engine = World { apps: FakeInstalledApps::new(vec![editor()]), ..World::new() }.scanned();
        engine.shared.results.lock().unwrap().keep_in_part(vec![BUNDLE.into()]);

        let sizes = on_page(&engine, EDITOR, BUNDLE);

        assert_eq!(sizes, Sizes { completeness: Completeness::Unknown, ..Sizes::ZERO });
    }

    #[test]
    fn bundles_an_uninstall_left_untouched_count_no_size_on_a_retry() {
        let cleaner = FakeCleaner::default().ending(FindingId::new(1), ItemOutcome::PartlyDeleted { gone: 3 });
        let engine = World { cleaner: Arc::new(cleaner), ..twins() }.scanned();
        let view = engine.prepare_uninstall(CARRIER, UninstallChoice::Everything).unwrap();
        confirm(&engine, &view);

        let again = engine.prepare_uninstall(CARRIER, UninstallChoice::Everything).unwrap();

        assert_eq!(again.left_out, []);
        assert_eq!(sized(&engine), (not_measured(), 221));
        assert_eq!(on_page(&engine, CARRIER, BUNDLE), not_measured());
    }

    #[test]
    fn prepare_uninstall_while_scanning_is_busy() {
        let (walk, gate) = ScriptedWalk::held();
        let engine = engine(walk);
        let events = engine.subscribe();
        engine.start_scan(crate::ScanMode::Auto).unwrap();

        let error = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData);

        assert_eq!(error, Err(CommandError::Busy { running: Operation::Scan }));
        gate.release();
        wait_for_finish(&events);
    }

    #[test]
    fn an_unknown_app_is_refused() {
        let engine = World::new().scanned();

        for id in [AppId::new(StateId::new(9), 0), AppId::new(StateId::new(1), 1)] {
            assert_eq!(engine.prepare_uninstall(id, UninstallChoice::KeepData), Err(CommandError::UnknownApp { id }));
        }
        assert!(!has_pending(&engine));
    }

    #[test]
    fn an_app_not_offered_is_refused_with_its_reason() {
        let homebrew = Some(InstalledBy::new(Manager::Homebrew, "editor").unwrap());
        let root_owned = BundleFacts { entry: EntryFacts::default(), ..facts(100, None) };
        let cases = [
            (FakeInstalledApps::new(vec![editor()]), NotOffered::Unmeasured),
            (installed(BundleFacts { installed_by: homebrew, ..facts(100, None) }), NotOffered::InstalledBy),
            (installed(root_owned), NotOffered::NeedsAdministrator),
        ];
        for (apps, reason) in cases {
            let engine = World { apps, ..World::new() }.scanned();

            let refused = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData);

            assert_eq!(refused, Err(CommandError::UninstallRefused { reason }));
            assert!(!has_pending(&engine));
        }
    }

    #[test]
    fn an_uninstall_without_the_agreement_is_blocked_and_holds_no_plan() {
        let engine = scanned(World::new().fixture().unaccepted());

        let refused = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData);
        let unknown = AppId::new(StateId::new(9), 0);

        assert_eq!(refused, Err(CommandError::CleaningBlocked { reason: fresher_core::BlockedReason::Agreement }));
        assert!(!has_pending(&engine));
        assert_eq!(
            engine.prepare_uninstall(unknown, UninstallChoice::KeepData),
            Err(CommandError::UnknownApp { id: unknown })
        );
        let unmeasured =
            scanned(World { apps: FakeInstalledApps::new(vec![editor()]), ..World::new() }.fixture().unaccepted());
        assert_eq!(
            unmeasured.prepare_uninstall(EDITOR, UninstallChoice::KeepData),
            Err(CommandError::UninstallRefused { reason: NotOffered::Unmeasured })
        );
    }

    #[test]
    fn an_app_opened_since_the_list_is_refused_open() {
        let running = FakeRunningApps::default().then(opened(&["com.example.Editor"]));
        let engine = World { running: Arc::new(running), ..World::new() }.scanned();
        let rows = engine.apps(AppsQuery::default()).unwrap().apps;
        assert_eq!(rows[0].offer, AppOffer::Offered);

        let refused = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData);

        assert_eq!(refused, Err(CommandError::UninstallRefused { reason: NotOffered::Open }));
    }

    #[test]
    fn an_app_opened_since_the_plan_is_refused_at_its_confirmation() {
        let cleaner = Arc::new(FakeCleaner::default());
        let running = FakeRunningApps::default().then(opened(&["com.example.Editor"]));
        let world = World { running: Arc::new(running), cleaner: Arc::clone(&cleaner) as _, ..World::new() };
        let engine = world.scanned();
        let view = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData).unwrap();

        let refused = engine.confirm_cleanup(&echo(&view, "trash"));

        assert_eq!(refused, Err(CommandError::UninstallRefused { reason: NotOffered::Open }));
        assert_eq!(cleaner.executed(), []);
        assert!(!has_pending(&engine));
        assert_eq!(listed(&engine), ["Editor"]);
    }

    #[test]
    fn a_permanent_uninstall_is_never_offered_and_refused_with_nothing_executed() {
        let cleaner = Arc::new(FakeCleaner::default());
        let engine = World { cleaner: Arc::clone(&cleaner) as _, ..World::new() }.scanned();
        let view = engine.prepare_uninstall(EDITOR, UninstallChoice::Everything).unwrap();
        assert!(!view.permanent_available, "an uninstall always goes to the Trash");

        let refused = engine.confirm_cleanup(&echo(&view, "permanent"));

        assert_eq!(refused, Err(CommandError::PlanMismatch));
        assert_eq!(cleaner.executed(), []);
        assert!(!has_pending(&engine));
        assert_eq!(listed(&engine), ["Editor"]);
        assert_eq!(engine.cleanups(0, 10).total, 0);
    }

    #[test]
    fn a_bundle_not_on_disk_as_listed_is_refused() {
        let apps = installed(facts(100, None)).with_stray_bundle(BUNDLE);
        let engine = World { apps, ..World::new() }.scanned();

        let refused = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData);

        assert_eq!(refused, Err(CommandError::UninstallRefused { reason: NotOffered::Unmeasured }));
        assert!(!has_pending(&engine));
    }

    #[test]
    fn more_than_64_paths_is_refused_too_many_files() {
        let names: Vec<String> =
            (0..60).map(|n| format!("/home/Library/LaunchAgents/com.example.Editor.agent{n:02}.plist")).collect();
        let more: Vec<(&str, NodeKind, u64)> = names.iter().map(|name| (name.as_str(), NodeKind::File, 1)).collect();
        let engine = World { state: home(&more), ..World::new() }.scanned();

        // 1 bundle, 4 parts and 60 more agents: 65 paths.
        let refused = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData);

        assert_eq!(refused, Err(CommandError::UninstallRefused { reason: NotOffered::TooManyFiles }));
        assert!(!has_pending(&engine));
    }

    #[test]
    fn a_kept_part_is_never_in_the_plan() {
        let partial = FakeInstalledApps::partial(vec![editor()], &["/Applications/Broken.app"])
            .with_bundle(editor().path, Ok(facts(100, None)));
        let ignore = MemorySettings::with(&[("core.ignore.paths", json!([CACHES]))]);
        let denied = FakeAccess::with(&[(Capability::OtherAppsData, Access::Denied)]);
        let engines = [
            (World { apps: partial, ..World::new() }.scanned(), KeptReason::Shared),
            (World { state: state(1, &[(CACHES, NodeKind::Link, 10)]), ..World::new() }.scanned(), KeptReason::Link),
            (scanned(World::new().fixture().settings(ignore)), KeptReason::Ignored),
            (scanned(World::new().fixture().access(denied)), KeptReason::NeedsPermission),
        ];
        for (engine, reason) in engines {
            let items = engine.app(EDITOR).unwrap().items;
            let is_kept =
                |item: &&fresher_core::FootprintItem| item.kept.as_ref().is_some_and(|kept| kept.reason == reason);
            let kept: Vec<_> = items.iter().filter(is_kept).map(|item| item.path.clone()).collect();
            assert_ne!(kept, Vec::<PathBuf>::new(), "{reason:?}");

            engine.prepare_uninstall(EDITOR, UninstallChoice::Everything).unwrap();

            let planned = planned(&engine);
            assert!(kept.iter().all(|path| !planned.contains(path)), "{reason:?}: {planned:?}");
            assert_eq!(planned[0], PathBuf::from(BUNDLE));
        }
    }

    #[test]
    fn keep_data_never_takes_settings_or_support() {
        let engine = World::new().scanned();

        engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData).unwrap();

        let planned = planned(&engine);
        for path in library(&[
            "HTTPStorages/com.example.Editor",
            "Preferences/com.example.Editor.plist",
            "Application Support/com.example.Editor",
            "Containers/com.example.Editor",
        ]) {
            assert!(!planned.contains(&path), "{}", path.display());
        }
    }

    #[test]
    fn a_part_the_rehearsal_refuses_leaves_the_whole_app_out() {
        let uninstall = FindingId::new(1);
        let refused = PathBuf::from(CACHES);
        let cleaner = FakeCleaner::default().skipping_part(uninstall, SkipReason::Vanished, refused.clone());
        let engine = World { cleaner: Arc::new(cleaner), ..World::new() }.scanned();

        let view = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData).unwrap();

        assert_eq!(view.groups, []);
        assert_eq!(view.left_out.len(), 1);
        assert_eq!(view.left_out[0].finding(), uninstall);
        assert_eq!(view.left_out[0].reason(), &SkipReason::Vanished);
        assert_eq!(view.left_out[0].part(), Some(refused.as_path()));
        assert_eq!(engine.confirm_cleanup(&echo(&view, "trash")), Err(CommandError::NothingToClean));
    }

    #[test]
    fn a_new_scan_kills_the_uninstall_plan() {
        let engine = World::new().scanned();
        engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData).unwrap();

        scan(&engine);

        assert!(!has_pending(&engine));
    }

    #[test]
    fn the_uninstall_finding_is_never_in_the_results() {
        let engine = World { caches_finding: true, ..World::new() }.scanned();
        let (overview, findings) = (engine.overview().unwrap(), shown(&engine));

        let view = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData).unwrap();

        let uninstall = view.groups[0].items[0].finding;
        assert_eq!(engine.overview().unwrap(), overview);
        assert_eq!(shown(&engine), findings);
        assert_eq!(engine.finding(uninstall), Err(CommandError::UnknownFinding { id: uninstall }));
        let selected = engine.prepare_cleanup(&select(&[uninstall.get()], &[]));
        assert_eq!(selected, Err(CommandError::UnknownFinding { id: uninstall }));
    }

    #[test]
    fn an_ordinary_cleanup_is_rehearsed_and_cleaned_with_the_apps_folder_refused() {
        let probe = Arc::new(Probe::default());
        let engine = World { caches_finding: true, cleaner: Arc::clone(&probe) as _, ..World::new() }.scanned();
        let view = engine.prepare_cleanup(&select(&[1], &[])).unwrap();

        confirm(&engine, &view);

        assert_eq!(probe.answers(), [Err(Protected::Never), Err(Protected::Never)]);
    }

    #[test]
    fn a_failed_uninstall_keeps_the_app_and_its_findings() {
        let failed = ItemOutcome::Failed { reason: Failure::TrashRefused.text() };
        let cleaner = FakeCleaner::default().ending(FindingId::new(2), failed);
        let engine = World { caches_finding: true, cleaner: Arc::new(cleaner), ..World::new() }.scanned();
        let view = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData).unwrap();
        assert_eq!(view.groups[0].items[0].finding, FindingId::new(2));

        confirm(&engine, &view);

        assert_eq!(shown(&engine), [FindingId::new(1)]);
        assert_eq!(listed(&engine), ["Editor"]);
    }
    #[test]
    fn everything_on_an_older_copy_is_refused() {
        let engine = twins().scanned();

        let refused = engine.prepare_uninstall(OLDER, UninstallChoice::Everything);

        assert_eq!(refused, Err(CommandError::UninstallRefused { reason: NotOffered::OtherCopy }));
        assert!(!has_pending(&engine));
    }

    #[test]
    fn the_carrier_s_everything_keeps_the_shared_data_while_a_copy_is_running() {
        let running = FakeRunningApps::new(vec![running_app("Legacy", &[LEGACY]).unwrap()]);
        let engine = World { running: Arc::new(running), ..twins() }.scanned();

        engine.prepare_uninstall(CARRIER, UninstallChoice::Everything).unwrap();

        assert_eq!(planned(&engine), [PathBuf::from(BUNDLE)], "neither the shared data nor the other copy");
        assert_eq!(planned_copies(&engine), Some(Vec::new()));
    }

    #[test]
    fn the_carrier_s_everything_keeps_it_while_a_copy_needs_an_administrator() {
        let root_owned = BundleFacts { entry: EntryFacts::default(), ..facts(50, None) };
        let engine = World { apps: copies(BUNDLE, HOME_BUNDLE, root_owned), ..World::new() }.scanned();

        engine.prepare_uninstall(CARRIER, UninstallChoice::Everything).unwrap();

        assert_eq!(planned(&engine), [PathBuf::from(BUNDLE)]);
        assert_eq!(planned_copies(&engine), Some(Vec::new()));
    }

    #[test]
    fn a_carrier_changed_before_the_confirmation_is_plan_gone() {
        // Within one state the copy macOS opens never changes through the engine's own calls: a plan that takes the
        // other copies is judged here for an app that no longer carries them.
        let engine = twins().scanned();
        engine.prepare_uninstall(CARRIER, UninstallChoice::Everything).unwrap();

        let judged = super::super::judge_again(&engine.shared, OLDER, Path::new(HOME_BUNDLE), &[PathBuf::from(BUNDLE)]);

        assert_eq!(judged, Err(CommandError::PlanGone));
    }

    #[test]
    fn an_other_copy_gone_before_the_confirmation_is_plan_gone() {
        let cleaner = Arc::new(FakeCleaner::default());
        let world = World { cleaner: Arc::clone(&cleaner) as _, ..twins() };
        let vanishing = Arc::new(Vanishing {
            inner: copies(BUNDLE, HOME_BUNDLE, facts(50, None)),
            path: PathBuf::from(HOME_BUNDLE),
            gone: AtomicBool::new(false),
        });
        let engine = scanned(world.fixture().system(system(Arc::clone(&vanishing) as _, idle())));
        let view = engine.prepare_uninstall(CARRIER, UninstallChoice::Everything).unwrap();
        assert_eq!(planned_copies(&engine), Some(vec![PathBuf::from(HOME_BUNDLE)]));

        vanishing.gone.store(true, Ordering::SeqCst);
        let refused = engine.confirm_cleanup(&echo(&view, "trash"));

        assert_eq!(refused, Err(CommandError::PlanGone));
        assert_eq!(cleaner.executed(), []);
        assert!(!has_pending(&engine));
        let again = engine.prepare_uninstall(CARRIER, UninstallChoice::Everything);
        assert_eq!(again, Err(CommandError::UninstallRefused { reason: NotOffered::Unmeasured }));
    }

    #[test]
    fn an_other_copy_opened_before_the_confirmation_is_plan_gone() {
        let cleaner = Arc::new(FakeCleaner::default());
        // Asked twice at the plan (the copy macOS opens, then the other copy), then the older copy's helper runs.
        let running = FakeRunningApps::default().then(Vec::new()).then(vec![running_app("Legacy", &[LEGACY]).unwrap()]);
        let world = World { running: Arc::new(running), cleaner: Arc::clone(&cleaner) as _, ..twins() };
        let engine = world.scanned();
        let view = engine.prepare_uninstall(CARRIER, UninstallChoice::Everything).unwrap();
        assert_eq!(planned_copies(&engine), Some(vec![PathBuf::from(HOME_BUNDLE)]));

        let refused = engine.confirm_cleanup(&echo(&view, "trash"));

        assert_eq!(refused, Err(CommandError::PlanGone));
        assert_eq!(cleaner.executed(), []);
    }

    #[test]
    fn too_many_parts_with_the_other_copies_are_refused() {
        let names: Vec<String> =
            (0..55).map(|n| format!("/home/Library/LaunchAgents/com.example.Editor.agent{n:02}.plist")).collect();
        let more: Vec<(&str, NodeKind, u64)> = names.iter().map(|name| (name.as_str(), NodeKind::File, 1)).collect();
        let engine = World { state: home(&more), ..twins() }.scanned();

        // 1 bundle, 1 other copy, 8 parts and 55 more agents: 65 paths; without the other copy they would be 64.
        let refused = engine.prepare_uninstall(CARRIER, UninstallChoice::Everything);

        assert_eq!(refused, Err(CommandError::UninstallRefused { reason: NotOffered::TooManyFiles }));
        assert!(!has_pending(&engine));
    }
}

mod positive {
    use std::path::PathBuf;
    use std::sync::Arc;

    use fresher_core::{
        Action, ActionKind, AppId, CommandError, DangerLevel, FindingId, NodeKind, StateId, UninstallChoice,
    };

    use super::super::super::fixture::facts;
    use super::{
        BUNDLE, CACHES, CARRIER, EDITOR, HOME_BUNDLE, OLDER, Probe, World, confirm, copies, home, library, listed,
        on_page, planned, planned_copies, shown, sized, state, stopped_caches, twins, two_homes,
    };
    use crate::testing::{bytes, scan};

    #[test]
    fn a_part_removed_in_part_has_its_size_again_after_the_next_scan() {
        let engine = stopped_caches(two_homes());
        scan(&engine);
        let editor = AppId::new(StateId::new(2), 0);

        engine.prepare_uninstall(editor, UninstallChoice::KeepData).unwrap();

        assert_eq!(sized(&engine), (bytes(114), 114));
        assert_eq!(on_page(&engine, editor, CACHES), bytes(10));
    }

    #[test]
    fn keep_data_moves_the_bundle_caches_logs_saved_state_and_agents_together() {
        let engine = World::new().scanned();

        let view = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData).unwrap();

        let mut expected = vec![PathBuf::from(BUNDLE)];
        expected.extend(library(&[
            "Caches/com.example.Editor",
            "Logs/com.example.Editor",
            "Saved Application State/com.example.Editor.savedState",
            "LaunchAgents/com.example.Editor.plist",
        ]));
        assert_eq!(planned(&engine), expected);
        assert_eq!(view.groups.len(), 1);
        assert_eq!(view.groups[0].category.as_str(), "core.uninstall-keep-data");
        assert_eq!(view.groups[0].action, ActionKind::Remove);
        assert_eq!(view.summary.count, 1);
        assert_eq!(view.summary.sizes.logical.bytes(), 114);
        let item = &view.groups[0].items[0];
        assert_eq!(item.title.key().as_str(), "core.uninstall.title");
        assert_eq!(item.reason.key().as_str(), "core.uninstall.reason.keep-data");
        assert_eq!(item.path, Some(PathBuf::from(BUNDLE)));
    }

    #[test]
    fn everything_adds_settings_web_data_and_support() {
        let engine = World::new().scanned();

        let view = engine.prepare_uninstall(EDITOR, UninstallChoice::Everything).unwrap();

        let mut expected = vec![PathBuf::from(BUNDLE)];
        expected.extend(library(&[
            "Caches/com.example.Editor",
            "Logs/com.example.Editor",
            "Saved Application State/com.example.Editor.savedState",
            "LaunchAgents/com.example.Editor.plist",
            "HTTPStorages/com.example.Editor",
            "Preferences/com.example.Editor.plist",
            "Application Support/com.example.Editor",
            "Containers/com.example.Editor",
        ]));
        assert_eq!(planned(&engine), expected);
        assert_eq!(view.summary.sizes.logical.bytes(), 171);
        assert_eq!(view.groups[0].category.as_str(), "core.uninstall-everything");
    }

    #[test]
    fn an_app_with_no_part_is_one_path() {
        let engine = World { state: state(1, &[("/home", NodeKind::Folder, 0)]), ..World::new() }.scanned();

        engine.prepare_uninstall(EDITOR, UninstallChoice::Everything).unwrap();

        let pending = engine.shared.pending.lock().unwrap();
        let (plan, _) = pending.pending().unwrap();
        assert_eq!(plan.items()[0].action(), &Action::Remove(PathBuf::from(BUNDLE)));
    }

    #[test]
    fn the_finding_is_medium_for_keep_data_and_high_for_everything() {
        let engine = World::new().scanned();

        let keep = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData).unwrap();
        let everything = engine.prepare_uninstall(EDITOR, UninstallChoice::Everything).unwrap();

        assert_eq!(keep.summary.highest, DangerLevel::Medium);
        assert_eq!(everything.summary.highest, DangerLevel::High);
    }

    #[test]
    fn the_plan_s_roots_name_the_apps_folder() {
        let engine = World::new().scanned();

        engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData).unwrap();

        let pending = engine.shared.pending.lock().unwrap();
        let (plan, purpose) = pending.pending().unwrap();
        assert_eq!(plan.roots(), [PathBuf::from("~"), PathBuf::from("/Applications")]);
        assert!(matches!(purpose, crate::cleanup::Purpose::Uninstall { id: EDITOR, .. }));
    }

    #[test]
    fn the_finding_id_is_past_every_scan_id() {
        let engine = World { caches_finding: true, ..World::new() }.scanned();
        assert_eq!(shown(&engine), [FindingId::new(1)]);

        let view = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData).unwrap();
        let uninstall = view.groups[0].items[0].finding;
        scan(&engine);

        assert_eq!(uninstall, FindingId::new(2));
        let next = shown(&engine);
        assert_ne!(next, []);
        assert!(next.iter().all(|id| *id > uninstall));
    }

    #[test]
    fn an_uninstall_confirms_with_the_uninstall_context() {
        let probe = Arc::new(Probe::default());
        let engine = World { cleaner: Arc::clone(&probe) as _, ..World::new() }.scanned();
        let view = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData).unwrap();

        confirm(&engine, &view);

        assert_eq!(probe.answers(), [Ok(()), Ok(())]);
        let roots = probe.roots.lock().unwrap().clone();
        assert!(roots.iter().all(|roots| roots.contains(&PathBuf::from("/Applications"))));
    }

    #[test]
    fn every_finding_below_a_part_that_went_leaves_the_results() {
        let engine = World { caches_finding: true, ..World::new() }.scanned();
        let view = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData).unwrap();

        confirm(&engine, &view);

        assert_eq!(shown(&engine), []);
        let committed = engine.shared.results.lock().unwrap().committed().unwrap();
        assert!(committed.gone.contains(&PathBuf::from(BUNDLE)));
        assert!(committed.gone.contains(&PathBuf::from(CACHES)));
    }

    #[test]
    fn sixty_four_paths_are_one_item() {
        let names: Vec<String> =
            (0..59).map(|n| format!("/home/Library/LaunchAgents/com.example.Editor.agent{n:02}.plist")).collect();
        let more: Vec<(&str, NodeKind, u64)> = names.iter().map(|name| (name.as_str(), NodeKind::File, 1)).collect();
        let engine = World { state: home(&more), ..World::new() }.scanned();

        engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData).unwrap();

        assert_eq!(planned(&engine).len(), fresher_core::MAX_PARTS);
    }

    #[test]
    fn the_parts_that_went_of_a_partly_done_uninstall_leave() {
        let cleaner = fresher_testing::FakeCleaner::default().partly(FindingId::new(2), 1);
        let engine = World { caches_finding: true, cleaner: Arc::new(cleaner), ..World::new() }.scanned();
        let view = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData).unwrap();

        confirm(&engine, &view);

        assert_eq!(listed(&engine), Vec::<String>::new());
        assert_eq!(shown(&engine), [FindingId::new(1)]);
    }

    #[test]
    fn an_uninstalled_app_leaves_the_list() {
        let engine = World::new().scanned();
        let view = engine.prepare_uninstall(EDITOR, UninstallChoice::KeepData).unwrap();

        confirm(&engine, &view);

        assert_eq!(listed(&engine), Vec::<String>::new());
        assert_eq!(engine.app(EDITOR), Err(CommandError::UnknownApp { id: EDITOR }));
    }

    #[test]
    fn this_copy_moves_the_older_bundle_alone() {
        let engine = twins().scanned();

        let view = engine.prepare_uninstall(OLDER, UninstallChoice::KeepData).unwrap();

        let pending = engine.shared.pending.lock().unwrap();
        let (plan, _) = pending.pending().unwrap();
        assert_eq!(plan.items()[0].action(), &Action::Remove(PathBuf::from(HOME_BUNDLE)));
        assert_eq!(view.summary.sizes.logical.bytes(), 50);
    }

    #[test]
    fn the_carrier_s_everything_moves_both_bundles_and_the_shared_data_together() {
        let engine = twins().scanned();

        let view = engine.prepare_uninstall(CARRIER, UninstallChoice::Everything).unwrap();

        let mut expected = vec![PathBuf::from(BUNDLE), PathBuf::from(HOME_BUNDLE)];
        expected.extend(library(&[
            "Caches/com.example.Editor",
            "Logs/com.example.Editor",
            "Saved Application State/com.example.Editor.savedState",
            "LaunchAgents/com.example.Editor.plist",
            "HTTPStorages/com.example.Editor",
            "Preferences/com.example.Editor.plist",
            "Application Support/com.example.Editor",
            "Containers/com.example.Editor",
        ]));
        assert_eq!(planned(&engine), expected);
        assert_eq!(planned_copies(&engine), Some(vec![PathBuf::from(HOME_BUNDLE)]));
        assert_eq!(view.summary.count, 1);
        assert_eq!(view.summary.sizes.logical.bytes(), 221, "both bundles and the shared data");

        confirm(&engine, &view);

        assert_eq!(listed(&engine), Vec::<String>::new(), "both copies went");
    }

    #[test]
    fn the_carrier_s_keep_data_leaves_the_shared_data_and_the_other_copy() {
        let engine = twins().scanned();

        engine.prepare_uninstall(CARRIER, UninstallChoice::KeepData).unwrap();

        assert_eq!(planned(&engine), [PathBuf::from(BUNDLE)]);
        assert_eq!(planned_copies(&engine), Some(Vec::new()));
    }

    #[test]
    fn the_plan_s_roots_hold_both_apps_folders() {
        // The copy macOS opens in the user's apps folder, which the walked home holds; the other copy in
        // `/Applications`, which only the other copy brings.
        let engine = World { apps: copies(HOME_BUNDLE, BUNDLE, facts(50, None)), ..World::new() }.scanned();

        engine.prepare_uninstall(CARRIER, UninstallChoice::Everything).unwrap();

        let pending = engine.shared.pending.lock().unwrap();
        let (plan, _) = pending.pending().unwrap();
        assert_eq!(plan.roots(), [PathBuf::from("~"), PathBuf::from("/Applications")]);
    }

    #[test]
    fn the_bundle_app_management_guards_goes_first() {
        // The copy macOS opens is in the user's apps folder, which App Management does not guard; the other copy is in
        // `/Applications`, which it does: that one goes first, so a refusal of it ends the item before anything moved.
        let engine = World { apps: copies(HOME_BUNDLE, BUNDLE, facts(50, None)), ..World::new() }.scanned();

        let view = engine.prepare_uninstall(CARRIER, UninstallChoice::Everything).unwrap();

        assert_eq!(planned(&engine)[..2], [PathBuf::from(BUNDLE), PathBuf::from(HOME_BUNDLE)]);
        assert_eq!(planned_copies(&engine), Some(vec![PathBuf::from(BUNDLE)]));
        assert_eq!(view.summary.count, 1);
    }
}
