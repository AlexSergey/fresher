//! The module through `on_match` and `finish`, on a recording sink: the projects set by hand on the system's facts,
//! the matches built by hand, in a home at `/home`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use fresher_core::{
    Artifact, ByteSize, CancelToken, EntryFacts, EntryKind, LastChange, LeftOutItem, MarkerCheck, Match, Module as _,
    ModuleContext, ModuleError, NewFinding, Pattern, Project, ProjectKind, SettingsSchema, Sizes, StoredSettings,
    SystemFacts, SystemPorts, Timestamp,
};
use fresher_testing::{
    FakeClock, FakeCommandRunner, FakeInstallRecords, FakeInstalledApps, FakeKnownFolders, FakeRunningApps,
};

use crate::StaleProjectsModule;

const DAY: u64 = 24 * 60 * 60;
const NOW: u64 = 1_767_225_600;

/// A time `days` days before the scan.
fn ago(days: u64) -> Timestamp {
    Timestamp::from_secs(NOW - days * DAY)
}

/// Keeps everything the module reports, in order.
#[derive(Debug, Default, PartialEq, Eq)]
struct Recorded {
    findings: Vec<NewFinding>,
    left_out: Vec<LeftOutItem>,
    /// The categories with an item told as not judged, and the item.
    not_judged: Vec<(fresher_core::CategoryId, PathBuf)>,
    /// The categories told as known in part.
    in_part: Vec<fresher_core::CategoryId>,
}

impl Recorded {
    fn not_judged(&self) -> Vec<&str> {
        self.not_judged.iter().map(|(category, _)| category.as_str()).collect()
    }

    fn in_part(&self) -> Vec<&str> {
        self.in_part.iter().map(|category| category.as_str()).collect()
    }

    /// Each finding offered plainly, by identity.
    fn identities(&self) -> Vec<&str> {
        self.findings
            .iter()
            .filter(|finding| finding.hold().is_none())
            .map(|finding| finding.key().identity())
            .collect()
    }

    /// Each finding held back, by identity and reason; each is checked to be held for being recent, at High, with its
    /// time.
    fn held(&self) -> Vec<(&str, &str)> {
        self.findings
            .iter()
            .filter(|finding| finding.hold().is_some())
            .inspect(|finding| {
                assert_eq!(finding.hold(), Some(fresher_core::Hold::Recent));
                assert_eq!(finding.danger(), fresher_core::DangerLevel::High);
                assert!(finding.changed_after().is_some());
            })
            .map(|finding| (finding.key().identity(), finding.reason().key().as_str()))
            .collect()
    }

    /// Each left-out as its category, reason and logical bytes.
    fn left_out(&self) -> Vec<(&str, &str, u64)> {
        self.left_out
            .iter()
            .map(|item| (item.category.as_str(), item.reason.as_str(), item.sizes.logical.bytes()))
            .collect()
    }
}

impl fresher_core::FindingSink for Recorded {
    fn push(&mut self, finding: NewFinding) {
        self.findings.push(finding);
    }

    fn left_out(&mut self, left_out: LeftOutItem) {
        self.left_out.push(left_out);
    }

    fn not_judged(&mut self, category: fresher_core::CategoryId, path: &Path) {
        self.not_judged.push((category, path.to_path_buf()));
    }

    fn known_in_part(&mut self, category: fresher_core::CategoryId) {
        self.in_part.push(category);
    }
}

/// Records like `Recorded`, and cancels the scan on the first report.
struct CancelOnReport<'a> {
    recorded: &'a mut Recorded,
    cancel: &'a CancelToken,
}

impl fresher_core::FindingSink for CancelOnReport<'_> {
    fn push(&mut self, finding: NewFinding) {
        self.recorded.push(finding);
        self.cancel.cancel();
    }

    fn left_out(&mut self, left_out: LeftOutItem) {
        fresher_core::FindingSink::left_out(self.recorded, left_out);
        self.cancel.cancel();
    }
}

/// A folder under the home of `bytes` bytes, read in full, last changed `days` days ago.
fn folder(path: &str, bytes: u64, days: u64) -> Artifact {
    let size = ByteSize::new(bytes);
    Artifact {
        path: Path::new("/home").join(path),
        sizes: Sizes::complete(size, size),
        last_change: LastChange::Known(ago(days)),
        newest_file: None,
    }
}

/// A project at `root` under the home, of `kinds`, nothing in it changed for `days` days.
fn project(root: &str, kinds: &[ProjectKind], artifacts: Vec<Artifact>, caches: Vec<Artifact>, days: u64) -> Project {
    Project {
        root: Path::new("/home").join(root),
        kinds: kinds.to_vec(),
        artifacts,
        caches,
        tagged: Vec::new(),
        last_activity: LastChange::Known(ago(days)),
    }
}

/// The module's match of `folder`, as the walk gives it.
fn matched(folder: &Artifact) -> Match {
    Match {
        interest: 0,
        path: folder.path.clone(),
        kind: EntryKind::Folder,
        sizes: Sizes::ZERO,
        modified: None,
        changed: None,
        accessed: None,
        inside: None,
        siblings: Vec::new(),
        holds: Vec::new(),
        marker: None,
        facts: EntryFacts::REMOVABLE,
    }
}

/// The module's match of the file `name` held by `folder`, as the walk gives it: the folder's own path, from the
/// interest that looks for the file.
fn matched_inside(folder: &Artifact, name: &str) -> Match {
    Match { interest: interest(&Pattern::MarkerFile(name.to_owned())), ..matched(folder) }
}

