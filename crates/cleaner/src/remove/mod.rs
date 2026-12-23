//! Every way an item leaves its place: to the Trash, emptied, deleted at the single deletion point, several paths
//! together, or by its tool.
//! Each takes a `Verified` (consumed, so one check serves one act) and an `Act`, which only a confirmed plan lends;
//! nothing here is reachable from outside the crate.

mod empty;
mod permanent;
mod together;
mod tool;
mod trash;

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering, fence};

use fresher_core::{CancelToken, ItemIdentity, ItemOutcome, TrashedItem};

pub(crate) use empty::{Way, empty};
pub(crate) use permanent::{delete, delete_entry, unlink};
pub(crate) use together::together;
pub(crate) use tool::run_tool;
pub(crate) use trash::to_trash;

use crate::guard::identity;

/// What a removal of many entries reads and tells while it runs: Stop, and how much went.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Course<'a> {
    pub(crate) cancel: &'a CancelToken,
    pub(crate) tally: &'a Tally,
}

/// How much of the item in hand went, and how much is to go: always the same things. Written by the cleaning thread,
/// read by the watching one; no lock.
#[derive(Debug, Default)]
pub(crate) struct Tally {
    gone: AtomicU64,
    of: AtomicU64,
    /// Stops a test's removal at an exact entry: the token is cancelled when `gone` reaches the number.
    #[cfg(test)]
    stop_at: Option<(u64, CancelToken)>,
}

impl Tally {
    /// A tally that cancels `cancel` when `gone` reaches `at`.
    #[cfg(test)]
    pub(crate) fn stopping(at: u64, cancel: &CancelToken) -> Self {
        Self { stop_at: Some((at, cancel.clone())), ..Self::default() }
    }

    /// The cleanup turns to another item: nothing of it went yet, and how much is to go is not known.
    pub(crate) fn start(&self) {
        self.gone.store(0, Ordering::Relaxed);
        self.of.store(0, Ordering::Relaxed);
    }

    /// `of` are to go: entries when they are deleted, parts when they are moved. Told before the first of them goes.
    pub(crate) fn expect(&self, of: u64) {
        self.of.store(of, Ordering::Relaxed);
        // Pairs with the fence of `counts`: who sees one gone sees how many were to go.
        fence(Ordering::Release);
    }

    /// One more went: an entry deleted, at any depth, or a part moved to the Trash.
    pub(crate) fn one(&self) {
        self.gone.fetch_add(1, Ordering::Relaxed);
        #[cfg(test)]
        if let Some((at, cancel)) = &self.stop_at
            && self.gone() == *at
        {
            cancel.cancel();
        }
    }

    pub(crate) fn gone(&self) -> u64 {
        self.gone.load(Ordering::Relaxed)
    }

    /// How many went, and of how many: never fewer than went, as files may have come after the check. Both are 0 until
    /// how many are to go is known.
    pub(crate) fn counts(&self) -> (u64, u64) {
        let gone = self.gone();
        fence(Ordering::Acquire);
        (gone, self.of.load(Ordering::Relaxed).max(gone))
    }
}

/// How one removal ended: its outcome, what went to the Trash, a tool's exit status, and how many parts of an item of
/// several paths went.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Removed {
    pub(crate) outcome: ItemOutcome,
    pub(crate) trashed: Vec<TrashedItem>,
    pub(crate) status: Option<i32>,
    pub(crate) went: Option<u32>,
}

impl Removed {
    pub(crate) const fn ended(outcome: ItemOutcome) -> Self {
        Self { outcome, trashed: Vec::new(), status: None, went: None }
    }
}

/// The identity of what is at `path` now, looked at without following a link at its end.
fn identity_at(path: &Path) -> Option<ItemIdentity> {
    fs::symlink_metadata(path).ok().map(|metadata| identity::of(&metadata))
}
