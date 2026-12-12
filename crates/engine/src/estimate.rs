//! How many entries a scan will most likely read, taken once before its walk: what every `ScanProgress` of the scan
//! carries. Entries, not bytes: reading a folder takes as long as it has entries, while one large file (a disk image
//! above all) is most of the bytes and is read in no time.

use std::path::{Path, PathBuf};

use fresher_core::{DiskState, NotScanned, Unreadable};

use crate::storage::roots::RootVolumes;

/// What this scan may read.
pub(crate) struct Now<'a> {
    /// The places the walk will not enter.
    pub(crate) avoid: &'a [PathBuf],
    /// Whether the user gave Full Disk Access.
    pub(crate) all_files: bool,
}

/// The estimate of a scan of `roots` (absolute, `~` filled in), in the measure of the walk's progress entries: what
/// `state`, the last committed state, holds when every root that no other root holds is one of its roots; otherwise
/// what the distinct volumes holding the roots hold, when every one of them tells; otherwise `None`. When this scan
/// may read a place `state` could not, `state` holds too little: the larger of the two is taken.
pub(crate) fn expected(
    state: Option<&dyn DiskState>,
    roots: &[PathBuf],
    volumes: &RootVolumes,
    now: &Now<'_>,
) -> Option<u64> {
    let Some((state, last)) = state.and_then(|state| Some((state, by_state(state, roots)?))) else {
        return by_volumes(roots, volumes);
    };
    if opened_since(state, now) { by_volumes(roots, volumes).max(Some(last)) } else { Some(last) }
}

/// The entries of every root of `state`, the places outside the scan roots included, as the walk counts them; `None`
/// when a root is not one of its roots or there are no roots.
fn by_state(state: &dyn DiskState, roots: &[PathBuf]) -> Option<u64> {
    let ids = state.roots();
    let known: Vec<PathBuf> = ids.iter().filter_map(|&id| state.path(id)).collect();
    if roots.is_empty() || !outermost(roots).all(|root| known.iter().any(|path| path == root)) {
        return None;
    }
    let nodes = ids.into_iter().filter_map(|id| state.node(id));
    Some(nodes.fold(0, |total, node| total.saturating_add(node.files).saturating_add(node.folders)))
}

/// Whether the scan may now read a place `state` did not: one it avoided and this scan does not, or one the system
/// guarded before the user gave Full Disk Access.
fn opened_since(state: &dyn DiskState, now: &Now<'_>) -> bool {
    state.unreadable(u32::MAX).into_iter().any(|place| match place.reason {
        NotScanned::Avoided => {
            state.path(place.node.id).is_some_and(|path| !now.avoid.iter().any(|avoided| path.starts_with(avoided)))
        }
        NotScanned::Unreadable(Unreadable::Guarded) => now.all_files,
        _ => false,
    })
}

/// The entries of the volumes holding `roots`; `None` when one of them does not tell or there are no roots.
fn by_volumes(roots: &[PathBuf], volumes: &RootVolumes) -> Option<u64> {
    let groups = volumes.group(roots);
    if groups.is_empty() {
        return None;
    }
    groups.iter().try_fold(0_u64, |total, group| Some(total.saturating_add(group.space?.entries?)))
}

/// The roots no other root holds, once each, as the walk scans them.
fn outermost(roots: &[PathBuf]) -> impl Iterator<Item = &Path> {
    roots.iter().enumerate().filter_map(|(position, root)| {
        let covered = roots
            .iter()
            .enumerate()
            .any(|(other, outer)| other != position && root.starts_with(outer) && (outer != root || other < position));
        (!covered).then_some(root.as_path())
    })
}

#[cfg(test)]
#[path = "estimate_tests.rs"]
mod tests;
