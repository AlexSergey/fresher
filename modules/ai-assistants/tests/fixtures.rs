//! The ai-assistants module on its fixture homes: what it must not claim or must keep first, then what it must offer,
//! and its golden report.
//!
//! `UPDATE_GOLDEN=1 cargo nextest run -p fresher-module-ai-assistants` rewrites
//! `fixtures/golden/ai-assistants.json`; the diff is reviewed.

#[cfg(test)]
mod support;

use std::collections::BTreeMap;

use fresher_testing::ModuleRun;

/// How many items the run left out, by reason.
fn left_out(run: &ModuleRun) -> Vec<(&str, usize)> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for item in &run.left_out {
        *counts.entry(item.reason.as_str().trim_start_matches("ai-assistants.left-out.")).or_default() += 1;
    }
    counts.into_iter().collect()
}

mod negative {
    use fresher_core::{DangerLevel, Hold, ModuleOutcome, NewFinding, Timestamp};
    use fresher_testing::FIXTURE_NOW;

    use crate::left_out;
    use crate::support::{linked_in_use, never, old_no_processes, old_unknown_folder, recent};

    #[test]
    fn nothing_in_the_never_home_is_offered_or_left_out() {
        let (tree, run) = never();

        assert!(tree.canonical_root().join(".claude/settings.json").is_file());
        assert_eq!(run.findings, Vec::<NewFinding>::new());
        assert_eq!(left_out(&run), []);
        assert_eq!(run.outcome, ModuleOutcome::Completed);
    }

    /// The two of a known time are held back at High, carrying it; the one dated in the future stays left out.
    #[test]
    fn sessions_written_to_lately_are_never_offered_plainly() {
        let (_tree, run) = recent();

        assert_eq!(run.findings.len(), 2);
        for finding in &run.findings {
            assert_eq!(finding.hold(), Some(Hold::Recent), "{finding:?}");
            assert_eq!(finding.danger(), DangerLevel::High, "{finding:?}");
            assert_eq!(finding.reason().key().as_str(), "ai-assistants.left-out.recent", "{finding:?}");
            assert_eq!(finding.changed_after(), Some(Timestamp::from_secs(FIXTURE_NOW - 2 * 24 * 60 * 60)));
        }
        assert_eq!(left_out(&run), [("recent", 1)]);
    }

    #[test]
    fn a_process_of_an_unknown_folder_leaves_out_every_old_session_as_cannot_tell() {
        let (_tree, run) = old_unknown_folder();

        assert_eq!(run.findings, Vec::<NewFinding>::new());
        assert_eq!(left_out(&run), [("cannot-tell", 2)]);
    }

    #[test]
    fn an_unreadable_process_table_leaves_out_every_old_session_as_cannot_tell() {
        let (_tree, run) = old_no_processes();

        assert_eq!(run.findings, Vec::<NewFinding>::new());
        assert_eq!(left_out(&run), [("cannot-tell", 2)]);
    }

    #[test]
    fn a_socket_inside_or_a_lock_keeps_a_session_for_good() {
        let (_tree, run) = crate::support::kept();

        assert_eq!(run.findings, Vec::<NewFinding>::new());
        assert_eq!(left_out(&run), [("not-yours", 1), ("special", 1)]);
    }

    #[test]
    fn an_assistant_working_through_a_linked_project_folder_offers_no_session_and_says_nothing() {
        let (_tree, run) = linked_in_use();

        assert_eq!(run.findings, Vec::<NewFinding>::new());
        assert_eq!(left_out(&run), []);
    }
}

mod positive {
    use fresher_core::{DangerLevel, NewFinding, Removal, Subject, TextArg, Timestamp};
    use fresher_testing::{FIXTURE_NOW, ModuleRun};

    use crate::left_out;
    use crate::support::{
        busy, fixtures, kept, linked, linked_in_use, never, old, old_in_use, old_no_processes, old_unknown_folder,
        recent,
    };

    const SHOP: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
    const GONE: &str = "1b2c3d4e-5f6a-4b7c-9d8e-0f1a2b3c4d5e";

