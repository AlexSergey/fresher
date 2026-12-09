//! Whether a session is offered, left out or not claimed: the rows of the design's section 4, in their order, on
//! plain values. Nothing here reads the disk or asks the system.

use fresher_core::{EntryKind, LeftOutKind, Timestamp};

use crate::gathered::{Candidate, Session};
use crate::live::Live;

const SECONDS_PER_DAY: u64 = 24 * 60 * 60;

/// Why a session the module recognized is left out, in the order the module declares them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reason {
    Special,
    NotYours,
    CannotTell,
    Recent,
}

impl Reason {
    pub(crate) const ALL: [Self; 4] = [Self::Special, Self::NotYours, Self::CannotTell, Self::Recent];

    /// The key of the reason's sentence.
    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Special => "ai-assistants.left-out.special",
            Self::NotYours => "ai-assistants.left-out.not-yours",
            Self::CannotTell => "ai-assistants.left-out.cannot-tell",
            Self::Recent => "ai-assistants.left-out.recent",
        }
    }

    /// Whether the session is kept for what it is (a socket inside, not the user's) or for what goes on now.
    pub(crate) const fn kind(self) -> LeftOutKind {
        match self {
            Self::Special => LeftOutKind::Kept,
            Self::NotYours => LeftOutKind::NeedsAdministrator,
            Self::CannotTell => LeftOutKind::NeedsStep,
            Self::Recent => LeftOutKind::Recent,
        }
    }
}

/// What becomes of one session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// Not recognized: nothing is said.
    NotClaimed,
    /// Recognized, kept, and reported as left out with the reason.
    LeftOut(Reason),
    /// Recognized and kept without a word: the assistant works on it now (the session is open, or an assistant works
    /// in its project). There is nothing the user can do about it here, so it is not shown.
    Busy,
    /// Recognized and held back for now: written within the days, its newest time `newest` known and not in the
    /// future. Reported as a finding the user may tick, at High.
    Held {
        newest: Timestamp,
    },
    Offered,
}

/// The first row that applies to `session`, whose assistant runs as `live` and whose project an assistant works in
/// when `in_use`:
///
/// 1. the transcript is not a regular file, or a part is a link: not claimed;
/// 2. a folder part was not read in full: not claimed;
/// 3. a socket, a pipe or a device inside a part: `Special`;
/// 4. a part, or an entry inside it, is not the user's, locked or a system file: `NotYours`;
/// 5. what the assistant works on cannot be told: `CannotTell`;
/// 6. its id is a running session's, or an assistant works in its project: `Busy`;
/// 7. no part has a known time, or the newest is in the future: `Recent`;
/// 8. the newest is at most `days` days before `now`: held, with it;
/// 9. offered.
pub(crate) fn decide(session: &Session, live: &Live, in_use: bool, now: Timestamp, days: u32) -> Verdict {
    if session.transcript.kind != EntryKind::File || parts(session).any(|part| part.kind == EntryKind::Symlink) {
        return Verdict::NotClaimed;
    }
    let folders = || parts(session).filter(|part| part.kind == EntryKind::Folder);
    if folders().any(|part| !part.inside.is_some_and(|inside| inside.complete)) {
        return Verdict::NotClaimed;
    }
    if folders().any(|part| part.inside.is_some_and(|inside| inside.special)) {
        return Verdict::LeftOut(Reason::Special);
    }
    let not_yours = |part: &Candidate| {
        let facts = part.facts;
        !facts.owned_by_user
            || facts.system_immutable
            || facts.user_immutable
            || facts.restricted
            || part.inside.is_some_and(|inside| inside.foreign)
    };
    if parts(session).any(not_yours) {
        return Verdict::LeftOut(Reason::NotYours);
    }
    let Live::Known { sessions, .. } = live else { return Verdict::LeftOut(Reason::CannotTell) };
    if in_use || sessions.contains(&session.id) {
        return Verdict::Busy;
    }
    let span = u64::from(days).saturating_mul(SECONDS_PER_DAY);
    let Some((newest, age)) =
        newest(session).and_then(|newest| now.secs().checked_sub(newest.secs()).map(|age| (newest, age)))
    else {
        return Verdict::LeftOut(Reason::Recent);
    };
    if age <= span {
        return Verdict::Held { newest };
    }
    Verdict::Offered
}

/// The newest time of the session's parts: each part's modification and status change, and a folder's newest
/// change inside; `None` when none is known.
pub(crate) fn newest(session: &Session) -> Option<Timestamp> {
    parts(session)
        .flat_map(|part| [part.modified, part.changed, part.inside.and_then(|inside| inside.newest_change)])
        .flatten()
        .max()
}

/// The transcript, then the session's folder, then the folders kept for it elsewhere.
pub(crate) fn parts(session: &Session) -> impl Iterator<Item = &Candidate> {
    std::iter::once(&session.transcript).chain(&session.folder).chain(&session.keyed)
}

#[cfg(test)]
mod tests;
