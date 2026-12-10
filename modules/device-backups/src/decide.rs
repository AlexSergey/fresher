//! What becomes of each backup folder: the decision table of the design, row by row, on plain values. Nothing here
//! reads the disk.

use fresher_core::{EntryKind, Inside, Timestamp};

use crate::description::Description;

const SECONDS_PER_DAY: u64 = 24 * 60 * 60;

/// What the walk reported of a backup folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Backup {
    pub(crate) kind: EntryKind,
    /// `Info.plist` is listed in it.
    pub(crate) holds_info: bool,
    /// `Manifest.plist` is listed in it (its presence only; it is never opened).
    pub(crate) holds_manifest: bool,
    pub(crate) inside: Option<Inside>,
}

/// What the scan knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Scan {
    pub(crate) now: Timestamp,
    /// The setting `device-backups.older-than-days`.
    pub(crate) days: u32,
}

/// Why a backup is left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reason {
    CannotTell,
    Special,
    NotYours,
    Recent,
}

impl Reason {
    /// The reason's name, as the module declares it under `device-backups.left-out.`.
    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::CannotTell => "cannot-tell",
            Self::Special => "special",
            Self::NotYours => "not-yours",
            Self::Recent => "recent",
        }
    }
}

/// What becomes of a backup folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// Not a folder: nothing is said.
    NotClaimed,
    LeftOut(Reason),
    /// Every row but the time row would offer it, and its newest change, known and not in the future, is within the
    /// days. Reported as a finding the user may tick, at High.
    Held {
        newest: Timestamp,
    },
    Offered {
        newest: Timestamp,
    },
}

/// Rows 0 to 3, before anything is read: not a folder, not read in full or a signature file missing, a special entry
/// inside, an entry not the user's. The special entry wins over the foreign one. `Ok` carries the inside.
pub(crate) fn shape(backup: &Backup) -> Result<Inside, Verdict> {
    if backup.kind != EntryKind::Folder {
        return Err(Verdict::NotClaimed);
    }
    let cannot_tell = Verdict::LeftOut(Reason::CannotTell);
    let Some(inside) = backup.inside.filter(|inside| inside.complete) else { return Err(cannot_tell) };
    if !backup.holds_info || !backup.holds_manifest {
        return Err(cannot_tell);
    }
    if inside.special {
        return Err(Verdict::LeftOut(Reason::Special));
    }
    if inside.foreign {
        return Err(Verdict::LeftOut(Reason::NotYours));
    }
    Ok(inside)
}

/// Row 4, no description: `CannotTell`; then the time row, last, on the newest change inside: unknown or in the
/// future is `Recent` (when in doubt, do not claim), younger than the days `Held`, otherwise `Offered`.
pub(crate) fn time(inside: &Inside, description: Option<&Description>, scan: &Scan) -> Verdict {
    if description.is_none() {
        return Verdict::LeftOut(Reason::CannotTell);
    }
    let Some((newest, age)) =
        inside.newest_change.and_then(|newest| scan.now.secs().checked_sub(newest.secs()).map(|age| (newest, age)))
    else {
        return Verdict::LeftOut(Reason::Recent);
    };
    if age < u64::from(scan.days) * SECONDS_PER_DAY {
        return Verdict::Held { newest };
    }
    Verdict::Offered { newest }
}

#[cfg(test)]
mod tests;
