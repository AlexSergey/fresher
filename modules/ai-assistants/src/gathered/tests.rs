use std::path::Path;

use fresher_core::{CancelToken, EntryFacts, EntryKind, Sizes};

use super::{Candidate, Gathered, Taken};
use crate::table::Place;

const ID: &str = "0a1b2c3d-4e5f-6789-abcd-ef0123456789";
const PROJECTS: &str = "/home/.claude/projects/-home-me-app";

fn candidate(place: Place, kind: EntryKind, path: &str) -> Candidate {
    Candidate {
        row: 0,
        place,
        path: Path::new(path).into(),
        kind,
        sizes: Sizes::ZERO,
        facts: EntryFacts::REMOVABLE,
        modified: None,
        changed: None,
        inside: None,
    }
}

fn taken(candidates: Vec<Candidate>) -> Taken {
    let gathered = Gathered::default();
    let token = CancelToken::new();
    for candidate in candidates {
        gathered.add(&token, candidate);
    }
    gathered.take(&token)
}

mod negative {
    use super::{EntryKind, ID, PROJECTS, Place, candidate, taken};

    #[test]
    fn names_that_are_not_sessions_are_dropped() {
        let upper = format!("{PROJECTS}/{}.jsonl", ID.to_uppercase());
        let short = format!("{PROJECTS}/{}.jsonl", ID.replacen('-', "", 1));
        let json = format!("{PROJECTS}/{ID}.json");
        let file_named_as_folder = format!("{PROJECTS}/{ID}");
        let mut all = vec![];
        for path in [format!("{PROJECTS}/memory"), format!("{PROJECTS}/notes.jsonl"), upper, short, json] {
            all.push(candidate(Place::Project, EntryKind::File, &path));
        }
        all.push(candidate(Place::Project, EntryKind::File, &file_named_as_folder));
        all.push(candidate(Place::Project, EntryKind::Folder, &format!("{PROJECTS}/memory")));
        all.push(candidate(Place::Project, EntryKind::Folder, &format!("{PROJECTS}/{ID}.jsonl")));

        let taken = taken(all);

        assert_eq!(taken.sessions, []);
        assert_eq!(taken.registry, []);
    }

    #[test]
    fn a_keyed_folder_without_a_transcript_is_dropped() {
        let all = vec![
            candidate(Place::Keyed(0), EntryKind::Folder, &format!("/home/.claude/file-history/{ID}")),
            candidate(Place::Project, EntryKind::Folder, &format!("{PROJECTS}/{ID}")),
        ];

        assert_eq!(taken(all).sessions, []);
    }

    #[test]
    fn a_session_folder_in_another_project_does_not_join() {
        let all = vec![
            candidate(Place::Project, EntryKind::File, &format!("{PROJECTS}/{ID}.jsonl")),
            candidate(Place::Project, EntryKind::Folder, &format!("/home/.claude/projects/-other/{ID}")),
        ];

        let taken = taken(all);

        assert_eq!(taken.sessions.len(), 1);
        assert_eq!(taken.sessions[0].folder, None);
    }

    #[test]
    fn an_id_with_two_transcripts_is_not_claimed() {
        let all = vec![
            candidate(Place::Project, EntryKind::File, &format!("{PROJECTS}/{ID}.jsonl")),
            candidate(Place::Project, EntryKind::File, &format!("/home/.claude/projects/-other/{ID}.jsonl")),
            candidate(Place::Project, EntryKind::Folder, &format!("{PROJECTS}/{ID}")),
            candidate(Place::Keyed(0), EntryKind::Folder, &format!("/home/.claude/file-history/{ID}")),
        ];

        assert_eq!(taken(all).sessions, []);
    }

    #[test]
    fn a_registry_file_not_ending_in_json_is_dropped() {
        let all = ["1400.abc.key", "1400.json.bak", "1400"]
            .map(|name| candidate(Place::Registry, EntryKind::File, &format!("/home/.claude/sessions/{name}")))
            .to_vec();

        let taken = taken(all);

        assert_eq!(taken.registry, []);
        assert_eq!(taken.odd_registry, Vec::<usize>::new());
    }