/// The module's interest index of `pattern`.
fn interest(pattern: &Pattern) -> usize {
    let module = StaleProjectsModule::new().unwrap();
    module.interests().iter().position(|interest| interest.pattern() == pattern).unwrap()
}

/// The module's match of the `.git` folder at `path` under the home, as the walk gives it.
fn matched_git(path: &str) -> Match {
    Match { interest: interest(&Pattern::FolderName(".git".to_owned())), ..matched(&folder(path, 0, 0)) }
}

/// The module's match of the folder at `path` under the home holding a `.git` file (a worktree's or a submodule's).
fn matched_git_file(path: &str) -> Match {
    matched_inside(&folder(path, 0, 0), ".git")
}

/// `project` with `tagged` as the folders its walk found holding a `CACHEDIR.TAG`.
fn with_tagged(project: Project, tagged: Vec<Artifact>) -> Project {
    Project { tagged, ..project }
}

/// The module's match of the `CACHEDIR.TAG` held by `folder`, checked as `marker`.
fn matched_tag(folder: &Artifact, marker: MarkerCheck) -> Match {
    Match {
        interest: interest(&Pattern::MarkerFile("CACHEDIR.TAG".to_owned())),
        marker: Some(marker),
        ..matched(folder)
    }
}

/// Every artifact and cache of `projects`, matched.
fn every_folder(projects: &[Project]) -> Vec<Match> {
    projects.iter().flat_map(|project| project.artifacts.iter().chain(&project.caches)).map(matched).collect()
}

/// One scan: the projects the walk found (`None`: not known yet) and the stored days.
#[derive(Default)]
struct Scan {
    projects: Option<Vec<Project>>,
    days: Option<u32>,
}

impl Scan {
    fn of(projects: Vec<Project>) -> Self {
        Self { projects: Some(projects), ..Self::default() }
    }

    /// Hands `matches` to a new module in their order, then calls `finish`.
    fn run(&self, matches: &[Match]) -> Recorded {
        let (recorded, finished) = self.run_until(matches, false);
        finished.unwrap();
        recorded
    }

    /// As `run`; with `cancel_on_report`, the scan is cancelled when `finish` reports its first item.
    fn run_until(&self, matches: &[Match], cancel_on_report: bool) -> (Recorded, Result<(), ModuleError>) {
        let cancel = &CancelToken::new();
        let module = StaleProjectsModule::new().unwrap();
        let system = SystemFacts::new(&SystemPorts {
            known_folders: Arc::new(FakeKnownFolders::home_layout(Path::new("/home"))),
            apps: Arc::new(FakeInstalledApps::default()),
            running: Arc::new(FakeRunningApps::default()),
            installs: Arc::new(FakeInstallRecords::default()),
            files: Arc::new(fresher_testing::NoFiles),
        });
        let (clock, commands) = (FakeClock::at(NOW), FakeCommandRunner::default());
        let values = self
            .days
            .map(|days| ("stale-projects.unused-for-days".to_owned(), serde_json::json!(days)))
            .into_iter()
            .collect();
        let settings = SettingsSchema::new([module.descriptor()])
            .unwrap()
            .resolve(&StoredSettings { values })
            .module(module.descriptor().id());
        let context = || ModuleContext::new(&clock, &commands, &system, &settings, cancel).complete_walk();
        let mut out = Recorded::default();
        for found in matches {
            module.on_match(found, &context(), &mut out).unwrap();
        }
        if let Some(projects) = &self.projects {
            system.set_projects(projects.clone());
        }
        let finished = if cancel_on_report {
            module.finish(&context(), &mut CancelOnReport { recorded: &mut out, cancel })
        } else {
            module.finish(&context(), &mut out)
        };
        (out, finished)
    }
}

/// A stale monorepo `shop` with a package, a stale Rust project, an active Rust project with an old cache, an active
/// Node project.
fn home() -> Vec<Project> {
    vec![
        project("Code/shop", &[ProjectKind::Node], vec![folder("Code/shop/node_modules", 500, 400)], Vec::new(), 400),
        project(
            "Code/shop/packages/web",
            &[ProjectKind::Node],
            vec![folder("Code/shop/packages/web/node_modules", 300, 420)],
            Vec::new(),
            420,
        ),
        project(
            "Code/old-tool",
            &[ProjectKind::Rust],
            vec![folder("Code/old-tool/target", 900, 500)],
            vec![folder("Code/old-tool/target/debug/incremental", 400, 500)],
            500,
        ),
        project(
            "Code/fresher",
            &[ProjectKind::Rust],
            vec![folder("Code/fresher/target", 1000, 1)],
            vec![
                folder("Code/fresher/target/debug/incremental", 300, 10),
                folder("Code/fresher/target/llvm-cov-target", 200, 2),
            ],
            1,
        ),
        project("Code/web", &[ProjectKind::Node], vec![folder("Code/web/node_modules", 700, 5)], Vec::new(), 5),
    ]
}

mod negative {
    use fresher_core::{
        Artifact, ByteSize, Completeness, LastChange, MarkerCheck, ModuleError, ProjectKind, Sizes, Timestamp,
    };

    use super::{
        Recorded, Scan, ago, every_folder, folder, home, matched_git, matched_git_file, matched_inside, matched_tag,
        project, with_tagged,
    };

