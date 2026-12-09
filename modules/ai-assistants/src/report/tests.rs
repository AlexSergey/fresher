use std::path::{Path, PathBuf};

use fresher_core::{
    ByteSize, CategoryDescriptor, CategoryId, DangerLevel, EntryFacts, EntryKind, FindingSink, Hold, Inside,
    LeftOutItem, ModuleId, NewFinding, Parts, Removal, Sizes, Subject, Text, TextArg, TextKey, Timestamp,
};

use super::Report;
use crate::decide::{Reason, Verdict};
use crate::gathered::{Candidate, Session};
use crate::project::Project;
use crate::session_id::SessionId;
use crate::table::{Place, Table};

const ID: &str = "0a1b2c3d-4e5f-6789-abcd-ef0123456789";
const PROJECT: &str = "/home/.claude/projects/-home-me-app";
const NOW: u64 = 2_000_000_000;
const WRITTEN: u64 = 1_000_000_000;

#[derive(Default)]
struct Sink {
    findings: Vec<NewFinding>,
    left_out: Vec<LeftOutItem>,
}

impl FindingSink for Sink {
    fn push(&mut self, finding: NewFinding) {
        self.findings.push(finding);
    }

    fn left_out(&mut self, left_out: LeftOutItem) {
        self.left_out.push(left_out);
    }
}

fn report_category() -> CategoryDescriptor {
    let id = ModuleId::new("ai-assistants").unwrap();
    CategoryDescriptor::new(CategoryId::new(id, "ai-assistants.sessions").unwrap(), DangerLevel::High)
}

fn report() -> Report {
    Report::new(report_category()).unwrap()
}

fn part(kind: EntryKind, path: String, bytes: u64, written: u64) -> Candidate {
    let time = Some(Timestamp::from_secs(written));
    let inside = (kind == EntryKind::Folder).then_some(Inside { newest_change: time, ..Inside::EMPTY });
    Candidate {
        row: 0,
        place: Place::Project,
        path: PathBuf::from(path),
        kind,
        sizes: Sizes::complete(ByteSize::new(bytes), ByteSize::new(bytes)),
        facts: EntryFacts::REMOVABLE,
        modified: time,
        changed: time,
        inside,
    }
}

fn transcript() -> PathBuf {
    PathBuf::from(format!("{PROJECT}/{ID}.jsonl"))
}

/// A session with its transcript, its folder and its file snapshots, of 1, 2 and 4 bytes; the snapshots are the newest.
fn session() -> Session {
    Session {
        row: 0,
        id: SessionId::parse(ID).unwrap(),
        project_folder: "-home-me-app".into(),
        transcript: part(EntryKind::File, format!("{PROJECT}/{ID}.jsonl"), 1, WRITTEN),
        folder: Some(part(EntryKind::Folder, format!("{PROJECT}/{ID}"), 2, WRITTEN)),
        keyed: vec![part(EntryKind::Folder, format!("/home/.claude/file-history/{ID}"), 4, WRITTEN + 60)],
    }
}

/// The one item of `items`.
fn one<T: std::fmt::Debug>(items: &[T]) -> &T {
    assert_eq!(items.len(), 1, "{items:?}");
    items.first().unwrap()
}

fn found() -> Project {
    Project::Found { path: PathBuf::from("/home/me/app") }
}

fn tell(session: &Session, project: &Project, verdict: Verdict) -> Sink {
    let table = Table::shipped().unwrap();
    let mut sink = Sink::default();
    report().tell(&table.rows()[0], session, project, verdict, Timestamp::from_secs(NOW), &mut sink);
    sink
}

mod negative {
    use super::*;

    #[test]
    fn a_busy_session_says_nothing() {
        let sink = tell(&session(), &found(), Verdict::Busy);

        assert_eq!(sink.findings.len(), 0);
        assert_eq!(sink.left_out.len(), 0);
    }

    #[test]
    fn a_recent_item_is_never_offered_plainly() {
        let held = Verdict::Held { newest: Timestamp::from_secs(WRITTEN + 60) };

        let sink = tell(&session(), &found(), held);

        assert_eq!(sink.left_out.len(), 0);
        let finding = one(&sink.findings);
        assert_eq!(finding.hold(), Some(Hold::Recent));
        assert_eq!(finding.danger(), DangerLevel::High);
        assert_eq!(finding.changed_after(), Some(Timestamp::from_secs(WRITTEN + 60)));
    }

    #[test]
    fn a_recent_session_that_cannot_be_offered_stays_left_out() {
        let mut overflowing = session();
        overflowing.transcript.sizes = Sizes::complete(ByteSize::new(u64::MAX), ByteSize::new(u64::MAX));
        let held = Verdict::Held { newest: Timestamp::from_secs(WRITTEN + 60) };

        for sink in [tell(&session(), &found(), Verdict::LeftOut(Reason::Recent)), tell(&overflowing, &found(), held)] {
            assert_eq!(sink.findings.len(), 0);
            assert_eq!(one(&sink.left_out).reason.as_str(), "ai-assistants.left-out.recent");
        }
    }

