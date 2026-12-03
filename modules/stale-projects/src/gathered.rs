//! The folders the module matched in one scan, gathered while the walk runs and read in `finish`: the module offers
//! only a folder it matched itself. Nothing here reads the disk.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use fresher_core::{CancelToken, EntryKind, MarkerCheck, Match};

/// What one of the module's interests looks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Look {
    /// A folder with the name of an artifact or a cache.
    Name,
    /// A folder whose own listing holds a regular file of this name.
    Inside(String),
    /// A folder whose own listing holds a `CACHEDIR.TAG`, valid or not.
    Tag,
    /// An entry named `.git` that is not a regular file: a repository in the folder holding it.
    Git,
    /// A folder whose own listing holds a regular file named `.git` (a worktree's or a submodule's).
    GitFile,
}

/// What the walk matched in one scan.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Matched {
    /// The folders matched by name.
    pub(crate) named: BTreeSet<PathBuf>,
    /// For a folder, the file names its own listing held among the ones the module looks for.
    pub(crate) inside: BTreeMap<PathBuf, BTreeSet<String>>,
    /// The folders whose `CACHEDIR.TAG` the walk found valid.
    pub(crate) tags: BTreeSet<PathBuf>,
    /// The folders holding a `.git` entry of any kind.
    pub(crate) repositories: BTreeSet<PathBuf>,
}

impl Matched {
    /// The folder at `path` was matched by name and, when `inside` is given, its listing held that file.
    pub(crate) fn holds(&self, path: &Path, inside: Option<&str>) -> bool {
        self.named.contains(path)
            && inside.is_none_or(|name| self.inside.get(path).is_some_and(|names| names.contains(name)))
    }

    /// A `.git` entry is in `folder` or anywhere below it.
    pub(crate) fn holds_a_repository(&self, folder: &Path) -> bool {
        // By components: a folder's descendants come right after it.
        self.repositories
            .range::<Path, _>((Bound::Included(folder), Bound::Unbounded))
            .next()
            .is_some_and(|holder| holder.starts_with(folder))
    }
}

/// What was gathered for one scan, kept with the scan's cancel token: a scan cancelled before its `finish` leaves its
/// matches behind, and the next scan, with another token, drops them instead of reading them.
#[derive(Debug, Default)]
pub(crate) struct Gathered {
    scan: Mutex<Option<(CancelToken, Matched)>>,
}

impl Gathered {
    /// Keeps `matched` for the scan of `token` when it is a folder, dropping what an earlier scan left; a file, a
    /// link or an `Other` entry adds nothing, but a `.git` of any kind, which marks the folder holding it.
    pub(crate) fn add(&self, token: &CancelToken, matched: &Match, look: &Look) {
        if matched.kind != EntryKind::Folder && *look != Look::Git {
            return;
        }
        let mut scan = self.lock();
        if !scan.as_ref().is_some_and(|(kept, _)| kept.is_same(token)) {
            *scan = Some((token.clone(), Matched::default()));
        }
        if let Some((_, kept)) = scan.as_mut() {
            match look {
                Look::Name => {
                    kept.named.insert(matched.path.clone());
                }
                Look::Inside(name) => {
                    kept.inside.entry(matched.path.clone()).or_default().insert(name.clone());
                }
                Look::Tag => {
                    if matched.marker == Some(MarkerCheck::Valid) {
                        kept.tags.insert(matched.path.clone());
                    }
                }
                Look::Git => {
                    if let Some(holder) = matched.path.parent() {
                        kept.repositories.insert(holder.to_path_buf());
                    }
                }
                Look::GitFile => {
                    kept.repositories.insert(matched.path.clone());
                }
            }
        }
    }

    /// What was gathered for the scan of `token`; nothing is kept after.
    pub(crate) fn take(&self, token: &CancelToken) -> Matched {
        match self.lock().take() {
            Some((kept, matched)) if kept.is_same(token) => matched,
            _ => Matched::default(),
        }
    }

    /// The lock, even after a panic while it was held: what it guards is plain sets.
    fn lock(&self) -> MutexGuard<'_, Option<(CancelToken, Matched)>> {
        self.scan.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use fresher_core::{EntryFacts, EntryKind, Match, Sizes};

