//! The `stale-projects` module: what developers' projects leave behind once nobody works in them.
//!
//! It offers the installed packages (`node_modules`, `vendor`, `deps`, `.tox`, `.nox`), the build output (`target`,
//! `build`, `.gradle`, `.cxx`, `.build`, `.dart_tool`, `obj`, `bin`, `_build`, `dist-newstyle`, `.stack-work`,
//! `cmake-build-*`, `zig-out`) and the Python environments (`.venv`, `venv`) of Node, Rust, Gradle, Maven, Python,
//! Swift package, Dart, .NET, PHP, Elixir, Haskell, `CMake`, Zig and Terraform projects nothing in which changed for a
//! long time;
//! their tool caches (`.pytest_cache`, `.mypy_cache`, `.ruff_cache`, `.zig-cache` and a folder named like a cache that
//! a tool tagged with `CACHEDIR.TAG`); and Rust's build cache, which only makes the next build faster. It never offers
//! source, the project folder, `.git`, a folder holding a `.git`, or framework output (`dist`, `.next` and the like,
//! and anything inside it), never runs a tool (not git, cargo or npm), never claims a folder whole, and never looks at
//! a project in `~/Library`, the apps folders, an app bundle, a hidden folder of the home or the home itself.

#![forbid(unsafe_code)]

mod categories;
mod decide;
mod gathered;
mod place;
mod report;
mod table;

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::Path;

use fresher_core::{
    Artifact, CategoryDescriptor, CategoryIcon, CategoryId, Claim, DaySetting, DescriptorError, FindingSink, IdError,
    Interest, InterestError, Locales, Match, Module, ModuleContext, ModuleDescriptor, ModuleError, ModuleGroup,
    ModuleId, Pattern, Project, ProjectKind, STALE_PROJECTS_MODULE, STALE_PROJECTS_UNUSED_FOR, SettingError, Sizes,
    TextKeyError, Timestamp,
};

use crate::categories::Category;
use crate::decide::{Scan, Verdict};
use crate::gathered::{Gathered, Look, Matched};
use crate::place::{Group, Places};
use crate::report::{Categories, Item, Report, Where};
pub use crate::table::ArtifactsError;
use crate::table::{Artifacts, Row};

/// `stale-projects.unused-for-days`, declared in the core: the engine reads it too.
const UNUSED_FOR: DaySetting = STALE_PROJECTS_UNUSED_FOR;

/// The days without a build after which Rust's build cache is offered: the user's decision of 2026-11-19, not a
/// setting.
const CACHE_UNUSED_DAYS: u32 = 7;

/// The folders a framework writes its output to: never claimed, tagged or not, nor anything inside them (the user's
/// decision of 2026-11-19).
const FRAMEWORK: [&str; 7] = ["dist", ".next", ".nuxt", ".turbo", ".parcel-cache", ".angular", ".nx"];

/// A git repository's folder, or the file of a worktree or a submodule pointing to it.
const GIT: &str = ".git";

/// The artifact of a Rust project that holds its caches.
const TARGET: &str = "target";

