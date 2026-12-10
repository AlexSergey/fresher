//! The backup folders of one scan, gathered while the walk runs and decided in `finish`, so the walk is never slowed
//! by a read. Nothing here reads the disk.

use std::sync::{Mutex, MutexGuard, PoisonError};

use fresher_core::{CancelToken, Match};

/// The matches gathered for one scan, kept with the scan's cancel token: a scan cancelled before its `finish` leaves
/// its matches behind, and the next scan, with another token, drops them instead of deciding them.
#[derive(Debug, Default)]
pub(crate) struct Gathered {
    scan: Mutex<Option<(CancelToken, Vec<Match>)>>,
}

impl Gathered {
    /// Keeps `matched` for the scan of `token`, dropping what an earlier scan left.
    pub(crate) fn add(&self, token: &CancelToken, matched: Match) {
        let mut scan = self.lock();
        match scan.as_mut() {
            Some((kept, gathered)) if kept.is_same(token) => gathered.push(matched),
            _ => *scan = Some((token.clone(), vec![matched])),
        }
    }

    /// The matches gathered for the scan of `token`, sorted by path, each once; nothing is kept after.
    pub(crate) fn take(&self, token: &CancelToken) -> Vec<Match> {
        let mut matches = match self.lock().take() {
            Some((kept, matches)) if kept.is_same(token) => matches,
            _ => Vec::new(),
        };
        matches.sort_by(|first, second| first.path.cmp(&second.path));
        matches.dedup_by(|first, second| first.path == second.path);
        matches
    }

    /// The lock, even after a panic while it was held: what it guards is a plain list.
    fn lock(&self) -> MutexGuard<'_, Option<(CancelToken, Vec<Match>)>> {
        self.scan.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use fresher_core::{EntryFacts, EntryKind, Match, Sizes};

    fn matched(path: &str) -> Match {
        Match {
            interest: 0,
            path: path.into(),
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

    mod negative {
        use fresher_core::CancelToken;

        use super::matched;
        use crate::gathered::Gathered;

        #[test]
        fn a_scan_cancelled_before_finish_leaves_nothing_to_the_next() {
            let gathered = Gathered::default();
            let (cancelled, next) = (CancelToken::new(), CancelToken::new());
            gathered.add(&cancelled, matched("/b/one"));

            assert_eq!(gathered.take(&next), []);

            gathered.add(&cancelled, matched("/b/one"));
            gathered.add(&next, matched("/b/two"));
            assert_eq!(gathered.take(&next), [matched("/b/two")]);
            assert_eq!(gathered.take(&next), []);
        }

        #[test]
        fn a_folder_matched_twice_is_decided_once() {
            let (gathered, scan) = (Gathered::default(), CancelToken::new());
            gathered.add(&scan, matched("/b/one"));
            gathered.add(&scan, matched("/b/one"));

            assert_eq!(gathered.take(&scan), [matched("/b/one")]);
        }
    }

    mod positive {
        use fresher_core::CancelToken;

        use super::matched;
        use crate::gathered::Gathered;

        #[test]
        fn the_matches_of_one_scan_come_back_sorted_by_path() {
            let (gathered, scan) = (Gathered::default(), CancelToken::new());
            for path in ["/b/ff", "/b/00", "/b/3d"] {
                gathered.add(&scan, matched(path));
            }

            assert_eq!(gathered.take(&scan), [matched("/b/00"), matched("/b/3d"), matched("/b/ff")]);
        }
    }
}
