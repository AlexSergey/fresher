//! What the ignore lists take out of a scan point's folders and apps, and why: the bytes never depend on what is
//! claimed around an ignored place, and whatever changes what is taken out changes the reasons.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use fresher_core::{DiskState, NodeId, Sizes};

use crate::claims::minus;
use crate::fingerprint::{claim_reason, path_reason, unseen_reason};
use crate::results::add;
use crate::settings::Ignored;
use crate::storage::shares::Shares;

/// The places the ignore lists hide: the nodes of the ignored paths, and the claims of the ignored categories, modules
/// and groups. Both lists are sorted by path, so what is below a path is one run.
#[derive(Default)]
pub(crate) struct Hidden {
    /// The topmost ones.
    places: Vec<Place>,
    /// Every one with its reason, and every ignored path that is no node of its own.
    reasons: Vec<(PathBuf, String)>,
}

struct Place {
    path: PathBuf,
    /// The node's whole sizes, whatever is claimed in or around it.
    whole: Sizes,
    /// The part of them no counted owner keeps.
    unclaimed: Sizes,
}

impl Hidden {
    pub(crate) fn of(state: &dyn DiskState, shares: &Shares, ignored: &Ignored, home: &Path) -> Self {
        let mut found: Vec<(PathBuf, String, Option<NodeId>)> = Vec::new();
        for path in ignored.paths.iter().filter(|path| path.starts_with(home) || home.starts_with(path)) {
            let node = state.find(path);
            // Its bytes may still be in a folder's: inside one claimed whole or collapsed nothing is a node.
            let reason = if node.is_some() { path_reason(path, home) } else { unseen_reason(path, home) };
            found.push((path.clone(), reason, node));
        }
        if !ignored.categories.is_empty() || !ignored.hidden_modules.is_empty() {
            for (node, category) in state.owned() {
                if ignored.hides_category(category)
                    && let Some(path) = state.path(node).filter(|path| path.starts_with(home))
                {
                    let reason = claim_reason(category, &path, home);
                    found.push((path, reason, Some(node)));
                }
            }
        }
        found.sort_unstable_by(|(a, ..), (b, ..)| a.cmp(b));
        let mut places: Vec<Place> = Vec::new();
        for (path, _, node) in &found {
            if places.last().is_some_and(|above| path.starts_with(&above.path)) {
                continue;
            }
            if let Some((node, info)) = node.and_then(|node| Some((node, state.node(node)?))) {
                let unclaimed = minus(info.sizes, shares.explained_at(state, node, path));
                places.push(Place { path: path.clone(), whole: info.sizes, unclaimed });
            } else if home.starts_with(path) {
                // Above the root there is no node, and the whole home is ignored.
                places.push(Place { path: path.clone(), whole: Sizes::ZERO, unclaimed: Sizes::ZERO });
            }
        }
        Self { places, reasons: found.into_iter().map(|(path, reason, _)| (path, reason)).collect() }
    }

    /// Whether `path` is at or below a hidden place.
    pub(crate) fn covers(&self, path: &Path) -> bool {
        // No topmost place is inside another: the one above `path`, if any, is the last not after it.
        let after = self.places.partition_point(|place| place.path.as_path() <= path);
        after.checked_sub(1).and_then(|last| self.places.get(last)).is_some_and(|place| path.starts_with(&place.path))
    }

    /// The whole sizes of the hidden places at or below `path`.
    pub(crate) fn inside(&self, path: &Path) -> Sizes {
        self.below(path).map(|place| place.whole).fold(Sizes::ZERO, add)
    }

    /// The sizes no counted owner keeps of the hidden places at or below `path`.
    pub(crate) fn unclaimed_inside(&self, path: &Path) -> Sizes {
        self.below(path).map(|place| place.unclaimed).fold(Sizes::ZERO, add)
    }

    /// The reasons of every hidden place at, below or above `path`.
    pub(crate) fn reasons(&self, path: &Path) -> BTreeSet<String> {
        let run = |from: &Path| self.reasons.partition_point(|(place, _)| place.as_path() < from);
        let below = self.reasons.iter().skip(run(path)).take_while(|(place, _)| place.starts_with(path));
        // Whatever is above `path` is covered by a topmost place: with none, there is nothing to look for.
        let ancestors = path.ancestors().skip(1).take_while(|_| self.covers(path));
        let above = ancestors.flat_map(|above| {
            self.reasons.iter().skip(run(above)).take_while(move |(place, _)| place.as_path() == above)
        });
        below.chain(above).map(|(_, reason)| reason.clone()).collect()
    }

    fn below<'a>(&'a self, path: &'a Path) -> impl Iterator<Item = &'a Place> + 'a {
        let from = self.places.partition_point(|place| place.path.as_path() < path);
        self.places.iter().skip(from).take_while(move |place| place.path.starts_with(path))
    }
}
