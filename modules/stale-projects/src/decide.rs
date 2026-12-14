//! What becomes of each artifact and cache of a project group: the tables of the design's section 3.4, row by row,
//! on plain values. Nothing here reads the disk or asks the system.

use fresher_core::{Artifact, ByteSize, Completeness, LastChange, LeftOutKind, Sizes, Timestamp};

use crate::CACHE_UNUSED_DAYS;

const SECONDS_PER_DAY: u64 = 24 * 60 * 60;

/// What the scan knows, read once in `finish`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Scan {
    pub(crate) now: Timestamp,
    /// The setting `stale-projects.unused-for-days`.
    pub(crate) days: u32,
}

/// What a project group is, by its last activity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Staleness {
    /// Every folder read, the newest change at `last`: within the days, or in the future.
    Active { last: Timestamp },
    /// A folder could not be read, or nothing dates it: it cannot be proven stale.
    Unread,
    /// Every folder read, nothing changed since `since`, before the days.
    Stale { since: Timestamp },
}

/// Why an artifact or a cache is kept (design, section 3.5), in the order the module declares them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reason {
    Unread,
    Recent,
    CacheRecent,
}

impl Reason {
    pub(crate) const ALL: [Self; 3] = [Self::Unread, Self::Recent, Self::CacheRecent];

    /// The reason's text key.
    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Unread => "stale-projects.left-out.unread",
            Self::Recent => "stale-projects.left-out.recent",
            Self::CacheRecent => "stale-projects.left-out.cache-recent",
        }
    }

    /// Whether the item waits for a step (a folder could not be read) or only for time (something changed lately).
    pub(crate) const fn kind(self) -> LeftOutKind {
        match self {
            Self::Unread => LeftOutKind::NeedsStep,
            Self::Recent | Self::CacheRecent => LeftOutKind::Recent,
        }
    }
}

/// What becomes of an artifact or a cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// Not the module's: nothing is said.
    NotClaimed,
    /// It may be one, and could not be judged in full (the folder not read in full, so its sign may be
    /// in what was not read): nothing is shown, and the category is told as not judged.
    NotJudged,
    /// Recognized and kept, reported as left out with the reason.
    LeftOut(Reason),
    /// Held back for now: every row but the time row would offer it, and the newest change of it, of every file in it
    /// and of its group, `newest`, is known and not in the future. Reported as a finding the user may tick, at High, its reason the
    /// left-out text of `reason` (`Recent` or `CacheRecent`).
    Held {
        reason: Reason,
        newest: Timestamp,
    },
    Offered,
}

/// The last activity of a group from its members' own: the newest time any member saw, `Known` only when every
/// member's is `Known`, `Unknown` when none has a time. A commit in a nested repository keeps the whole group active,
/// and a member that cannot be dated keeps the group from being proven stale.
pub(crate) fn group_activity(members: impl IntoIterator<Item = LastChange>) -> LastChange {
    let mut newest: Option<Timestamp> = None;
    let mut known = true;
    for activity in members {
        let time = match activity {
            LastChange::Known(time) => time,
            LastChange::AtLeast(time) => {
                known = false;
                time
            }
            LastChange::Unknown => {
                known = false;
                continue;
            }
        };
        newest = Some(newest.map_or(time, |newest| newest.max(time)));
    }
    LastChange::of(newest, known)
}

/// The group table, on the group's last activity, the time last:
///
/// 1. `AtLeast(t)` or `Unknown` (a folder could not be read, or nothing dates it): `Unread`;
/// 2. `Known(t)`, `t` within the days or in the future: `Active` at `t`;
/// 3. `Known(t)`, `t` before the days: `Stale` since `t`.
pub(crate) fn staleness(activity: LastChange, scan: &Scan) -> Staleness {
    match activity {
        LastChange::AtLeast(_) | LastChange::Unknown => Staleness::Unread,
        LastChange::Known(last) if is_within(last, scan.days, scan.now) => Staleness::Active { last },
        LastChange::Known(since) => Staleness::Stale { since },
    }
}