    fn matched(interest: usize, path: &str, kind: EntryKind) -> Match {
        Match {
            interest,
            path: path.into(),
            kind,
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

    mod negative {
        use fresher_core::{CancelToken, EntryKind};

        use super::matched;
        use crate::gathered::{Gathered, Look, Matched};

        #[test]
        fn a_file_a_link_or_an_other_entry_adds_nothing() {
            let (gathered, scan) = (Gathered::default(), CancelToken::new());
            for kind in [EntryKind::File, EntryKind::Symlink, EntryKind::Other] {
                gathered.add(&scan, &matched(0, "/home/Code/shop/node_modules", kind), &Look::Name);
            }

            assert_eq!(gathered.take(&scan), Matched::default());
        }

        #[test]
        fn a_marker_match_of_a_file_adds_nothing() {
            let (gathered, scan) = (Gathered::default(), CancelToken::new());
            let look = Look::Inside("pyvenv.cfg".into());

            gathered.add(&scan, &matched(10, "/home/Code/py/.venv", EntryKind::File), &look);

            assert_eq!(gathered.take(&scan), Matched::default());
        }

        #[test]
        fn a_scan_cancelled_before_finish_leaves_nothing_to_the_next() {
            let gathered = Gathered::default();
            let (cancelled, next) = (CancelToken::new(), CancelToken::new());
            gathered.add(&cancelled, &matched(0, "/home/a/node_modules", EntryKind::Folder), &Look::Name);

            assert_eq!(gathered.take(&next), Matched::default());

            gathered.add(&cancelled, &matched(0, "/home/a/node_modules", EntryKind::Folder), &Look::Name);
            gathered.add(&next, &matched(0, "/home/b/target", EntryKind::Folder), &Look::Name);
            let paths: Vec<_> = gathered.take(&next).named.into_iter().collect();
            assert_eq!(paths, [std::path::PathBuf::from("/home/b/target")]);
            assert_eq!(gathered.take(&next), Matched::default());
        }
    }

    mod positive {
        use fresher_core::{CancelToken, EntryKind};

        use super::matched;
        use crate::gathered::{Gathered, Look};

        #[test]
        fn the_folders_of_one_scan_of_any_interest_come_back_once_each() {
            let (gathered, scan) = (Gathered::default(), CancelToken::new());
            for (interest, path) in [(8, "/home/b/target"), (7, "/home/a/node_modules"), (8, "/home/b/target")] {
                gathered.add(&scan, &matched(interest, path, EntryKind::Folder), &Look::Name);
            }

            let paths: Vec<_> = gathered.take(&scan).named.into_iter().collect();

            assert_eq!(paths, [std::path::PathBuf::from("/home/a/node_modules"), "/home/b/target".into()]);
        }

        #[test]
        fn a_folder_s_inside_names_are_kept_by_folder() {
            let (gathered, scan) = (Gathered::default(), CancelToken::new());
            for (path, name) in [("/home/a/.venv", "pyvenv.cfg"), ("/home/b/build", "CMakeCache.txt")] {
                let look = Look::Inside(name.into());
                gathered.add(&scan, &matched(10, path, EntryKind::Folder), &look);
            }
            gathered.add(&scan, &matched(0, "/home/a/.venv", EntryKind::Folder), &Look::Name);

            let matched = gathered.take(&scan);

            assert!(matched.holds("/home/a/.venv".as_ref(), Some("pyvenv.cfg")));
            assert!(!matched.holds("/home/a/.venv".as_ref(), Some("CMakeCache.txt")));
            assert!(!matched.holds("/home/b/build".as_ref(), Some("CMakeCache.txt")), "not matched by name");
            assert!(matched.holds("/home/a/.venv".as_ref(), None));
        }

        #[test]
        fn a_git_entry_of_any_kind_marks_every_folder_holding_it() {
            let (gathered, scan) = (Gathered::default(), CancelToken::new());
            gathered.add(&scan, &matched(30, "/home/a/vendor/x/.git", EntryKind::Folder), &Look::Git);
            gathered.add(&scan, &matched(30, "/home/b/bin/.git", EntryKind::Symlink), &Look::Git);
            gathered.add(&scan, &matched(31, "/home/c/deps/y", EntryKind::Folder), &Look::GitFile);

            let matched = gathered.take(&scan);

            for folder in ["/home/a/vendor", "/home/a/vendor/x", "/home/b/bin", "/home/c/deps", "/home/c/deps/y"] {
                assert!(matched.holds_a_repository(folder.as_ref()), "{folder}");
            }
            for folder in ["/home/a/vendor/x/.git/objects", "/home/a/vend", "/home/b/bin-old", "/home/c/deps/y-2"] {
                assert!(!matched.holds_a_repository(folder.as_ref()), "{folder}");
            }
        }
    }
}
