//! The projects of a scan, found during the one shared walk from the system's own interests (each project kind's
//! marker files, inner markers, artifact folders and cache folders, and folders holding a `CACHEDIR.TAG`, owned by
//! `ModuleId::system()`), then described by what the walk saw of them.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::{
    Artifact, CACHEDIR_TAG, Claim, Completeness, DiskWalk, EntryKind, Interest, LastChange, MarkerCheck, Match,
    Pattern, Project, ProjectKind, Sizes, Subtree, SubtreeQuery,
};

/// A folder with this name holds installed packages, never a project of the user's.
const PACKAGES: &str = "node_modules";

/// The folder of a project's git repository.
const GIT: &str = ".git";

/// What one of the finder's interests looks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    /// A folder holding a marker of the kind.
    Marker(ProjectKind),
    /// A folder holding the file of the kind's inner marker: its parent is a project when the folder has the inner
    /// marker's name.
    InnerMarker(ProjectKind),
    /// A folder named like an artifact of some kind.
    Artifact,
    /// A folder named like the last segment of some kind's cache pattern.
    Cache,
    /// A folder holding a `CACHEDIR.TAG`, kept only when the tag holds its signature and the folder is named like a
    /// cache.
    Tagged,
}

/// The finder's interests, in a fixed order, with what each looks for.
fn looks() -> Vec<(Pattern, Look)> {
    let markers = ProjectKind::ALL.into_iter().flat_map(|kind| {
        kind.markers().iter().map(move |marker| (Pattern::MarkerFile((*marker).into()), Look::Marker(kind)))
    });
    let inner = ProjectKind::ALL.into_iter().filter_map(|kind| {
        kind.inner_marker().map(|(_, file)| (Pattern::MarkerFile(file.into()), Look::InnerMarker(kind)))
    });
    let names: BTreeSet<&str> = ProjectKind::ALL.iter().flat_map(|kind| kind.artifacts().iter().copied()).collect();
    let artifacts = names.into_iter().map(|name| (Pattern::FolderName(name.into()), Look::Artifact));
    let caches: BTreeSet<&str> = ProjectKind::ALL
        .iter()
        .flat_map(|kind| kind.caches().iter().filter_map(|cache| cache.rsplit('/').next()))
        .collect();
    let caches = caches.into_iter().map(|name| (Pattern::FolderName(name.into()), Look::Cache));
    let tagged = std::iter::once((Pattern::MarkerFile(CACHEDIR_TAG.into()), Look::Tagged));
    markers.chain(inner).chain(artifacts).chain(caches).chain(tagged).collect()
}

/// Finds the projects of one walk from the matches of its own interests, then asks the walk what it saw of them.
#[derive(Debug)]
pub struct ProjectFinder {
    looks: Vec<Look>,
    roots: BTreeMap<PathBuf, BTreeSet<ProjectKind>>,
    artifacts: BTreeSet<PathBuf>,
    caches: BTreeSet<PathBuf>,
    tagged: BTreeSet<PathBuf>,
}

impl Default for ProjectFinder {
    fn default() -> Self {
        Self {
            looks: looks().into_iter().map(|(_, look)| look).collect(),
            roots: BTreeMap::new(),
            artifacts: BTreeSet::new(),
            caches: BTreeSet::new(),
            tagged: BTreeSet::new(),
        }
    }
}

/// A project found, before the walk is asked about it.
struct Found {
    root: PathBuf,
    kinds: BTreeSet<ProjectKind>,
    artifacts: Vec<PathBuf>,
    caches: Vec<PathBuf>,
    tagged: Vec<PathBuf>,
}

impl ProjectFinder {
    /// The interests the walk carries for the projects, in a fixed order, owned by `ModuleId::system()`: a
    /// `MarkerFile` per marker, then per inner marker's file, a `FolderName` per artifact name and per cache name, then
    /// a `MarkerFile` for `CACHEDIR.TAG`, all `Claim::Item`, so the walk goes on inside and no module loses a match.
    pub fn interests() -> Vec<Interest> {
        looks().into_iter().filter_map(|(pattern, _)| Interest::new(pattern, Claim::Item, Vec::new()).ok()).collect()
    }

    /// Takes one match; `local` indexes `interests()`. Only folders count.
    pub fn add(&mut self, local: usize, matched: &Match) {
        if matched.kind != EntryKind::Folder {
            return;
        }
        match self.looks.get(local) {
            Some(Look::Marker(kind)) => {
                self.roots.entry(matched.path.clone()).or_default().insert(*kind);
            }
            Some(Look::InnerMarker(kind)) => {
                // Only a folder of the inner marker's name, below a named folder: never the filesystem's root.
                let named =
                    kind.inner_marker().is_some_and(|(folder, _)| matched.path.file_name() == Some(folder.as_ref()));
                let parent = matched.path.parent().filter(|parent| parent.file_name().is_some());
                if let (true, Some(parent)) = (named, parent) {
                    self.roots.entry(parent.to_path_buf()).or_default().insert(*kind);
                }
            }
            Some(Look::Artifact) => {
                self.artifacts.insert(matched.path.clone());
            }
            Some(Look::Cache) => {
                self.caches.insert(matched.path.clone());
            }
            // A tag counts only with its signature, on a folder named like a cache: an invalid, unreadable or
            // unchecked one tags nothing, and a folder of another name (`data`) stays the user's.
            Some(Look::Tagged) if matched.marker == Some(MarkerCheck::Valid) && is_cache_name(&matched.path) => {
                self.tagged.insert(matched.path.clone());
            }
            Some(Look::Tagged) | None => {}
        }
    }