    #[test]
    fn an_environment_without_its_file_is_told_as_not_judged_only_when_not_read_in_full() {
        let read = folder("Code/tool/.venv", 700, 400);
        let unread = Artifact { last_change: LastChange::AtLeast(ago(400)), ..read.clone() };
        let run = |found: Artifact| {
            let tool = project("Code/tool", &[ProjectKind::Python], vec![found.clone()], Vec::new(), 400);
            Scan::of(vec![tool]).run(&[super::matched(&found)])
        };

        assert_eq!(run(read), Recorded::default());
        let recorded = run(unread);

        assert_eq!((recorded.findings.len(), recorded.left_out.len()), (0, 0));
        assert_eq!(recorded.not_judged(), ["stale-projects.python-environments"]);
        assert!(recorded.not_judged[0].1.ends_with("Code/tool/.venv"));
    }

    #[test]
    fn a_target_less_its_offered_caches_is_told_as_known_in_part() {
        let target = folder("Code/fresher/target", 1000, 400);
        let cache = folder("Code/fresher/target/debug/incremental", 300, 400);
        let mut unread = project("Code/fresher", &[ProjectKind::Rust], vec![target], vec![cache], 400);
        unread.last_activity = LastChange::Unknown;
        let projects = vec![unread];

        let recorded = Scan::of(projects.clone()).run(&every_folder(&projects));

        assert_eq!(recorded.identities(), ["rust-build-cache/Code/fresher/target/debug/incremental"]);
        assert_eq!(recorded.left_out(), [("stale-projects.build-output", "stale-projects.left-out.unread", 700)]);
        assert_eq!((recorded.in_part(), recorded.not_judged()), (vec!["stale-projects.build-output"], vec![]));
    }