    #[test]
    fn a_left_out_session_carries_its_projects_title() {
        let sink = tell(&session(), &found(), Verdict::LeftOut(Reason::Recent));

        assert_eq!(sink.findings.len(), 0);
        let item = one(&sink.left_out);
        assert_eq!(item.reason.as_str(), "ai-assistants.left-out.recent");
        assert_eq!(item.path, transcript());
        assert_eq!(item.sizes.logical, ByteSize::new(7));
        assert_eq!(item.title.key().as_str(), "ai-assistants.title");
        assert_eq!(item.title.args().get("project"), Some(&TextArg::Text("app".into())));
        assert_eq!(item.title.args().get("assistant"), Some(&TextArg::Text("Claude Code".into())));
        assert_eq!(item.title.args().get("date"), Some(&TextArg::Date(Timestamp::from_secs(WRITTEN + 60))));
    }
}

mod positive {
    use super::*;

    #[test]
    fn an_offered_session_moves_its_parts_together_transcript_first() {
        let sink = tell(&session(), &found(), Verdict::Offered);

        assert_eq!(sink.left_out.len(), 0);
        let finding = one(&sink.findings);
        let parts = Parts::new(vec![
            transcript(),
            PathBuf::from(format!("{PROJECT}/{ID}")),
            PathBuf::from(format!("/home/.claude/file-history/{ID}")),
        ])
        .unwrap();
        assert_eq!(finding.removal(), &Removal::MoveTogether(parts));
        assert_eq!(finding.subject(), &Subject::Path(transcript()));
        assert_eq!(finding.sizes().logical, ByteSize::new(7));
        assert_eq!(finding.key().identity(), format!("claude-code/-home-me-app/{ID}"));
    }

    #[test]
    fn a_recent_item_is_held_at_high_with_its_time() {
        let newest = Timestamp::from_secs(WRITTEN + 60);

        let sink = tell(&session(), &found(), Verdict::Held { newest });

        assert_eq!(sink.left_out.len(), 0);
        let offered = tell(&session(), &found(), Verdict::Offered);
        let offered = one(&offered.findings);
        let reason = Text::new(TextKey::new("ai-assistants.left-out.recent").unwrap());
        let expected = NewFinding::new(
            &report_category(),
            offered.key().identity(),
            offered.subject().clone(),
            offered.sizes(),
            offered.title().clone(),
            reason,
            offered.removal().clone(),
        )
        .held(Hold::Recent, newest);
        assert_eq!(one(&sink.findings), &expected);
        assert_eq!(expected.danger(), DangerLevel::High);
        assert_eq!(expected.changed_after(), Some(newest));
    }

    #[test]
    fn a_lone_transcript_moves_to_the_trash() {
        let mut lone = session();
        lone.folder = None;
        lone.keyed.clear();

        let sink = tell(&lone, &found(), Verdict::Offered);

        let finding = one(&sink.findings);
        assert_eq!(finding.removal(), &Removal::MoveToTrash(transcript()));
        assert_eq!(finding.sizes().logical, ByteSize::new(1));
    }

    #[test]
    fn the_finding_carries_the_newest_time_as_its_bound() {
        let sink = tell(&session(), &found(), Verdict::Offered);

        let finding = one(&sink.findings);
        assert_eq!(finding.changed_after(), Some(Timestamp::from_secs(WRITTEN + 60)));
        assert_eq!(finding.reason().args().get("date"), Some(&TextArg::Date(Timestamp::from_secs(WRITTEN + 60))));
    }

    #[test]
    fn a_found_project_names_its_path_and_a_missing_one_its_name() {
        let sink = tell(&session(), &found(), Verdict::Offered);
        let finding = one(&sink.findings);
        assert_eq!(finding.reason().key().as_str(), "ai-assistants.reason.found");
        assert_eq!(finding.reason().args().get("path"), Some(&TextArg::Path(Path::new("/home/me/app").into())));

        let missing = Project::NotFound { name: "Desktop-app".into() };
        let sink = tell(&session(), &missing, Verdict::Offered);
        let finding = one(&sink.findings);
        assert_eq!(finding.reason().key().as_str(), "ai-assistants.reason.not-found");
        assert_eq!(finding.reason().args().get("name"), Some(&TextArg::Text("Desktop-app".into())));
        assert_eq!(finding.reason().args().get("assistant"), Some(&TextArg::Text("Claude Code".into())));
        assert_eq!(finding.title().args().get("project"), Some(&TextArg::Text("Desktop-app".into())));
    }
}
