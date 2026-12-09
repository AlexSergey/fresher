use std::collections::BTreeSet;
use std::path::Path;

use fresher_core::{EntryFacts, EntryKind, Inside, Sizes, Timestamp};

use super::{Reason, Verdict, decide};
use crate::gathered::{Candidate, Session};
use crate::live::Live;
use crate::session_id::SessionId;
use crate::table::Place;

const ID: &str = "0a1b2c3d-4e5f-6789-abcd-ef0123456789";
const PROJECT: &str = "/home/.claude/projects/-home-me-app";
const DAY: u64 = 24 * 60 * 60;
const NOW: u64 = 1_000 * DAY;
const DAYS: u32 = 14;

fn at(days_ago: u64) -> Timestamp {
    Timestamp::from_secs(NOW - days_ago * DAY)
}

fn part(place: Place, kind: EntryKind, path: &str, modified: Option<Timestamp>) -> Candidate {
    let inside = (kind == EntryKind::Folder).then_some(Inside { newest_change: modified, ..Inside::EMPTY });
    Candidate {
        row: 0,
        place,
        path: Path::new(path).into(),
        kind,
        sizes: Sizes::ZERO,
        facts: EntryFacts::REMOVABLE,
        modified,
        changed: modified,
        inside,
    }
}

/// A session whose every part was last written `days_ago` days before `NOW`: its transcript, its folder and its file
/// snapshots.
fn session(days_ago: u64) -> Session {
    let time = Some(at(days_ago));
    Session {
        row: 0,
        id: SessionId::parse(ID).unwrap(),
        project_folder: "-home-me-app".into(),
        transcript: part(Place::Project, EntryKind::File, &format!("{PROJECT}/{ID}.jsonl"), time),
        folder: Some(part(Place::Project, EntryKind::Folder, &format!("{PROJECT}/{ID}"), time)),
        keyed: vec![part(Place::Keyed(0), EntryKind::Folder, &format!("/home/.claude/file-history/{ID}"), time)],
    }
}

fn idle() -> Live {
    Live::Known { sessions: BTreeSet::new(), folders: BTreeSet::new() }
}

fn verdict(session: &Session) -> Verdict {
    decide(session, &idle(), false, Timestamp::from_secs(NOW), DAYS)
}

mod negative {
    use super::*;

    #[test]
    fn a_transcript_that_is_a_link_is_not_claimed() {
        let mut link = session(30);
        link.transcript.kind = EntryKind::Symlink;
        assert_eq!(verdict(&link), Verdict::NotClaimed);
        let mut keyed_link = session(30);
        keyed_link.keyed[0].kind = EntryKind::Symlink;
        assert_eq!(verdict(&keyed_link), Verdict::NotClaimed);
        let mut folder_link = session(30);
        let folder = folder_link.folder.as_mut().unwrap();
        (folder.kind, folder.inside) = (EntryKind::Symlink, None);
        assert_eq!(verdict(&folder_link), Verdict::NotClaimed);
    }

    #[test]
    fn a_session_folder_not_read_in_full_is_not_claimed() {
        let mut partly = session(30);
        partly.folder.as_mut().unwrap().inside.as_mut().unwrap().complete = false;
        assert_eq!(verdict(&partly), Verdict::NotClaimed);
        let mut unknown = session(30);
        unknown.keyed[0].inside = None;
        assert_eq!(verdict(&unknown), Verdict::NotClaimed);
    }

    #[test]
    fn a_socket_inside_is_left_out_special() {
        let mut special = session(30);
        special.keyed[0].inside.as_mut().unwrap().special = true;
        assert_eq!(verdict(&special), Verdict::LeftOut(Reason::Special));
    }

    #[test]
    fn a_part_not_yours_is_left_out() {
        let mut foreign = session(30);
        foreign.folder.as_mut().unwrap().inside.as_mut().unwrap().foreign = true;
        assert_eq!(verdict(&foreign), Verdict::LeftOut(Reason::NotYours));
        let mut locked = session(30);
        locked.transcript.facts.user_immutable = true;
        assert_eq!(verdict(&locked), Verdict::LeftOut(Reason::NotYours));
        let mut others = session(30);
        others.keyed[0].facts.owned_by_user = false;
        assert_eq!(verdict(&others), Verdict::LeftOut(Reason::NotYours));
    }

    #[test]
    fn cannot_tell_leaves_every_session_out() {
        let now = Timestamp::from_secs(NOW);
        assert_eq!(decide(&session(300), &Live::CannotTell, false, now, DAYS), Verdict::LeftOut(Reason::CannotTell));
    }

    #[test]
    fn an_open_session_is_kept_without_a_word() {
        let open = Live::Known { sessions: [SessionId::parse(ID).unwrap()].into(), folders: BTreeSet::new() };
        let now = Timestamp::from_secs(NOW);
        assert_eq!(decide(&session(300), &open, false, now, DAYS), Verdict::Busy);
    }

    #[test]
    fn a_session_of_a_project_in_use_is_kept_without_a_word() {
        let now = Timestamp::from_secs(NOW);
        assert_eq!(decide(&session(300), &idle(), true, now, DAYS), Verdict::Busy);
    }

    #[test]
    fn a_session_written_within_the_days_is_held_by_its_newest_time() {
        assert_eq!(verdict(&session(3)), Verdict::Held { newest: at(3) });
        let mut one_part = session(30);
        one_part.keyed[0].inside.as_mut().unwrap().newest_change = Some(at(2));
        assert_eq!(verdict(&one_part), Verdict::Held { newest: at(2) });
    }

    #[test]
    fn a_recent_item_of_unknown_time_stays_left_out() {
        let mut future = session(30);
        future.transcript.changed = Some(Timestamp::from_secs(NOW + DAY));
        let mut future_inside = session(3);
        future_inside.keyed[0].inside.as_mut().unwrap().newest_change = Some(Timestamp::from_secs(NOW + 60));
        let mut timeless = session(3);
        timeless.folder = None;
        timeless.keyed.clear();
        timeless.transcript.modified = None;
        timeless.transcript.changed = None;

        for session in [future, future_inside, timeless] {
            assert_eq!(verdict(&session), Verdict::LeftOut(Reason::Recent), "{session:?}");
        }
    }

    #[test]
    fn a_session_without_a_time_is_recent() {
        let mut timeless = session(30);
        timeless.folder = None;
        timeless.keyed.clear();
        timeless.transcript.modified = None;
        timeless.transcript.changed = None;
        assert_eq!(verdict(&timeless), Verdict::LeftOut(Reason::Recent));
    }

    #[test]
    fn the_day_boundary_is_held() {
        assert_eq!(verdict(&session(u64::from(DAYS))), Verdict::Held { newest: at(u64::from(DAYS)) });
    }
}

mod positive {
    use super::*;

    #[test]
    fn an_old_idle_session_is_offered() {
        assert_eq!(verdict(&session(300)), Verdict::Offered);
        let mut lone = session(300);
        lone.folder = None;
        lone.keyed.clear();
        assert_eq!(verdict(&lone), Verdict::Offered);
    }

    #[test]
    fn fifteen_days_is_offered_at_fourteen() {
        assert_eq!(verdict(&session(15)), Verdict::Offered);
    }
}