    #[test]
    fn a_json_registry_entry_not_named_by_digits_makes_its_row_odd() {
        for name in ["x.json", ".json", "-5.json", "99999999999.json", "14a0.JSON", "1400.JSON"] {
            let file = candidate(Place::Registry, EntryKind::File, &format!("/home/.claude/sessions/{name}"));

            let taken = taken(vec![file]);

            assert_eq!((taken.registry.as_slice(), taken.odd_registry.as_slice()), (&[][..], &[0][..]), "{name}");
        }
    }

    #[test]
    fn a_registry_entry_named_by_digits_that_is_not_a_file_makes_its_row_odd() {
        for kind in [EntryKind::Symlink, EntryKind::Folder, EntryKind::Other] {
            let entry = candidate(Place::Registry, kind, "/home/.claude/sessions/1400.json");

            let taken = taken(vec![entry]);

            assert_eq!((taken.registry.as_slice(), taken.odd_registry.as_slice()), (&[][..], &[0][..]), "{kind:?}");
        }
    }

    #[test]
    fn a_project_folder_that_is_not_a_link_is_not_recorded() {
        let all = vec![
            candidate(Place::ProjectFolder, EntryKind::Folder, PROJECTS),
            candidate(Place::ProjectFolder, EntryKind::File, "/home/.claude/projects/notes"),
        ];

        assert_eq!(taken(all).links, []);
    }
}

mod positive {
    use fresher_core::{CancelToken, EntryKind};

    use super::{Gathered, ID, PROJECTS, Place, candidate, taken};
    use crate::gathered::RegistryFile;

    #[test]
    fn a_session_gathers_its_folder_and_keyed_parts() {
        let transcript = candidate(Place::Project, EntryKind::File, &format!("{PROJECTS}/{ID}.jsonl"));
        let folder = candidate(Place::Project, EntryKind::Folder, &format!("{PROJECTS}/{ID}"));
        let history = candidate(Place::Keyed(0), EntryKind::Folder, &format!("/home/.claude/file-history/{ID}"));
        let env = candidate(Place::Keyed(1), EntryKind::Folder, &format!("/home/.claude/session-env/{ID}"));

        let taken = taken(vec![env.clone(), folder.clone(), history.clone(), transcript.clone()]);

        assert_eq!(taken.sessions.len(), 1);
        let session = &taken.sessions[0];
        assert_eq!((session.id.as_str(), session.project_folder.as_str()), (ID, "-home-me-app"));
        assert_eq!(session.transcript, transcript);
        assert_eq!(session.folder, Some(folder));
        assert_eq!(session.keyed, [history, env]);
    }

    #[test]
    fn a_registry_file_named_by_digits_is_kept_with_its_pid() {
        let file = candidate(Place::Registry, EntryKind::File, "/home/.claude/sessions/1400.json");

        assert_eq!(
            taken(vec![file]).registry,
            [RegistryFile { row: 0, pid: 1400, path: "/home/.claude/sessions/1400.json".into() }]
        );
    }

    #[test]
    fn a_session_folder_or_a_keyed_folder_that_is_a_link_stays_a_part() {
        let transcript = candidate(Place::Project, EntryKind::File, &format!("{PROJECTS}/{ID}.jsonl"));
        let folder = candidate(Place::Project, EntryKind::Symlink, &format!("{PROJECTS}/{ID}"));
        let history = candidate(Place::Keyed(0), EntryKind::Symlink, &format!("/home/.claude/file-history/{ID}"));

        let taken = taken(vec![transcript, folder.clone(), history.clone()]);

        assert_eq!(taken.sessions.len(), 1);
        assert_eq!(taken.sessions[0].folder, Some(folder));
        assert_eq!(taken.sessions[0].keyed, [history]);
    }

    #[test]
    fn a_project_folder_that_is_a_link_is_recorded_by_name() {
        let link = candidate(Place::ProjectFolder, EntryKind::Symlink, "/home/.claude/projects/-home-me-old");

        assert_eq!(taken(vec![link]).links, [(0, "-home-me-old".to_owned())]);
    }

    #[test]
    fn what_a_scan_cancelled_before_finish_left_is_not_given_to_the_next() {
        let gathered = Gathered::default();
        let transcript = candidate(Place::Project, EntryKind::File, &format!("{PROJECTS}/{ID}.jsonl"));
        gathered.add(&CancelToken::new(), transcript);

        assert_eq!(gathered.take(&CancelToken::new()).sessions, []);
    }
}