    /// The projects, by root: the markers of one folder merged into one project with every kind; a project inside
    /// another's artifact folder, or inside a folder of installed packages, dropped; each with its artifacts, its
    /// caches, its tagged folders and its last activity, asked of `walk` in one call. `None` (a walk that did not end)
    /// gives every size `Sizes::ZERO` partial and every time `Unknown`. Reads nothing but the walk's answers.
    pub fn finish(self, walk: Option<&dyn DiskWalk>) -> Vec<Project> {
        let found = self.found();
        let Some(walk) = walk else {
            return found.into_iter().map(unseen).collect();
        };
        let queries: Vec<SubtreeQuery> =
            found.iter().enumerate().flat_map(|(index, project)| queries(&found, index, project)).collect();
        let mut answers = walk.subtrees(&queries).into_iter();
        found.into_iter().map(|project| seen(project, &mut answers)).collect()
    }

    /// The projects kept, by root, with the artifact, cache and tagged folders matched in them.
    fn found(&self) -> Vec<Found> {
        let artifact_folders: BTreeSet<PathBuf> =
            self.roots.iter().flat_map(|(root, kinds)| artifact_paths(root, kinds)).collect();
        // Inside an artifact folder: one of the root's ancestors, never the root itself, is one. Asked by ancestor, so
        // the cost grows with the depth of a root, not with the number of projects.
        let nested = |root: &Path| {
            root.iter().any(|name| name == PACKAGES)
                || root.ancestors().skip(1).any(|ancestor| artifact_folders.contains(ancestor))
        };
        let kept: Vec<(&PathBuf, &BTreeSet<ProjectKind>)> =
            self.roots.iter().filter(|(root, _)| !nested(root)).collect();
        let mut tagged = self.tagged_by_root(&kept, &artifact_folders);
        kept.into_iter()
            .map(|(root, kinds)| {
                let artifacts: Vec<PathBuf> =
                    artifact_paths(root, kinds).into_iter().filter(|path| self.artifacts.contains(path)).collect();
                let caches = self.caches_of(root, kinds, &artifacts);
                let tagged = tagged.remove(root.as_path()).unwrap_or_default();
                Found { root: root.clone(), kinds: kinds.clone(), artifacts, caches, tagged }
            })
            .collect()
    }

    /// The tagged folders of the kept roots, each with the deepest kept root strictly above it; a folder that is or
    /// lies in an artifact folder of any project, that has a `.git` or `node_modules` below its root, that holds a
    /// kept root, or that lies in another of its root's tagged folders, dropped. One without a root above it is none.
    fn tagged_by_root<'a>(
        &self,
        kept: &[(&'a PathBuf, &BTreeSet<ProjectKind>)],
        artifact_folders: &BTreeSet<PathBuf>,
    ) -> BTreeMap<&'a Path, Vec<PathBuf>> {
        let roots: BTreeSet<&'a Path> = kept.iter().map(|(root, _)| root.as_path()).collect();
        let mut by_root: BTreeMap<&'a Path, Vec<PathBuf>> = BTreeMap::new();
        for path in &self.tagged {
            let Some(root) = path.ancestors().skip(1).find_map(|ancestor| roots.get(ancestor).copied()) else {
                continue;
            };
            let in_git_or_packages = path
                .strip_prefix(root)
                .map_or(true, |relative| relative.iter().any(|name| name == GIT || name == PACKAGES));
            let in_artifact = path.ancestors().any(|ancestor| artifact_folders.contains(ancestor));
            let holds_root = roots.range(path.as_path()..).next().is_some_and(|inner| inner.starts_with(path));
            if !(in_git_or_packages || in_artifact || holds_root) {
                by_root.entry(root).or_default().push(path.clone());
            }
        }
        for folders in by_root.values_mut() {
            let all = folders.clone();
            folders.retain(|path| !all.iter().any(|other| other != path && path.starts_with(other)));
        }
        by_root
    }