    #[test]
    fn a_venv_without_pyvenv_cfg_is_not_claimed() {
        let py = project("Code/py", &[ProjectKind::Python], vec![folder("Code/py/.venv", 800, 900)], Vec::new(), 900);
        let matches = every_folder(std::slice::from_ref(&py));
        assert_eq!(matches.len(), 1);

        let recorded = Scan::of(vec![py]).run(&matches);

        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn a_pyvenv_cfg_outside_a_row_s_folder_claims_nothing() {
        let py = project(
            "Code/py",
            &[ProjectKind::Python],
            vec![folder("Code/py/.venv", 800, 900), folder("Code/py/venv", 700, 900)],
            Vec::new(),
            900,
        );
        let elsewhere = folder("Code/other/.venv", 600, 900);
        let unnamed = folder("Code/py/env", 500, 900);
        let mut matches = every_folder(std::slice::from_ref(&py));
        matches.push(matched_inside(&elsewhere, "pyvenv.cfg"));
        matches.push(matched_inside(&unnamed, "pyvenv.cfg"));

        let recorded = Scan::of(vec![py]).run(&matches);

        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn a_pyvenv_cfg_without_the_folder_matched_by_name_claims_nothing() {
        let py = project("Code/py", &[ProjectKind::Python], vec![folder("Code/py/.venv", 800, 900)], Vec::new(), 900);
        let matches = [matched_inside(&py.artifacts[0], "pyvenv.cfg")];

        let recorded = Scan::of(vec![py]).run(&matches);

        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn a_cmake_build_without_cmake_cache_is_not_claimed() {
        let native = project(
            "Code/native",
            &[ProjectKind::CMake],
            vec![folder("Code/native/build", 800, 900), folder("Code/native/cmake-build-debug", 700, 900)],
            Vec::new(),
            900,
        );
        let matches = every_folder(std::slice::from_ref(&native));
        assert_eq!(matches.len(), 2);

        let recorded = Scan::of(vec![native]).run(&matches);

        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn a_vendor_beside_composer_json_alone_is_not_claimed() {
        // `composer.json` makes no project; a Node project beside it does not own the `vendor`.
        let site =
            project("Code/site", &[ProjectKind::Node], vec![folder("Code/site/vendor", 800, 900)], Vec::new(), 900);
        let matches = every_folder(std::slice::from_ref(&site));

        let none_known = Scan::of(Vec::new()).run(&matches);
        let node_only = Scan::of(vec![site]).run(&matches);

        assert_eq!(none_known, Recorded::default());
        assert_eq!(node_only, Recorded::default());
    }

    #[test]
    fn a_vendor_beside_composer_lock_without_autoload_php_is_not_claimed() {
        let site =
            project("Code/site", &[ProjectKind::Php], vec![folder("Code/site/vendor", 800, 900)], Vec::new(), 900);
        let matches = every_folder(std::slice::from_ref(&site));

        let recorded = Scan::of(vec![site]).run(&matches);

        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn a_folder_two_kinds_name_is_not_claimed_unless_every_kind_s_file_is_inside() {
        // `build` is Dart's with nothing inside required and CMake's with `CMakeCache.txt`: both must hold.
        let app = project(
            "Code/app",
            &[ProjectKind::Dart, ProjectKind::CMake],
            vec![folder("Code/app/build", 800, 900)],
            Vec::new(),
            900,
        );
        let matches = every_folder(std::slice::from_ref(&app));

        let recorded = Scan::of(vec![app]).run(&matches);

        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn an_artifact_holding_a_git_repository_is_not_claimed() {
        let api = project("Code/api", &[ProjectKind::DotNet], vec![folder("Code/api/bin", 800, 900)], Vec::new(), 900);
        let site =
            project("Code/site", &[ProjectKind::Php], vec![folder("Code/site/vendor", 700, 900)], Vec::new(), 900);
        let app =
            project("Code/app", &[ProjectKind::Node], vec![folder("Code/app/node_modules", 600, 900)], Vec::new(), 900);
        let mut matches = every_folder(&[api.clone(), site.clone(), app.clone()]);
        matches.push(matched_inside(&site.artifacts[0], "autoload.php"));
        matches.push(matched_git("Code/api/bin/tool/.git"));
        matches.push(matched_git("Code/site/vendor/x/.git"));
        matches.push(matched_git_file("Code/app/node_modules/linked"));

        let recorded = Scan::of(vec![api, site, app]).run(&matches);

        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn a_rust_cache_holding_a_git_repository_is_not_claimed() {
        let fresher: Vec<_> = home().into_iter().filter(|project| project.root.ends_with("fresher")).collect();
        let mut matches = every_folder(&fresher);
        matches.push(matched_git("Code/fresher/target/debug/incremental/x/.git"));
        matches.push(matched_git_file("Code/fresher/target/llvm-cov-target"));

        let recorded = Scan::of(fresher).run(&matches);

        // Its `target` holds the repository too, so nothing of it is claimed.
        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn a_tagged_folder_holding_a_git_repository_is_not_claimed() {
        let cache = folder("Code/web/.cache", 400, 900);
        let web =
            with_tagged(project("Code/web", &[ProjectKind::Node], Vec::new(), Vec::new(), 900), vec![cache.clone()]);
        let matches = [matched_tag(&cache, MarkerCheck::Valid), matched_git("Code/web/.cache/repo/.git")];

        let recorded = Scan::of(vec![web]).run(&matches);

        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn a_tagged_cache_inside_framework_output_is_never_claimed() {
        let tagged: Vec<_> = [".angular/cache", ".nx/cache", ".next/cache", "apps/site/.next/cache/webpack"]
            .into_iter()
            .map(|path| folder(&format!("Code/web/{path}"), 400, 900))
            .collect();
        let matches: Vec<_> = tagged.iter().map(|folder| matched_tag(folder, MarkerCheck::Valid)).collect();
        let web = with_tagged(project("Code/web", &[ProjectKind::Node], Vec::new(), Vec::new(), 900), tagged);

        let recorded = Scan::of(vec![web]).run(&matches);

        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn a_bin_or_obj_of_a_project_not_known_as_dotnet_is_not_claimed() {
        let app = project(
            "Code/app",
            &[ProjectKind::Node, ProjectKind::Python],
            vec![folder("Code/app/bin", 800, 900), folder("Code/app/obj", 700, 900)],
            Vec::new(),
            900,
        );
        let matches = every_folder(std::slice::from_ref(&app));

        let recorded = Scan::of(vec![app]).run(&matches);

        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn a_deps_or_build_of_a_project_without_its_kind_s_marker_is_not_claimed() {
        let tool = project(
            "Code/tool",
            &[ProjectKind::Rust, ProjectKind::Node],
            vec![folder("Code/tool/deps", 800, 900), folder("Code/tool/_build", 700, 900)],
            Vec::new(),
            900,
        );
        let matches = every_folder(std::slice::from_ref(&tool));

        let recorded = Scan::of(vec![tool]).run(&matches);

        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn nothing_is_claimed_before_the_projects_are_known() {
        let recorded = Scan::default().run(&every_folder(&home()));

        assert_eq!((recorded.findings.len(), recorded.left_out.len()), (0, 0));
        assert_eq!((recorded.in_part().len(), recorded.not_judged().len()), (5, 0), "no category is known");
    }

    #[test]
    fn framework_output_is_never_claimed() {
        let web = project(
            "Code/site",
            &[ProjectKind::Node],
            vec![folder("Code/site/dist", 800, 900), folder("Code/site/.next", 600, 900)],
            Vec::new(),
            900,
        );
        let matches = every_folder(std::slice::from_ref(&web));
        assert_eq!(matches.len(), 2);

        let recorded = Scan::of(vec![web]).run(&matches);

        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn an_invalid_tag_claims_nothing() {
        let cache = folder("Code/web/tools/.cache", 400, 900);
        let web =
            with_tagged(project("Code/web", &[ProjectKind::Node], Vec::new(), Vec::new(), 900), vec![cache.clone()]);

        let recorded = Scan::of(vec![web]).run(&[matched_tag(&cache, MarkerCheck::Invalid)]);

        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn a_tagged_dist_or_turbo_is_never_claimed() {
        let tagged: Vec<_> = ["dist", ".next", ".nuxt", ".turbo", ".parcel-cache"]
            .into_iter()
            .map(|name| folder(&format!("Code/web/{name}"), 400, 900))
            .collect();
        let matches: Vec<_> = tagged.iter().map(|folder| matched_tag(folder, MarkerCheck::Valid)).collect();
        let web = with_tagged(project("Code/web", &[ProjectKind::Node], Vec::new(), Vec::new(), 900), tagged);

        let recorded = Scan::of(vec![web]).run(&matches);

        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn a_tagged_folder_holding_a_project_is_not_claimed() {
        let tools = folder("Code/web/tools", 400, 900);
        let web =
            with_tagged(project("Code/web", &[ProjectKind::Node], Vec::new(), Vec::new(), 900), vec![tools.clone()]);
        let inner = project("Code/web/tools/inner", &[ProjectKind::Node], Vec::new(), Vec::new(), 900);

        let recorded = Scan::of(vec![web, inner]).run(&[matched_tag(&tools, MarkerCheck::Valid)]);

        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn an_active_project_s_tagged_folder_is_held_back_not_offered() {
        let cache = folder("Code/web/.cache", 400, 1);
        let web =
            with_tagged(project("Code/web", &[ProjectKind::Node], Vec::new(), Vec::new(), 1), vec![cache.clone()]);

        let recorded = Scan::of(vec![web]).run(&[matched_tag(&cache, MarkerCheck::Valid)]);

        assert_eq!(recorded.identities(), Vec::<&str>::new());
        assert_eq!(recorded.held(), [("tool-caches/Code/web/.cache", "stale-projects.left-out.recent")]);
        assert_eq!(recorded.left_out, []);
    }

    #[test]
    fn a_recent_item_that_fails_a_later_row_gets_that_rows_reason() {
        let read_in_part = Artifact {
            sizes: Sizes {
                completeness: Completeness::Partial,
                ..Sizes::complete(ByteSize::new(700), ByteSize::new(700))
            },
            ..folder("Code/web/node_modules", 700, 400)
        };
        let undated_cache = Artifact {
            last_change: LastChange::AtLeast(ago(2)),
            ..folder("Code/app/target/debug/incremental", 300, 2)
        };
        let web = project("Code/web", &[ProjectKind::Node], vec![read_in_part], Vec::new(), 1);
        let app = project("Code/app", &[ProjectKind::Rust], Vec::new(), vec![undated_cache], 1);
        let mut unread =
            project("Code/old", &[ProjectKind::Node], vec![folder("Code/old/node_modules", 500, 400)], Vec::new(), 1);
        unread.last_activity = LastChange::AtLeast(ago(1));
        let projects = vec![web, app, unread];

        let recorded = Scan::of(projects.clone()).run(&every_folder(&projects));

        assert_eq!(recorded.findings, []);
        assert_eq!(
            recorded.left_out(),
            [
                ("stale-projects.rust-build-cache", "stale-projects.left-out.unread", 300),
                ("stale-projects.dependencies", "stale-projects.left-out.unread", 500),
                ("stale-projects.dependencies", "stale-projects.left-out.unread", 700),
            ]
        );
    }

    #[test]
    fn a_recent_item_of_unknown_time_stays_left_out() {
        let future = Timestamp::from_secs(super::NOW + super::DAY);
        let mut web =
            project("Code/web", &[ProjectKind::Node], vec![folder("Code/web/node_modules", 700, 400)], Vec::new(), 400);
        web.last_activity = LastChange::Known(future);
        let cache =
            Artifact { last_change: LastChange::Known(future), ..folder("Code/app/target/debug/incremental", 300, 2) };
        let app = project("Code/app", &[ProjectKind::Rust], Vec::new(), vec![cache], 400);
        let projects = vec![web, app];

        let recorded = Scan::of(projects.clone()).run(&every_folder(&projects));

        assert_eq!(recorded.findings, []);
        assert_eq!(
            recorded.left_out(),
            [
                ("stale-projects.rust-build-cache", "stale-projects.left-out.cache-recent", 300),
                ("stale-projects.dependencies", "stale-projects.left-out.recent", 700),
            ]
        );
    }

    #[test]
    fn an_unread_project_s_tagged_folder_is_left_out_unread() {
        let cache = folder("Code/web/.cache", 400, 900);
        let mut web =
            with_tagged(project("Code/web", &[ProjectKind::Node], Vec::new(), Vec::new(), 900), vec![cache.clone()]);
        web.last_activity = LastChange::Unknown;

        let recorded = Scan::of(vec![web]).run(&[matched_tag(&cache, MarkerCheck::Valid)]);

        assert_eq!(recorded.findings, []);
        assert_eq!(recorded.left_out(), [("stale-projects.tool-caches", "stale-projects.left-out.unread", 400)]);
    }

    #[test]
    fn a_folder_the_module_did_not_match_is_not_claimed() {
        let recorded = Scan::of(home()).run(&[]);

        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn the_offered_target_s_caches_are_not_offered_again() {
        let projects = home();
        let tool: Vec<_> = projects.into_iter().filter(|project| project.root.ends_with("old-tool")).collect();

        let recorded = Scan::of(tool.clone()).run(&every_folder(&tool));

        assert_eq!(recorded.identities(), ["build-output/Code/old-tool/target"]);
        assert_eq!(recorded.left_out, []);
    }

    #[test]
    fn a_commit_in_a_nested_repository_holds_the_whole_group_back() {
        let mut projects: Vec<_> =
            home().into_iter().filter(|project| project.root.starts_with("/home/Code/shop")).collect();
        projects[1].last_activity = LastChange::Known(ago(3));

        let recorded = Scan::of(projects.clone()).run(&every_folder(&projects));

        assert_eq!(recorded.identities(), Vec::<&str>::new());
        assert_eq!(
            recorded.held(),
            [
                ("dependencies/Code/shop/node_modules", "stale-projects.left-out.recent"),
                ("dependencies/Code/shop/packages/web/node_modules", "stale-projects.left-out.recent"),
            ]
        );
        let bound: Vec<_> = recorded.findings.iter().map(fresher_core::NewFinding::changed_after).collect();
        assert_eq!(bound, [Some(ago(3)); 2], "held by the group's newest change");
        assert_eq!(recorded.left_out, []);
    }

    #[test]
    fn a_cancelled_scan_stops_between_groups() {
        let projects = home();

        let (recorded, finished) = Scan::of(projects.clone()).run_until(&every_folder(&projects), true);

        assert_eq!(finished, Err(ModuleError::Cancelled));
        assert_eq!(recorded.identities(), ["rust-build-cache/Code/fresher/target/debug/incremental"]);
        assert_eq!(
            recorded.held(),
            [
                ("build-output/Code/fresher/target", "stale-projects.left-out.recent"),
                ("rust-build-cache/Code/fresher/target/llvm-cov-target", "stale-projects.left-out.cache-recent"),
            ]
        );
        assert_eq!(recorded.left_out, []);
    }

    #[test]
    fn an_artifact_not_right_inside_its_project_is_not_claimed() {
        let site = project(
            "Code/site",
            &[ProjectKind::Node],
            vec![folder("Code/site/sub/node_modules", 800, 900)],
            Vec::new(),
            900,
        );
        let matches = every_folder(std::slice::from_ref(&site));

        let recorded = Scan::of(vec![site]).run(&matches);

        assert_eq!(recorded, Recorded::default());
    }
}

mod positive {
    use fresher_core::{
        ByteSize, CategoryDescriptor, CategoryId, DangerLevel, Hold, MarkerCheck, ModuleId, NewFinding, ProjectKind,
        Removal, Sizes, Subject, Text, TextArg, TextKey,
    };

    use super::{
        Scan, ago, every_folder, folder, home, matched, matched_git, matched_inside, matched_tag, project, with_tagged,
    };

    #[test]
    fn only_the_categories_filled_by_status_say_so() {
        use fresher_core::Module as _;
        let module = crate::StaleProjectsModule::new().unwrap();

        let marked: Vec<&str> = module
            .descriptor()
            .categories()
            .iter()
            .filter(|category| category.by_status())
            .map(|category| category.id().as_str())
            .collect();

        assert_eq!(marked, ["stale-projects.rust-build-cache"]);
    }

    #[test]
    fn a_recent_item_is_held_at_high() {
        let web =
            project("Code/web", &[ProjectKind::Node], vec![folder("Code/web/node_modules", 700, 30)], Vec::new(), 5);

        let recorded = Scan::of(vec![web.clone()]).run(&every_folder(&[web]));

        let path = std::path::PathBuf::from("/home/Code/web/node_modules");
        let category = CategoryDescriptor::new(
            CategoryId::new(ModuleId::new("stale-projects").unwrap(), "stale-projects.dependencies").unwrap(),
            DangerLevel::Low,
        );
        let title = Text::new(TextKey::new("stale-projects.title").unwrap())
            .with("project", TextArg::Text("web".into()))
            .with("folder", TextArg::Text("node_modules".into()));
        let reason = Text::new(TextKey::new("stale-projects.left-out.recent").unwrap());
        let bytes = ByteSize::new(700);
        let expected = NewFinding::new(
            &category,
            "dependencies/Code/web/node_modules",
            Subject::Path(path.clone()),
            Sizes::complete(bytes, bytes),
            title,
            reason,
            Removal::MoveToTrash(path),
        )
        .held(Hold::Recent, ago(5));
        assert_eq!(recorded.findings, [expected]);
        assert_eq!(recorded.findings[0].danger(), DangerLevel::High);
        assert_eq!(recorded.findings[0].changed_after(), Some(ago(5)));
        assert_eq!(recorded.left_out, []);
    }

    #[test]
    fn a_stale_project_s_tagged_folder_is_offered_at_safe_with_the_tagged_reason() {
        let cache = folder("Code/web/tools/.cache", 400, 900);
        let web =
            with_tagged(project("Code/web", &[ProjectKind::Node], Vec::new(), Vec::new(), 900), vec![cache.clone()]);

        let recorded = Scan::of(vec![web]).run(&[matched_tag(&cache, MarkerCheck::Valid)]);

        assert_eq!(recorded.identities(), ["tool-caches/Code/web/tools/.cache"]);
        let finding = &recorded.findings[0];
        assert_eq!(finding.danger(), DangerLevel::Safe);
        assert_eq!(finding.category().as_str(), "stale-projects.tool-caches");
        assert_eq!(finding.reason().key().as_str(), "stale-projects.reason.tagged");
        assert_eq!(finding.reason().args()["date"], TextArg::Date(ago(900)));
        assert!(!finding.reason().args().contains_key("command"));
        assert_eq!(finding.title().args()["project"], TextArg::Text("web".into()));
        assert_eq!(finding.title().args()["folder"], TextArg::Text("tools/.cache".into()));
        assert_eq!(finding.removal(), &Removal::MoveToTrash("/home/Code/web/tools/.cache".into()));
    }

    #[test]
    fn a_tagged_artifact_is_decided_once_by_its_row() {
        let target = folder("Code/old-tool/target", 900, 500);
        let tool = with_tagged(
            project("Code/old-tool", &[ProjectKind::Rust], vec![target.clone()], Vec::new(), 500),
            vec![target.clone()],
        );
        let matches = [matched(&target), matched_tag(&target, MarkerCheck::Valid)];

        let recorded = Scan::of(vec![tool]).run(&matches);

        assert_eq!(recorded.identities(), ["build-output/Code/old-tool/target"]);
        assert_eq!(recorded.left_out, []);
    }

    #[test]
    fn each_new_row_of_a_stale_project_is_offered_in_its_category() {
        let stale = |root: &str, kind: ProjectKind, folders: &[&str]| {
            let artifacts = folders.iter().map(|name| folder(&format!("{root}/{name}"), 100, 900)).collect();
            project(root, &[kind], artifacts, Vec::new(), 900)
        };
        let projects = vec![
            stale("Code/android", ProjectKind::Gradle, &[".cxx"]),
            stale("Code/py", ProjectKind::Python, &[".pytest_cache", ".mypy_cache", ".ruff_cache", ".tox", ".nox"]),
            stale("Code/api", ProjectKind::DotNet, &["obj", "bin"]),
            stale("Code/site", ProjectKind::Php, &["vendor"]),
            stale("Code/chat", ProjectKind::Elixir, &["_build", "deps"]),
            stale("Code/hs", ProjectKind::Haskell, &["dist-newstyle", ".stack-work"]),
            stale(
                "Code/native",
                ProjectKind::CMake,
                &[
                    "build",
                    "cmake-build-debug",
                    "cmake-build-release",
                    "cmake-build-relwithdebinfo",
                    "cmake-build-minsizerel",
                ],
            ),
            stale("Code/zap", ProjectKind::Zig, &[".zig-cache", "zig-out"]),
        ];
        let mut matches = every_folder(&projects);
        for cmake in &projects[6].artifacts {
            matches.push(matched_inside(cmake, "CMakeCache.txt"));
        }
        matches.push(matched_inside(&projects[3].artifacts[0], "autoload.php"));

        let recorded = Scan::of(projects).run(&matches);

        let mut offered: Vec<(&str, &str, &TextArg)> = recorded
            .findings
            .iter()
            .map(|finding| {
                (finding.key().identity(), finding.reason().key().as_str(), &finding.reason().args()["command"])
            })
            .collect();
        offered.sort_by_key(|(identity, _, _)| *identity);
        let text = |command: &str| TextArg::Text(command.into());
        let build = "stale-projects.reason.build-output";
        let packages = "stale-projects.reason.dependencies";
        let cache = "stale-projects.reason.tool-caches";
        let expected = [
            ("build-output/Code/android/.cxx", build, text("gradle build")),
            ("build-output/Code/api/bin", build, text("dotnet build")),
            ("build-output/Code/api/obj", build, text("dotnet build")),
            ("build-output/Code/chat/_build", build, text("mix compile")),
            ("build-output/Code/hs/.stack-work", build, text("stack build")),
            ("build-output/Code/hs/dist-newstyle", build, text("cabal build")),
            ("build-output/Code/native/build", build, text("cmake -B build")),
            ("build-output/Code/native/cmake-build-debug", build, text("cmake -B cmake-build-debug")),
            ("build-output/Code/native/cmake-build-minsizerel", build, text("cmake -B cmake-build-minsizerel")),
            ("build-output/Code/native/cmake-build-release", build, text("cmake -B cmake-build-release")),
            ("build-output/Code/native/cmake-build-relwithdebinfo", build, text("cmake -B cmake-build-relwithdebinfo")),
            ("build-output/Code/zap/zig-out", build, text("zig build")),
            ("dependencies/Code/chat/deps", packages, text("mix deps.get")),
            ("dependencies/Code/py/.nox", packages, text("nox")),
            ("dependencies/Code/py/.tox", packages, text("tox")),
            ("dependencies/Code/site/vendor", packages, text("composer install")),
            ("tool-caches/Code/py/.mypy_cache", cache, text("mypy")),
            ("tool-caches/Code/py/.pytest_cache", cache, text("pytest")),
            ("tool-caches/Code/py/.ruff_cache", cache, text("ruff")),
            ("tool-caches/Code/zap/.zig-cache", cache, text("zig")),
        ];
        let expected: Vec<(&str, &str, &TextArg)> = expected.iter().map(|(a, b, c)| (*a, *b, c)).collect();
        assert_eq!(offered, expected);
        assert_eq!(recorded.left_out, []);
    }

    #[test]
    fn a_cmake_build_holding_cmake_cache_is_offered() {
        let native =
            project("Code/native", &[ProjectKind::CMake], vec![folder("Code/native/build", 800, 900)], Vec::new(), 900);
        let mut matches = every_folder(std::slice::from_ref(&native));
        matches.push(matched_inside(&native.artifacts[0], "CMakeCache.txt"));

        let recorded = Scan::of(vec![native]).run(&matches);

        assert_eq!(recorded.identities(), ["build-output/Code/native/build"]);
        assert_eq!(recorded.findings[0].danger(), DangerLevel::Low);
        assert_eq!(recorded.findings[0].reason().args()["command"], TextArg::Text("cmake -B build".into()));
    }

    #[test]
    fn a_folder_two_kinds_name_is_claimed_when_every_kind_s_file_is_inside() {
        let app = project(
            "Code/app",
            &[ProjectKind::Dart, ProjectKind::CMake],
            vec![folder("Code/app/build", 800, 900)],
            Vec::new(),
            900,
        );
        let mut matches = every_folder(std::slice::from_ref(&app));
        matches.push(matched_inside(&app.artifacts[0], "CMakeCache.txt"));

        let recorded = Scan::of(vec![app]).run(&matches);

        assert_eq!(recorded.identities(), ["build-output/Code/app/build"]);
    }

    #[test]
    fn a_git_repository_beside_an_artifact_or_in_another_project_claims_nothing_away() {
        let site =
            project("Code/site", &[ProjectKind::Php], vec![folder("Code/site/vendor", 700, 900)], Vec::new(), 900);
        let mut matches = every_folder(std::slice::from_ref(&site));
        matches.push(matched_inside(&site.artifacts[0], "autoload.php"));
        matches.push(matched_git("Code/site/.git"));
        matches.push(matched_git("Code/site/vendor-old/.git"));
        matches.push(matched_git("Code/other/vendor/x/.git"));

        let recorded = Scan::of(vec![site]).run(&matches);

        assert_eq!(recorded.identities(), ["dependencies/Code/site/vendor"]);
    }

    #[test]
    fn a_tool_cache_is_offered_at_safe() {
        let py = project(
            "Code/py",
            &[ProjectKind::Python],
            vec![folder("Code/py/.pytest_cache", 800, 900)],
            Vec::new(),
            900,
        );
        let matches = every_folder(std::slice::from_ref(&py));

        let recorded = Scan::of(vec![py]).run(&matches);

        assert_eq!(recorded.identities(), ["tool-caches/Code/py/.pytest_cache"]);
        let finding = &recorded.findings[0];
        assert_eq!(finding.danger(), DangerLevel::Safe);
        assert_eq!(finding.category().as_str(), "stale-projects.tool-caches");
        assert_eq!(finding.reason().key().as_str(), "stale-projects.reason.tool-caches");
        assert_eq!(finding.reason().args()["date"], TextArg::Date(ago(900)));
        assert_eq!(finding.reason().args()["command"], TextArg::Text("pytest".into()));
    }

    #[test]
    fn a_stale_project_s_venv_holding_pyvenv_cfg_is_offered_at_medium() {
        let py = project("Code/py", &[ProjectKind::Python], vec![folder("Code/py/.venv", 800, 900)], Vec::new(), 900);
        let mut matches = every_folder(std::slice::from_ref(&py));
        matches.push(matched_inside(&py.artifacts[0], "pyvenv.cfg"));

        let recorded = Scan::of(vec![py]).run(&matches);

        assert_eq!(recorded.identities(), ["python-environments/Code/py/.venv"]);
        assert_eq!(recorded.findings[0].reason().args()["command"], TextArg::Text("python3 -m venv .venv".into()));
        assert_eq!(recorded.left_out, []);
    }

    #[test]
    fn a_stale_monorepo_offers_every_package_under_its_name() {
        let projects: Vec<_> =
            home().into_iter().filter(|project| project.root.starts_with("/home/Code/shop")).collect();

        let recorded = Scan::of(projects.clone()).run(&every_folder(&projects));

        assert_eq!(
            recorded.identities(),
            ["dependencies/Code/shop/node_modules", "dependencies/Code/shop/packages/web/node_modules"]
        );
        let titles: Vec<(&TextArg, &TextArg)> = recorded
            .findings
            .iter()
            .map(|finding| (&finding.title().args()["project"], &finding.title().args()["folder"]))
            .collect();
        assert_eq!(
            titles,
            [
                (&TextArg::Text("shop".into()), &TextArg::Text("node_modules".into())),
                (&TextArg::Text("shop".into()), &TextArg::Text("packages/web/node_modules".into())),
            ]
        );
        for finding in &recorded.findings {
            assert_eq!(finding.reason().key().as_str(), "stale-projects.reason.dependencies");
            assert_eq!(finding.reason().args()["date"], TextArg::Date(ago(400)));
            assert_eq!(finding.reason().args()["command"], TextArg::Text("npm install".into()));
        }
        let path = std::path::PathBuf::from("/home/Code/shop/node_modules");
        assert_eq!(recorded.findings[0].removal(), &Removal::MoveToTrash(path));
        assert_eq!(recorded.left_out, []);
    }

    #[test]
    fn an_active_rust_project_offers_its_old_cache_and_holds_the_rest_back() {
        let projects: Vec<_> = home().into_iter().filter(|project| project.root.ends_with("fresher")).collect();

        let recorded = Scan::of(projects.clone()).run(&every_folder(&projects));

        assert_eq!(recorded.identities(), ["rust-build-cache/Code/fresher/target/debug/incremental"]);
        let reason = recorded.findings[1].reason();
        assert_eq!(reason.key().as_str(), "stale-projects.reason.rust-build-cache");
        assert_eq!(reason.args()["days"], TextArg::Count(7));
        assert_eq!(reason.args()["command"], TextArg::Text("cargo build".into()));
        assert_eq!(recorded.findings[1].title().args()["folder"], TextArg::Text("target/debug/incremental".into()));
        assert_eq!(
            recorded.held(),
            [
                ("build-output/Code/fresher/target", "stale-projects.left-out.recent"),
                ("rust-build-cache/Code/fresher/target/llvm-cov-target", "stale-projects.left-out.cache-recent"),
            ]
        );
        let target = recorded.findings[0].sizes().logical.bytes();
        assert_eq!(target, 1000, "a held target is told whole: picked, all of it goes");
        assert_eq!(recorded.left_out, []);
    }

    #[test]
    fn the_matches_in_two_orders_give_the_same_answers() {
        let projects = home();
        let mut reversed = every_folder(&projects);
        reversed.reverse();

        let forward = Scan::of(projects.clone()).run(&every_folder(&projects));

        assert_eq!(forward, Scan::of(projects).run(&reversed));
        assert_eq!((forward.identities().len(), forward.held().len()), (4, 3));
    }

    #[test]
    fn the_setting_moves_the_days() {
        let app =
            project("Code/app", &[ProjectKind::Node], vec![folder("Code/app/node_modules", 500, 300)], Vec::new(), 300);
        let matches = every_folder(std::slice::from_ref(&app));

        let by_default = Scan::of(vec![app.clone()]).run(&matches);
        let shorter = Scan { days: Some(200), ..Scan::of(vec![app]) }.run(&matches);

        assert_eq!(by_default.identities(), Vec::<&str>::new());
        assert_eq!(by_default.held(), [("dependencies/Code/app/node_modules", "stale-projects.left-out.recent")]);
        assert_eq!(by_default.left_out, []);
        assert_eq!(shorter.identities(), ["dependencies/Code/app/node_modules"]);
        assert_eq!(shorter.left_out, []);
    }
}
