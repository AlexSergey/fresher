//! The ai-assistants module end to end: a fixture sandbox's home with three old sessions of Claude Code (one of a
//! found project with its session folder, file snapshots and environment folder, two of a project that is gone, one
//! of them 20 days old and the other 40, as old as the shop's) beside what is never a session; the real scanner (its reader seen through the
//! facts lens), the module, the real settings file, scan cache and journal, and the real `DiskCleaner` reaching only
//! inside the sandbox, with a fake Trash. The processes are scripted per flow; the clock stands at `FIXTURE_NOW`. A
//! write after the scan is made with an explicit modification time, never the wall clock.

#[cfg(test)]
#[expect(dead_code, reason = "the ai-assistants flows write no golden file")]
mod support;

#[cfg(test)]
#[path = "support/tree.rs"]
mod tree;

#[cfg(test)]
#[path = "ai_assistants_home/mod.rs"]
mod flow;

#[cfg(test)]
mod flows {
    use std::collections::BTreeMap;
    use std::fs::{self, OpenOptions};
    use std::io::Write as _;
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime};

    use fresher_core::{
        DangerLevel, FindingOrder, FindingSet, FindingsQuery, ItemOutcome, PutBackOutcome, SkipReason, Subject,
        WorkingFolder,
    };
    use fresher_testing::FIXTURE_NOW;

    use crate::flow::{Flow, SESSIONS, assistant, left_out, select_sessions};
    use crate::tree::contents;

    const SHOP: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
    const GONE: &str = "home/.claude/projects/-Users-gone-proj/1b2c3d4e-5f6a-4b7c-9d8e-0f1a2b3c4d5e.jsonl";
    /// The session 20 days old.
    const LATER: &str = "home/.claude/projects/-Users-gone-proj/2c3d4e5f-6a7b-4c8d-8e9f-1a2b3c4d5e6f.jsonl";
    /// The shop session's file snapshots and environment folder.
    const SNAPSHOTS: &str = "home/.claude/file-history/0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
    const ENVIRONMENT: &str = "home/.claude/session-env/0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
    /// What is never a session, all 30 days old.
    const NEVER: [&str; 11] = [
        "home/.claude/settings.json",
        "home/.claude/CLAUDE.md",
        "home/.claude/history.jsonl",
        "home/.claude/projects/-Users-gone-proj/memory/notes.md",
        "home/.claude/projects/-Users-gone-proj/notes.jsonl",
        "home/.claude/skills/a/SKILL.md",
        "home/.claude/paste-cache/0a.txt",
        "home/.claude/shell-snapshots/snapshot-zsh-1-x.sh",
        "home/.claude/sessions/4242.json",
        "home/.claude/0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d.jsonl",
        "home/work/shop/package.json",
    ];

    /// The shop's project folder in the assistant's `projects`: the project's path with every character that is not
    /// an ASCII letter or digit written `-`.
    fn shop_projects(flow: &Flow) -> String {
        let dashed: String = flow
            .path("home/work/shop")
            .to_string_lossy()
            .chars()
            .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
            .collect();
        format!("home/.claude/projects/{dashed}")
    }

    fn shop_transcript(flow: &Flow) -> String {
        format!("{}/{SHOP}.jsonl", shop_projects(flow))
    }

    fn shop_folder(flow: &Flow) -> String {
        format!("{}/{SHOP}", shop_projects(flow))
    }

    fn subagent(flow: &Flow) -> String {
        format!("{}/subagents/agent-a.jsonl", shop_folder(flow))
    }

    /// The shop session's parts: its transcript first, then its folder, its file snapshots, its environment folder.
    fn shop_parts(flow: &Flow) -> Vec<String> {
        vec![shop_transcript(flow), shop_folder(flow), SNAPSHOTS.to_owned(), ENVIRONMENT.to_owned()]
    }

    /// The files of the three sessions.
    fn session_files(flow: &Flow) -> Vec<String> {
        let files = [shop_transcript(flow), subagent(flow), format!("{SNAPSHOTS}/a@v1")];
        files.into_iter().chain([GONE, LATER].map(str::to_owned)).collect()
    }

    /// The findings of the module, by their subject: the three sessions' transcripts, sorted.
    fn all_sessions(flow: &Flow) -> Vec<(String, String)> {
        let mut found: Vec<(String, String)> =
            [shop_transcript(flow), GONE.to_owned(), LATER.to_owned()].map(|path| (SESSIONS.to_owned(), path)).into();
        found.sort();
        found
    }

    fn bytes_of(flow: &Flow, paths: &[String]) -> BTreeMap<PathBuf, Vec<u8>> {
        paths.iter().map(|path| (flow.path(path), fs::read(flow.path(path)).unwrap())).collect()
    }

    /// The bytes of every file under the fake Trash, sorted: what went there, whatever the numbering of its names.
    fn trashed_bytes(flow: &Flow) -> Vec<Vec<u8>> {
        let mut bytes: Vec<Vec<u8>> = contents(&flow.sandbox.trash()).into_values().collect();
        bytes.sort();
        bytes
    }

    /// The paths the journal's item records moved, relative to the sandbox, sorted.
    fn journaled(flow: &Flow) -> Vec<String> {
        let mut paths: Vec<String> = flow
            .journal()
            .iter()
            .filter(|record| record["type"] == "item")
            .flat_map(|record| record["trashed"].as_array().cloned().unwrap_or_default())
            .filter_map(|trashed| trashed["original"].as_str().map(|path| flow.relative_path(path.as_ref())))
            .collect();
        paths.sort();
        paths
    }

    /// Appends to the file `relative` and dates it a day before `FIXTURE_NOW`: a write after the scan, whose newest
    /// time was 40 days back.
    fn write_after_the_scan(flow: &Flow, relative: &str) {
        let mut file = OpenOptions::new().append(true).open(flow.path(relative)).unwrap();
        file.write_all(b"{\"later\":true}\n").unwrap();
        file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(FIXTURE_NOW - 24 * 60 * 60)).unwrap();
    }

    /// Cleans every session offered to the Trash and gives how each ended.
    fn clean_everything(flow: &Flow) -> Vec<(String, ItemOutcome)> {
        let view = flow.engine.prepare_cleanup(&select_sessions()).unwrap();
        let (_, cleaned) = flow.clean(&view);
        flow.outcomes(&view, &cleaned)
    }

    /// Each of `paths` with `outcome`, sorted.
    fn ended(paths: &[String], outcome: &ItemOutcome) -> Vec<(String, ItemOutcome)> {
        let mut ended: Vec<(String, ItemOutcome)> = paths.iter().map(|path| (path.clone(), outcome.clone())).collect();
        ended.sort_by(|a, b| a.0.cmp(&b.0));
        ended
    }

    /// A transcript appended to after the scan is skipped `Changed` when the cleanup acts and stays with its write;
    /// the other sessions move.
    pub(crate) fn a_transcript_written_after_the_scan_is_skipped_changed() {
        let flow = Flow::new();
        flow.scan();
        write_after_the_scan(&flow, GONE);
        let written = fs::read(flow.path(GONE)).unwrap();
        let moved = [shop_transcript(&flow), subagent(&flow), format!("{SNAPSHOTS}/a@v1"), LATER.to_owned()];
        let mut moved: Vec<Vec<u8>> = bytes_of(&flow, &moved).into_values().collect();
        moved.sort();

        let outcomes = clean_everything(&flow);

        let changed = ItemOutcome::Skipped { reason: SkipReason::Changed };
        let mut expected = ended(&[shop_transcript(&flow), LATER.to_owned()], &ItemOutcome::Moved);
        expected.push((GONE.to_owned(), changed));
        expected.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(outcomes, expected);
        assert_eq!(fs::read(flow.path(GONE)).unwrap(), written, "the transcript stays with its write");
        let trashed = trashed_bytes(&flow);
        assert_eq!(trashed, moved, "the Trash holds the moved sessions' files only");
        assert!(!trashed.contains(&written), "the Trash holds nothing of the changed session");
    }

    /// A file of the shop session's folder written after the scan skips the whole session `Changed`: none of its
    /// parts moves.
    pub(crate) fn a_session_folder_written_after_the_scan_moves_no_part() {
        let flow = Flow::new();
        flow.scan();
        write_after_the_scan(&flow, &subagent(&flow));
        let files = [shop_transcript(&flow), subagent(&flow), format!("{SNAPSHOTS}/a@v1")];
        let before = bytes_of(&flow, &files);

        let outcomes = clean_everything(&flow);

        let changed = ItemOutcome::Skipped { reason: SkipReason::Changed };
        let mut expected = ended(&[GONE.to_owned(), LATER.to_owned()], &ItemOutcome::Moved);
        expected.push((shop_transcript(&flow), changed));
        expected.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(outcomes, expected);
        assert!(shop_parts(&flow).iter().all(|part| flow.path(part).exists()), "every part stays");
        assert_eq!(bytes_of(&flow, &files), before);
        assert_eq!(contents(&flow.sandbox.trash()).len(), 2, "only the other two transcripts moved");
    }

    /// An assistant working in the shop keeps its session without a word (nothing is left out); a cleanup of
    /// everything offered leaves every part of it.
    pub(crate) fn a_session_of_a_project_an_assistant_works_in_is_never_offered() {
        let flow = Flow::running(|sandbox| vec![assistant(7, WorkingFolder::At(sandbox.join("home/work/shop")))]);
        let events = flow.scan();

        assert_eq!(left_out(&events), Vec::<(String, u32)>::new());
        let others = vec![(SESSIONS.to_owned(), GONE.to_owned()), (SESSIONS.to_owned(), LATER.to_owned())];
        assert_eq!(flow.findings(), others);
        let files = [shop_transcript(&flow), subagent(&flow), format!("{SNAPSHOTS}/a@v1")];
        let before = bytes_of(&flow, &files);
        let outcomes = clean_everything(&flow);
        assert_eq!(outcomes, ended(&[GONE.to_owned(), LATER.to_owned()], &ItemOutcome::Moved));
        assert!(shop_parts(&flow).iter().all(|part| flow.path(part).exists()), "the shop session stays");
        assert_eq!(bytes_of(&flow, &files), before, "the shop session stays byte for byte");
    }

    /// An assistant process whose working folder cannot be read: every session is left out `cannot-tell`.
    pub(crate) fn nothing_of_the_assistant_is_offered_when_its_folder_cannot_be_read() {
        let flow = Flow::running(|_| vec![assistant(7, WorkingFolder::Unknown)]);

        let events = flow.scan();

        assert_eq!(flow.findings(), Vec::<(String, String)>::new());
        assert_eq!(left_out(&events), [("ai-assistants.left-out.cannot-tell".to_owned(), 3)]);
    }

    /// A cleanup of everything offered leaves every place that is never a session, byte for byte.
    pub(crate) fn the_never_offered_places_stay_after_a_cleanup_of_everything() {
        let flow = Flow::new();
        flow.scan();
        let never: Vec<String> = NEVER.map(str::to_owned).into();
        let before = bytes_of(&flow, &never);

        let outcomes = clean_everything(&flow);

        assert_eq!(outcomes.len(), 3);
        assert!(outcomes.iter().all(|(_, outcome)| *outcome == ItemOutcome::Moved), "{outcomes:?}");
        assert_eq!(bytes_of(&flow, &never), before, "nothing never offered is touched");
        assert!(flow.path("home/work/shop").is_dir());
    }

    /// A confirmed cleanup moves each old session to the Trash at High: the shop's with its folder, its file snapshots
    /// and its environment folder; the journal names every part.
    pub(crate) fn an_old_session_goes_to_the_trash_with_its_folder_snapshots_and_environment() {
        let flow = Flow::new();
        let events = flow.scan();
        assert_eq!(flow.findings(), all_sessions(&flow));
        assert_eq!(left_out(&events), []);
        let mut before: Vec<Vec<u8>> = bytes_of(&flow, &session_files(&flow)).into_values().collect();
        before.sort();
        let view = flow.engine.prepare_cleanup(&select_sessions()).unwrap();
        assert_eq!((view.summary.count, view.summary.highest), (3, DangerLevel::High));

        let (_, cleaned) = flow.clean(&view);

        let outcomes = flow.outcomes(&view, &cleaned);
        let transcripts: Vec<String> = all_sessions(&flow).into_iter().map(|(_, path)| path).collect();
        assert_eq!(outcomes, ended(&transcripts, &ItemOutcome::Moved));
        assert!(shop_parts(&flow).iter().all(|part| !flow.path(part).exists()), "every part moved");
        assert_eq!(trashed_bytes(&flow), before, "every file is in the Trash");
        let mut parts = shop_parts(&flow);
        parts.extend([GONE.to_owned(), LATER.to_owned()]);
        parts.sort();
        assert_eq!(journaled(&flow), parts);
    }

    /// Put back returns every part of every session to its place byte for byte and empties the Trash.
    pub(crate) fn an_old_session_is_put_back_whole() {
        let flow = Flow::new();
        flow.scan();
        let before = bytes_of(&flow, &session_files(&flow));
        let view = flow.engine.prepare_cleanup(&select_sessions()).unwrap();
        let (cleanup, _) = flow.clean(&view);
        assert!(!flow.path(ENVIRONMENT).exists());

        let back = flow.engine.put_back(cleanup, None).unwrap();

        assert_eq!(back.items.len(), 3);
        assert!(back.items.iter().all(|item| item.outcome == PutBackOutcome::PutBack), "{back:?}");
        assert_eq!(bytes_of(&flow, &session_files(&flow)), before, "put back byte for byte");
        assert!(shop_parts(&flow).iter().all(|part| flow.path(part).exists()), "every part is back");
        assert!(flow.path(ENVIRONMENT).is_dir());
        assert_eq!(fs::read_dir(flow.sandbox.trash()).unwrap().count(), 0);
    }

    /// The sessions held back, as category and transcript relative to the sandbox, sorted; each is checked to be High.
    fn held(flow: &Flow) -> Vec<(String, String)> {
        let query = FindingsQuery::new(None, None, FindingOrder::Found, 0, 1000).of_set(FindingSet::HeldBack);
        let page = flow.engine.findings(&query).unwrap();
        let mut held: Vec<(String, String)> = page
            .findings
            .iter()
            .map(|finding| {
                let finding = finding.finding();
                assert_eq!(finding.danger(), DangerLevel::High);
                let Subject::Path(path) = finding.subject() else { unreachable!("a session is a path") };
                (finding.category().as_str().to_owned(), flow.relative_path(path))
            })
            .collect();
        held.sort();
        held
    }

    /// The session 20 days old is offered at 14 days and held back at 30, in no plan of the whole category.
    pub(crate) fn the_day_setting_moves_the_threshold() {
        let flow = Flow::new();
        flow.set_days(14);
        flow.scan();
        assert!(flow.findings().iter().any(|(_, path)| path == LATER));
        flow.set_days(30);

        let events = flow.scan();

        let without: Vec<(String, String)> =
            all_sessions(&flow).into_iter().filter(|(_, path)| path != LATER).collect();
        assert_eq!(flow.findings(), without);
        assert_eq!(held(&flow), [(SESSIONS.to_owned(), LATER.to_owned())]);
        assert_eq!(left_out(&events), []);
        let view = flow.engine.prepare_cleanup(&select_sessions()).unwrap();
        assert_eq!(view.summary.count, 2, "the held session is not planned");
        let settings = fs::read_to_string(flow.sandbox.data_folder().join("settings.json")).unwrap();
        assert!(settings.contains("ai-assistants.older-than-days"), "{settings}");
    }
}

