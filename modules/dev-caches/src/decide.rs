//! Whether a cache folder is offered, kept or not claimed: the rows of the design's section 3, in their order, on
//! plain values. Nothing here reads the disk.

use std::ffi::OsStr;

use fresher_core::{EntryKind, LeftOutKind, MarkerCheck, RunningSet};

use crate::gathered::{Candidate, Sign};
use crate::name::{project, version};
use crate::tools::{Cache, NameShape};

/// The name of a cache directory tag, whose content the walk checks.
const CACHEDIR_TAG: &str = "CACHEDIR.TAG";

/// The running apps could not be listed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NoSystem;

/// Why a recognized cache is kept (design, section 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reason {
    NotYours,
    Special,
    AppOpen,
    NoSystem,
}

impl Reason {
    /// Every reason, in the order the module declares their keys.
    pub(crate) const ALL: [Self; 4] = [Self::NotYours, Self::Special, Self::AppOpen, Self::NoSystem];

    /// Whether the cache is kept for what it is (not the user's, a socket inside) or for what goes on now (its app is
    /// open, the open apps could not be listed).
    pub(crate) const fn kind(self) -> LeftOutKind {
        match self {
            Self::Special => LeftOutKind::Kept,
            Self::NotYours => LeftOutKind::NeedsAdministrator,
            Self::AppOpen | Self::NoSystem => LeftOutKind::NeedsStep,
        }
    }
}

/// What becomes of one cache folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// Not recognized as the tool's whole cache: nothing is said.
    NotClaimed,
    /// It may be one, and could not be judged in full (the folder not read in full): nothing is shown, and the category
    /// is told as not judged.
    NotJudged,
    /// Recognized, kept, and reported as left out with the reason.
    /// The second part is the name of the running app that keeps it, for `AppOpen`.
    LeftOut(Reason, Option<String>),
    /// Offered in the row's category.
    Offered,
}

/// The first row that applies to `candidate`, a match of `row`'s folder; `sign` is what the folder that must hold the
/// row's sign holds (`None` when that folder was not matched or is not a folder):
///
/// 1. not a folder: not claimed;
/// 2. the row has a name shape and the folder's name does not fit it: not claimed;
/// 3. the folder not read in full: not judged;
/// 4. no sign, a name of the row's sign missing, or a `CACHEDIR.TAG` in it not checked valid: not claimed;
/// 5. a socket, a pipe or a device inside: `Special`;
/// 6. not the user's, a system flag, restricted, the user's lock, or such an entry inside: `NotYours`;
/// 7. the row names an app and the running apps cannot be listed: `NoSystem`;
/// 8. the row's app runs: `AppOpen`;
/// 9. offered.
///
/// `running` is read only for a row that names an app. The inside's lock names and every time are not read.
pub(crate) fn decide(
    candidate: &Candidate,
    row: &Cache,
    sign: Option<&Sign>,
    running: Result<&RunningSet, NoSystem>,
) -> Verdict {
    if candidate.kind != EntryKind::Folder {
        return Verdict::NotClaimed;
    }
    if row.name.is_some_and(|shape| !fits(shape, candidate.path.file_name())) {
        return Verdict::NotClaimed;
    }
    let Some(inside) = candidate.inside.filter(|inside| inside.complete) else { return Verdict::NotJudged };
    if !sign.is_some_and(|sign| is_signed(row, sign)) {
        return Verdict::NotClaimed;
    }
    if inside.special {
        return Verdict::LeftOut(Reason::Special, None);
    }
    let facts = candidate.facts;
    if !facts.owned_by_user || facts.system_immutable || facts.restricted || facts.user_immutable || inside.foreign {
        return Verdict::LeftOut(Reason::NotYours, None);
    }
    if let Some(app) = &row.app {
        let Ok(running) = running else { return Verdict::LeftOut(Reason::NoSystem, None) };
        if let Some(open) = running.apps().iter().find(|open| open.bundle_ids.contains(app)) {
            return Verdict::LeftOut(Reason::AppOpen, Some(open.name.clone()));
        }
    }
    Verdict::Offered
}

fn fits(shape: NameShape, name: Option<&OsStr>) -> bool {
    match shape {
        NameShape::ProjectHash => name.and_then(project).is_some(),
        NameShape::Version => name.and_then(version).is_some(),
    }
}

/// Every name of the row's sign is held, and a `CACHEDIR.TAG` among them is a valid tag.
fn is_signed(row: &Cache, sign: &Sign) -> bool {
    let holds_all = row.sign.iter().all(|name| sign.holds.contains(name));
    let tag_valid = !row.sign.iter().any(|name| name == CACHEDIR_TAG) || sign.marker == Some(MarkerCheck::Valid);
    holds_all && tag_valid
}

#[cfg(test)]
mod tests;