/// Why the `stale-projects` module could not be built (a bug in its own constants or table).
#[derive(Clone, Debug, thiserror::Error, PartialEq, Eq)]
pub enum StaleProjectsError {
    #[error(transparent)]
    Id(#[from] IdError),
    #[error(transparent)]
    TextKey(#[from] TextKeyError),
    #[error(transparent)]
    Descriptor(#[from] DescriptorError),
    #[error(transparent)]
    Interest(#[from] InterestError),
    #[error(transparent)]
    Setting(#[from] SettingError),
    #[error(transparent)]
    Artifacts(#[from] ArtifactsError),
}

/// The `stale-projects` module.
#[derive(Debug)]
pub struct StaleProjectsModule {
    descriptor: ModuleDescriptor,
    interests: Vec<Interest>,
    /// What each interest looks for, by interest index.
    looks: Vec<Look>,
    artifacts: Artifacts,
    report: Report,
    /// The folders the module matched in the scan, waiting for its `finish`.
    gathered: Gathered,
}

impl StaleProjectsModule {
    /// The module with its descriptor, its table and its interests.
    ///
    /// # Errors
    ///
    /// A [`StaleProjectsError`] when one of its own constants or its table is invalid: a bug, which its tests catch.
    pub fn new() -> Result<Self, StaleProjectsError> {
        let id = ModuleId::new(STALE_PROJECTS_MODULE)?;
        let categories = Categories::new(|category| {
            let descriptor = CategoryDescriptor::new(CategoryId::new(id, category.id())?, category.danger())
                .with_icon(CategoryIcon::Project);
            Ok(if category.by_status() { descriptor.counted_by_status() } else { descriptor })
        })?;
        let report = Report::new(categories)?;
        let (categories, problems, kinds) = (report.categories(), report.problems(), report.kinds());
        let locales = Locales { en: include_str!("../locales/en.json") };
        let settings = vec![UNUSED_FOR.descriptor(id)?];
        let descriptor = ModuleDescriptor::new(id, ModuleGroup::Development, categories, settings, locales)?
            .with_problems(problems)?
            .with_kinds(kinds)?;
        // A bad table fails here, when the module is built.
        let artifacts = Artifacts::shipped()?;
        let (interests, looks) = interests(&artifacts)?;
        Ok(Self { descriptor, interests, looks, artifacts, report, gathered: Gathered::default() })
    }

    /// Decides and reports one group: every artifact of every member once, by path; then, for every Rust member
    /// whose `target` is not offered, its caches, and that `target` when it is left out, less the offered caches.
    /// An artifact or a cache that is a project's root or holds one is not claimed: a project folder is never offered.
    /// Nor is an artifact or a cache holding a `.git` anywhere inside: a repository there may hold work of the user's.
    fn decide_group(
        &self,
        group: &Group<'_>,
        roots: &BTreeSet<&Path>,
        matched: &Matched,
        scan: &Scan,
        home: &Path,
        out: &mut dyn FindingSink,
    ) {
        let place = Where { home, outermost: &group.outermost.root };
        let staleness = decide::staleness(decide::group_activity(group.members.iter().map(|m| m.last_activity)), scan);
        let mut artifacts: BTreeMap<&Path, (&Artifact, Vec<&Row>)> = BTreeMap::new();
        for member in &group.members {
            for artifact in &member.artifacts {
                artifacts.entry(&artifact.path).or_insert_with(|| (artifact, self.rows(member, artifact)));
            }
        }
        let mut targets: BTreeMap<&Path, (Verdict, Item<'_>)> = BTreeMap::new();
        for (path, (artifact, rows)) in &artifacts {
            // An artifact with no row is not the module's to judge (a rule that cannot tell does not claim).
            let Some(row) = rows.first() else { continue };
            if holds_a_project(path, roots) || matched.holds_a_repository(path) {
                continue;
            }
            // Each of the member's kinds naming the folder must find what it requires inside: when in doubt, keep.
            let held = rows.iter().all(|row| matched.holds(path, row.inside.as_deref()));
            let verdict = decide::artifact(artifact, held, staleness, scan);
            let item = Item {
                category: row.category,
                path,
                sizes: artifact.sizes,
                command: Some(&row.command),
                group: Some(staleness),
            };
            if row.kind == ProjectKind::Rust && row.folder == TARGET {
                targets.insert(path, (verdict, item));
                if matches!(verdict, Verdict::LeftOut(_)) {
                    // Told after its caches are decided, to count only what is not offered. A held `target` is told
                    // now, whole: picked, all of it goes, and the cleaner checks it at the size it is told with.
                    continue;
                }
            }
            self.report.tell(&item, place, verdict, out);
        }
        self.decide_tagged(group, roots, &artifacts, matched, staleness, scan, place, out);
        let Some(command) = self.artifacts.row(ProjectKind::Rust, TARGET).map(|row| row.command.as_str()) else {
            return;
        };
        let mut seen: BTreeSet<&Path> = BTreeSet::new();
        for member in group.members.iter().filter(|member| member.kinds.contains(&ProjectKind::Rust)) {
            let target = member.root.join(TARGET);
            let held = targets.remove(target.as_path());
            if held.is_some_and(|(verdict, _)| verdict == Verdict::Offered) {
                // The offered `target` holds its caches.
                continue;
            }
            let mut offered: Vec<Sizes> = Vec::new();
            for cache in member.caches.iter().filter(|cache| {
                is_inside(&cache.path, &target)
                    && !holds_a_project(&cache.path, roots)
                    && !matched.holds_a_repository(&cache.path)
                    && seen.insert(&cache.path)
            }) {
                let verdict = decide::cache(cache, matched.holds(&cache.path, None), scan);
                if verdict == Verdict::Offered {
                    offered.push(cache.sizes);
                }
                let item = Item {
                    category: Category::RustBuildCache,
                    path: &cache.path,
                    sizes: cache.sizes,
                    command: Some(command),
                    group: None,
                };
                self.report.tell(&item, place, verdict, out);
            }
            if let Some((verdict @ Verdict::LeftOut(_), item)) = held {
                if !offered.is_empty() {
                    // A part of this `target` is told as caches, and which part changes with their age, at the same
                    // path: its category is known in part, not by an item that was not judged.
                    self.report.known_in_part(item.category, out);
                }
                let item = Item { sizes: decide::less(item.sizes, &offered), ..item };
                self.report.tell(&item, place, verdict, out);
            }
        }
    }

    /// Reports the folders a tool tagged as its cache that no artifact row decided already: never one that is or
    /// holds a project or a `.git`, nor framework output or inside it; the group's age rule is the artifacts'.
    #[expect(clippy::too_many_arguments, reason = "one group's decision, read from the scan's state")]
    fn decide_tagged(
        &self,
        group: &Group<'_>,
        roots: &BTreeSet<&Path>,
        artifacts: &BTreeMap<&Path, (&Artifact, Vec<&Row>)>,
        matched: &Matched,
        staleness: decide::Staleness,
        scan: &Scan,
        place: Where<'_>,
        out: &mut dyn FindingSink,
    ) {
        let mut seen: BTreeSet<&Path> = BTreeSet::new();
        let tagged = group.members.iter().flat_map(|member| member.tagged.iter().map(|tagged| (&member.root, tagged)));
        for (root, tagged) in tagged {
            let path = tagged.path.as_path();
            // Framework output anywhere between the project and the folder (`.angular/cache`, `.next/cache/x`).
            let framework = path.strip_prefix(root).map_or(true, |relative| {
                relative.iter().any(|name| name.to_str().is_some_and(|name| FRAMEWORK.contains(&name)))
            });
            if artifacts.contains_key(path)
                || holds_a_project(path, roots)
                || matched.holds_a_repository(path)
                || framework
                || !seen.insert(path)
            {
                continue;
            }
            let verdict = decide::artifact(tagged, matched.tags.contains(path), staleness, scan);
            let item = Item {
                category: Category::ToolCaches,
                path,
                sizes: tagged.sizes,
                command: None,
                group: Some(staleness),
            };
            self.report.tell(&item, place, verdict, out);
        }
    }

    /// The rows of `artifact` for each of `member`'s kinds that lists its folder name, in `ProjectKind::ALL` order:
    /// the first says the category and the command; none when it is not right inside the member's root or no kind
    /// lists it.
    fn rows(&self, member: &Project, artifact: &Artifact) -> Vec<&Row> {
        let name = artifact.path.file_name().and_then(OsStr::to_str);
        let Some(name) = name.filter(|_| artifact.path.parent() == Some(member.root.as_path())) else {
            return Vec::new();
        };
        ProjectKind::ALL
            .into_iter()
            .filter(|kind| member.kinds.contains(kind))
            .filter_map(|kind| self.artifacts.row(kind, name))
            .collect()
    }
}

/// `path` is below `folder`, not `folder` itself.
fn is_inside(path: &Path, folder: &Path) -> bool {
    path != folder && path.starts_with(folder)
}

/// `folder` is the root of one of `roots` or holds one.
fn holds_a_project(folder: &Path, roots: &BTreeSet<&Path>) -> bool {
    // By components: a folder's descendants come right after it.
    roots.range(folder..).next().is_some_and(|root| root.starts_with(folder))
}

/// The interests, each with what it looks for: one per folder name the finder looks for (every artifact of every
/// kind and the last segment of every cache pattern), then one per file name a row requires inside its folder, each
/// sorted, then `CACHEDIR.TAG`, then `.git` by name and as a file. Each is an item: a folder matched so is never
/// claimed whole.
fn interests(table: &Artifacts) -> Result<(Vec<Interest>, Vec<Look>), InterestError> {
    let artifacts = ProjectKind::ALL.into_iter().flat_map(ProjectKind::artifacts).copied();
    let caches =
        ProjectKind::ALL.into_iter().flat_map(ProjectKind::caches).filter_map(|pattern| pattern.rsplit('/').next());
    let names: BTreeSet<&str> = artifacts.chain(caches).collect();
    let mut interests = Vec::new();
    let mut looks = Vec::new();
    for name in names {
        interests.push(Interest::new(Pattern::FolderName(name.to_owned()), Claim::Item, Vec::new())?);
        looks.push(Look::Name);
    }
    for name in table.inside_names() {
        interests.push(Interest::new(Pattern::MarkerFile(name.to_owned()), Claim::Item, Vec::new())?);
        looks.push(Look::Inside(name.to_owned()));
    }
    interests.push(Interest::new(Pattern::MarkerFile("CACHEDIR.TAG".to_owned()), Claim::Item, Vec::new())?);
    looks.push(Look::Tag);
    interests.push(Interest::new(Pattern::FolderName(GIT.to_owned()), Claim::Item, Vec::new())?);
    looks.push(Look::Git);
    interests.push(Interest::new(Pattern::MarkerFile(GIT.to_owned()), Claim::Item, Vec::new())?);
    looks.push(Look::GitFile);
    Ok((interests, looks))
}

impl Module for StaleProjectsModule {
    fn descriptor(&self) -> &ModuleDescriptor {
        &self.descriptor
    }

    fn interests(&self) -> &[Interest] {
        &self.interests
    }

    /// Keeps a matched folder for the scan's `finish`; anything else is not claimed.
    fn on_match(&self, matched: &Match, cx: &ModuleContext<'_>, _: &mut dyn FindingSink) -> Result<(), ModuleError> {
        // An interest this module does not know adds nothing: when in doubt, keep.
        if let Some(look) = self.looks.get(matched.interest) {
            self.gathered.add(cx.cancel(), matched, look);
        }
        Ok(())
    }

    /// Decides the projects of the scan, group by group in their roots' order: every artifact and cache offered,
    /// left out with its reason, or not claimed. Nothing is judged when the home or the projects are not known.
    fn finish(&self, cx: &ModuleContext<'_>, out: &mut dyn FindingSink) -> Result<(), ModuleError> {
        let matched = self.gathered.take(cx.cancel());
        let (Some(places), Some(projects)) = (Places::of(cx.system()), cx.system().projects()) else {
            for category in Category::ALL {
                self.report.known_in_part(category, out);
            }
            return Ok(());
        };
        let roots: BTreeSet<&Path> = projects.iter().map(|project| project.root.as_path()).collect();
        let scan = Scan { now: Timestamp::from_system_time(cx.clock().now()), days: UNUSED_FOR.days(cx.settings()) };
        for group in place::groups(projects, &places) {
            if cx.cancel().is_cancelled() {
                return Err(ModuleError::Cancelled);
            }
            self.decide_group(&group, &roots, &matched, &scan, places.home(), out);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod built {
    mod positive {
        use std::collections::BTreeSet;

        use fresher_core::{Claim, Module as _, Pattern};

        use crate::StaleProjectsModule;

        fn names(module: &StaleProjectsModule) -> Vec<&str> {
            module
                .interests()
                .iter()
                .filter_map(|interest| match interest.pattern() {
                    Pattern::FolderName(name) => Some(name.as_str()),
                    _ => None,
                })
                .collect()
        }

        #[test]
        fn the_interests_are_every_artifact_and_cache_name_once_then_the_inside_files_the_tag_and_git() {
            let module = StaleProjectsModule::new().unwrap();

            let names = names(&module);

            assert_eq!(
                names,
                [
                    ".build",
                    ".cxx",
                    ".dart_tool",
                    ".gradle",
                    ".mypy_cache",
                    ".nox",
                    ".pytest_cache",
                    ".ruff_cache",
                    ".stack-work",
                    ".terraform",
                    ".tox",
                    ".venv",
                    ".zig-cache",
                    "_build",
                    "bin",
                    "build",
                    "cmake-build-debug",
                    "cmake-build-minsizerel",
                    "cmake-build-release",
                    "cmake-build-relwithdebinfo",
                    "deps",
                    "dist-newstyle",
                    "incremental",
                    "llvm-cov-target",
                    "node_modules",
                    "obj",
                    "target",
                    "vendor",
                    "venv",
                    "zig-out",
                    ".git",
                ]
            );
            assert_eq!(names.iter().collect::<BTreeSet<_>>().len(), names.len());
            let files: Vec<_> = module
                .interests()
                .iter()
                .filter_map(|interest| match interest.pattern() {
                    Pattern::MarkerFile(name) => Some(name.as_str()),
                    _ => None,
                })
                .collect();
            assert_eq!(files, ["CMakeCache.txt", "autoload.php", "pyvenv.cfg", "CACHEDIR.TAG", ".git"]);
            assert_eq!(module.interests().len(), names.len() + files.len());
        }

        #[test]
        fn no_interest_claims_anything_whole() {
            let module = StaleProjectsModule::new().unwrap();

            assert!(module.interests().iter().all(|interest| interest.claim() == Claim::Item));
        }

        #[test]
        fn no_category_needs_a_capability() {
            let module = StaleProjectsModule::new().unwrap();

            let categories = module.descriptor().categories();

            assert_eq!(categories.len(), 6);
            assert!(categories.iter().all(|category| category.needs().is_empty()));
        }

        #[test]
        fn framework_output_is_never_an_interest_a_row_or_a_core_artifact() {
            use crate::FRAMEWORK;
            let module = StaleProjectsModule::new().unwrap();
            let table = crate::table::Artifacts::shipped().unwrap();

            for folder in FRAMEWORK {
                assert!(!names(&module).contains(&folder), "{folder} is an interest");
                for kind in fresher_core::ProjectKind::ALL {
                    assert!(!kind.artifacts().contains(&folder), "{folder} is an artifact");
                    assert!(table.row(kind, folder).is_none(), "{folder} is a row");
                    assert!(
                        kind.caches().iter().all(|cache| cache.split('/').all(|segment| segment != folder)),
                        "{folder} is a cache segment"
                    );
                }
            }
        }
    }
}