    /// The matched cache folders of a project: inside one of its artifacts, at a path relative to its root that one of
    /// its kinds' patterns names, and inside none of its other caches.
    fn caches_of(&self, root: &Path, kinds: &BTreeSet<ProjectKind>, artifacts: &[PathBuf]) -> Vec<PathBuf> {
        let patterns: Vec<&str> = kinds.iter().flat_map(|kind| kind.caches().iter().copied()).collect();
        let named: Vec<&PathBuf> = self
            .caches
            .range(root.to_path_buf()..)
            .take_while(|path| path.starts_with(root))
            .filter(|path| artifacts.iter().any(|artifact| path.starts_with(artifact)))
            .filter(|path| path.strip_prefix(root).is_ok_and(|relative| patterns.iter().any(|p| names(relative, p))))
            .collect();
        named
            .iter()
            .filter(|path| !named.iter().any(|other| other != *path && path.starts_with(other)))
            .map(|path| (*path).clone())
            .collect()
    }
}

/// Whether the folder at `path` is named like a cache: hidden, or holding `cache` in any ASCII case.
fn is_cache_name(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with('.') || name.to_ascii_lowercase().contains("cache"))
}

/// The artifact folders a project of these kinds may have, by path, each once.
fn artifact_paths(root: &Path, kinds: &BTreeSet<ProjectKind>) -> BTreeSet<PathBuf> {
    kinds.iter().flat_map(|kind| kind.artifacts().iter().map(|name| root.join(name))).collect()
}

/// Whether `relative` is the path `pattern` names, segment by segment, `*` one name.
fn names(relative: &Path, pattern: &str) -> bool {
    let segments: Vec<_> = relative.iter().collect();
    let wanted: Vec<&str> = pattern.split('/').collect();
    segments.len() == wanted.len()
        && segments.iter().zip(&wanted).all(|(segment, wanted)| *wanted == "*" || *segment == *wanted)
}

/// The queries of one project, in order: its own folders, its branches, its `.git`, each artifact, each cache, each
/// tagged folder.
fn queries(found: &[Found], index: usize, project: &Found) -> Vec<SubtreeQuery> {
    let git = project.root.join(GIT);
    let mut skip = project.artifacts.clone();
    skip.push(git.clone());
    skip.extend(project.tagged.iter().cloned());
    for inner in found.iter().skip(index + 1).take_while(|inner| inner.root.starts_with(&project.root)) {
        skip.extend(inner.artifacts.iter().cloned());
        skip.push(inner.root.join(GIT));
        skip.extend(inner.tagged.iter().cloned());
    }
    let mut queries = vec![
        SubtreeQuery { folder: project.root.clone(), skip },
        SubtreeQuery { folder: git.join("refs").join("heads"), skip: Vec::new() },
        SubtreeQuery { folder: git.clone(), skip: vec![git.join("objects"), git.join("modules")] },
    ];
    let folders = project.artifacts.iter().chain(&project.caches).chain(&project.tagged);
    queries.extend(folders.map(|folder| SubtreeQuery { folder: folder.clone(), skip: Vec::new() }));
    queries
}

/// A project described by the walk's answers to its queries, taken from `answers` in the order of `queries`.
fn seen(project: Found, answers: &mut impl Iterator<Item = Option<Subtree>>) -> Project {
    let own = answers.next().flatten();
    let branches = answers.next().flatten();
    let git = answers.next().flatten();
    let newest = own.and_then(|own| own.newest).max(branches.and_then(|branches| branches.newest));
    // No branches folder is complete only when the walk read the `.git` folder in full, or there is none.
    let branches_complete = branches.map_or_else(|| git.is_none_or(|git| git.complete), |branches| branches.complete);
    let complete = own.is_some_and(|own| own.complete) && branches_complete;
    let mut described = |paths: Vec<PathBuf>| -> Vec<Artifact> {
        let mut described = Vec::with_capacity(paths.len());
        for path in paths {
            if let Some(subtree) = answers.next().flatten() {
                let last_change = LastChange::of(subtree.newest, subtree.complete);
                let newest_file = subtree.newest_file;
                described.push(Artifact { path, sizes: subtree.sizes, last_change, newest_file });
            }
        }
        described
    };
    let artifacts = described(project.artifacts);
    let caches = described(project.caches);
    let tagged = described(project.tagged);
    Project {
        root: project.root,
        kinds: project.kinds.into_iter().collect(),
        artifacts,
        caches,
        tagged,
        last_activity: LastChange::of(newest, complete),
    }
}

/// A project the walk was not asked about: partial empty sizes, every time unknown.
fn unseen(project: Found) -> Project {
    let unknown = |path| Artifact {
        path,
        sizes: Sizes { completeness: Completeness::Partial, ..Sizes::ZERO },
        last_change: LastChange::Unknown,
        newest_file: None,
    };
    Project {
        root: project.root,
        kinds: project.kinds.into_iter().collect(),
        artifacts: project.artifacts.into_iter().map(unknown).collect(),
        caches: project.caches.into_iter().map(unknown).collect(),
        tagged: project.tagged.into_iter().map(unknown).collect(),
        last_activity: LastChange::Unknown,
    }
}

#[cfg(test)]
#[path = "finder_tests.rs"]
mod tests;