    fn find<'a>(run: &'a ModuleRun, session: &str) -> Option<&'a NewFinding> {
        run.findings.iter().find(|finding| finding.key().identity().ends_with(session))
    }

    #[test]
    fn the_old_home_offers_each_session_at_high_titled_by_its_project() {
        let (tree, run) = old();

        assert_eq!(run.findings.len(), 2);
        assert_eq!(left_out(&run), []);
        let shop = find(&run, SHOP).unwrap();
        let gone = find(&run, GONE).unwrap();
        for (finding, project, reason) in
            [(shop, "shop", "ai-assistants.reason.found"), (gone, "-Users-gone-proj", "ai-assistants.reason.not-found")]
        {
            assert_eq!(finding.category().as_str(), "ai-assistants.sessions");
            assert_eq!(finding.danger(), DangerLevel::High);
            assert_eq!(finding.title().args().get("project"), Some(&TextArg::Text(project.into())));
            assert_eq!(finding.title().args().get("assistant"), Some(&TextArg::Text("Claude Code".into())));
            assert_eq!(finding.reason().key().as_str(), reason);
            assert_eq!(finding.changed_after(), Some(Timestamp::from_secs(FIXTURE_NOW - 30 * 24 * 60 * 60)));
            assert!(matches!(finding.subject(), Subject::Path(path) if path.starts_with(tree.canonical_root())));
        }
        assert_eq!(
            shop.reason().args().get("path"),
            Some(&TextArg::Path(tree.canonical_root().join("home/work/shop")))
        );
    }

    #[test]
    fn a_session_goes_to_the_trash_with_its_folders_the_transcript_first() {
        let (tree, run) = old();

        let Removal::MoveTogether(parts) = find(&run, SHOP).unwrap().removal() else { unreachable!("one part only") };
        let parts = serde_json::to_value(parts).unwrap();
        let names: Vec<String> = parts
            .as_array()
            .unwrap()
            .iter()
            .map(|part| part.as_str().unwrap().trim_start_matches(tree.canonical_root().to_str().unwrap()).to_owned())
            .collect();
        assert_eq!(names.len(), 4, "{names:?}");
        assert!(names[0].ends_with(&format!("{SHOP}.jsonl")), "{names:?}");
        assert!(names[1].ends_with(&format!("/{SHOP}")), "{names:?}");
        assert_eq!(names[2], format!("/.claude/file-history/{SHOP}"));
        assert_eq!(names[3], format!("/.claude/session-env/{SHOP}"));
        let alone = find(&run, GONE).unwrap();
        let transcript = tree.canonical_root().join(format!(".claude/projects/-Users-gone-proj/{GONE}.jsonl"));
        assert_eq!(alone.removal(), &Removal::MoveToTrash(transcript.clone()));
        assert_eq!(alone.subject(), &Subject::Path(transcript));
    }

    #[test]
    fn an_assistant_working_in_the_shop_hides_its_sessions_and_the_other_project_stays_offered() {
        let (_tree, run) = old_in_use();

        assert_eq!(left_out(&run), []);
        assert_eq!(run.findings.len(), 1);
        assert!(find(&run, GONE).is_some());
    }

    #[test]
    fn the_busy_home_hides_the_open_session_and_the_ones_in_use_and_offers_the_other_project() {
        let (_tree, run) = busy();

        assert_eq!(left_out(&run), []);
        assert_eq!(run.findings.len(), 1);
        let offered = run.findings.first().unwrap();
        assert!(offered.key().identity().contains("-Users-gone-proj"));
    }

    #[test]
    fn with_nothing_running_the_linked_home_offers_its_sessions_but_not_the_links_or_a_linked_session_folder() {
        let (tree, run) = linked();

        assert_eq!(left_out(&run), []);
        let mut offered: Vec<_> = run.findings.iter().map(|finding| finding.key().identity().to_owned()).collect();
        offered.sort();
        assert_eq!(offered.len(), 2, "{offered:?}");
        assert!(offered.iter().any(|identity| identity.ends_with(SHOP)), "{offered:?}");
        assert!(offered.iter().any(|identity| identity.ends_with(GONE)), "{offered:?}");
        let link = tree.canonical_root().join(".claude/projects");
        for finding in &run.findings {
            let Subject::Path(path) = finding.subject() else { unreachable!("a session is a path") };
            assert!(path.starts_with(&link) && path.extension().is_some(), "{path:?}");
        }
    }

    /// The report of every run, by name. A project folder named after the temporary home is written as the token
    /// that laid it out, so the report does not depend on where the home was built.
    #[test]
    fn the_golden_report_matches() {
        let runs = [
            ("never", never()),
            ("recent", recent()),
            ("kept", kept()),
            ("old", old()),
            ("old-unknown-folder", old_unknown_folder()),
            ("old-no-processes", old_no_processes()),
            ("old-in-use", old_in_use()),
            ("busy", busy()),
            ("linked", linked()),
            ("linked-in-use", linked_in_use()),
        ];
        let mut report = serde_json::Map::new();
        for (name, (tree, run)) in &runs {
            let encoded: String = tree
                .canonical_root()
                .join("home/work/shop")
                .to_string_lossy()
                .chars()
                .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
                .collect();
            let text = run.golden().unwrap().replace(&encoded, "{dashed:home/work/shop}");
            report.insert((*name).into(), serde_json::from_str(&text).unwrap());
        }
        let report = serde_json::to_string_pretty(&report).unwrap() + "\n";
        let golden = fixtures().join("golden/ai-assistants.json");

        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::write(&golden, &report).unwrap();
        }
        assert_eq!(report, std::fs::read_to_string(&golden).unwrap());
    }
}