/// The artifact table, for an artifact of a group, the time row last, so an artifact is held back only when every
/// other row would offer it:
///
/// 1. not matched by the module: not claimed, or not judged when it was not read in full;
/// 2. the group unread: `Unread`;
/// 3. the artifact's own last change not `Known`, or its sizes not complete: `Unread`;
/// 4. the group active, or the artifact's own last change within the days or in the future (a package installed
///    last week into an old project's environment): held by the newest of its own time, its group's and its files'
///    (`bound`), or `Recent` when that time is in the future;
/// 5. offered.
pub(crate) fn artifact(artifact: &Artifact, matched: bool, staleness: Staleness, scan: &Scan) -> Verdict {
    if !matched {
        return unmatched(artifact);
    }
    let own = match artifact.last_change {
        LastChange::Known(own) if is_complete(artifact.sizes) => own,
        LastChange::Known(_) | LastChange::AtLeast(_) | LastChange::Unknown => return Verdict::LeftOut(Reason::Unread),
    };
    let newest = match staleness {
        Staleness::Unread => return Verdict::LeftOut(Reason::Unread),
        Staleness::Active { last } => own.max(last),
        Staleness::Stale { .. } if is_within(own, scan.days, scan.now) => own,
        Staleness::Stale { .. } => return Verdict::Offered,
    };
    time_row(Reason::Recent, bound(newest, artifact), scan.now)
}

/// The cache table, for a cache of a Rust project whose `target` is not offered, whatever the group's age, the time
/// row last:
///
/// 1. not matched by the module: not claimed, or not judged when it was not read in full;
/// 2. its last change not `Known`, or its sizes not complete: `Unread`;
/// 3. its last change within `CACHE_UNUSED_DAYS` or in the future: held by it or its files' newer one (`bound`), or
///    `CacheRecent` when that time is in the future;
/// 4. offered.
pub(crate) fn cache(cache: &Artifact, matched: bool, scan: &Scan) -> Verdict {
    if !matched {
        return unmatched(cache);
    }
    match cache.last_change {
        LastChange::Known(time) if is_complete(cache.sizes) => {
            if is_within(time, CACHE_UNUSED_DAYS, scan.now) {
                time_row(Reason::CacheRecent, bound(time, cache), scan.now)
            } else {
                Verdict::Offered
            }
        }
        LastChange::Known(_) | LastChange::AtLeast(_) | LastChange::Unknown => Verdict::LeftOut(Reason::Unread),
    }
}

/// The verdict on a folder the module did not match: what it looks for may be in what was not read.
fn unmatched(folder: &Artifact) -> Verdict {
    let read = matches!(folder.last_change, LastChange::Known(_)) && is_complete(folder.sizes);
    if read { Verdict::NotClaimed } else { Verdict::NotJudged }
}

/// The time a held `folder` is bound by: `newest`, or the newest change of a file in it when that is later. Folders'
/// times alone miss a file rewritten in place, which the cleaner's check of a change after the scan reads.
fn bound(newest: Timestamp, folder: &Artifact) -> Timestamp {
    folder.newest_file.map_or(newest, |file| newest.max(file))
}

/// What the time row gives an item every other row would offer, changed lately at `newest`: held by it, or left out
/// for `reason` when it is in the future (when in doubt, do not claim).
fn time_row(reason: Reason, newest: Timestamp, now: Timestamp) -> Verdict {
    if newest > now { Verdict::LeftOut(reason) } else { Verdict::Held { reason, newest } }
}

/// `sizes` less every one of `offered`, field by field, never below zero; the completeness of `sizes` kept.
pub(crate) fn less(sizes: Sizes, offered: &[Sizes]) -> Sizes {
    let minus = |from: ByteSize, part: ByteSize| ByteSize::new(from.bytes().saturating_sub(part.bytes()));
    offered.iter().fold(sizes, |left, part| Sizes {
        logical: minus(left.logical, part.logical),
        allocated: minus(left.allocated, part.allocated),
        reclaimable: minus(left.reclaimable, part.reclaimable),
        completeness: left.completeness,
    })
}

/// `time` is after `now − days`, or after `now`; when `now` is less than `days` after the epoch, every time is.
fn is_within(time: Timestamp, days: u32, now: Timestamp) -> bool {
    let span = u64::from(days).saturating_mul(SECONDS_PER_DAY);
    now.secs().checked_sub(span).is_none_or(|start| time.secs() > start)
}

fn is_complete(sizes: Sizes) -> bool {
    sizes.completeness == Completeness::Complete
}

#[cfg(test)]
mod tests;