mod negative {
    use crate::flows;

    #[test]
    fn a_transcript_written_after_the_scan_is_skipped_changed() {
        flows::a_transcript_written_after_the_scan_is_skipped_changed();
    }

    #[test]
    fn a_session_folder_written_after_the_scan_moves_no_part() {
        flows::a_session_folder_written_after_the_scan_moves_no_part();
    }

    #[test]
    fn a_session_of_a_project_an_assistant_works_in_is_never_offered() {
        flows::a_session_of_a_project_an_assistant_works_in_is_never_offered();
    }

    #[test]
    fn nothing_of_the_assistant_is_offered_when_its_folder_cannot_be_read() {
        flows::nothing_of_the_assistant_is_offered_when_its_folder_cannot_be_read();
    }

    #[test]
    fn the_never_offered_places_stay_after_a_cleanup_of_everything() {
        flows::the_never_offered_places_stay_after_a_cleanup_of_everything();
    }
}

mod positive {
    use crate::flows;

    #[test]
    fn an_old_session_goes_to_the_trash_with_its_folder_snapshots_and_environment() {
        flows::an_old_session_goes_to_the_trash_with_its_folder_snapshots_and_environment();
    }

    #[test]
    fn an_old_session_is_put_back_whole() {
        flows::an_old_session_is_put_back_whole();
    }

    #[test]
    fn the_day_setting_moves_the_threshold() {
        flows::the_day_setting_moves_the_threshold();
    }
}
