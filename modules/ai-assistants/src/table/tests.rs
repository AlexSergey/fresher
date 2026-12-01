use fresher_core::{Claim, KnownFolder, Pattern};

use super::{Place, Table, TableError};

fn row(edit: impl Fn(String) -> String) -> String {
    edit(
        r#"[[assistant]]
id = "claude-code"
name = "Claude Code"
folder = "home"
root = ".claude"
processes = ["claude"]
registry = "sessions"
projects = "projects"
keyed = ["file-history"]
"#
        .into(),
    )
}

mod negative {
    use super::{Table, TableError, row};

    #[test]
    fn a_row_with_an_unknown_key_is_refused() {
        let text = row(|text| text + "colour = \"red\"\n");

        assert!(matches!(Table::parse(&text), Err(TableError::Format(_))));
    }

    #[test]
    fn a_row_without_processes_is_refused() {
        let text = row(|text| text.replace(r#"["claude"]"#, "[]"));

        assert_eq!(Table::parse(&text), Err(TableError::NoProcess { id: "claude-code".into() }));
    }

    #[test]
    fn a_row_path_that_climbs_is_refused() {
        for bad in ["..", ".", "", "a/b"] {
            let text = row(|text| text.replace(r#"root = ".claude""#, &format!("root = \"{bad}\"")));

            assert!(matches!(Table::parse(&text), Err(TableError::BadPart { .. })), "{bad:?}");
        }
    }

    #[test]
    fn an_unknown_folder_an_empty_table_and_a_repeated_id_are_refused() {
        let unknown = row(|text| text.replace("\"home\"", "\"nowhere\""));
        let twice = row(|text| text.clone() + &text);

        assert!(matches!(Table::parse(&unknown), Err(TableError::Format(_))));
        assert_eq!(Table::parse(""), Err(TableError::Empty));
        assert_eq!(Table::parse(&twice), Err(TableError::DuplicateId { id: "claude-code".into() }));
    }
}

mod positive {
    use super::{Claim, KnownFolder, Pattern, Place, Table};

    #[test]
    fn the_shipped_table_reads() {
        let table = Table::shipped().unwrap();

        assert_eq!(table.rows().len(), 1);
        let claude = &table.rows()[0];
        assert_eq!((claude.id.as_str(), claude.name.as_str()), ("claude-code", "Claude Code"));
        assert_eq!(claude.processes, ["claude", "claude.exe"]);
        assert_eq!(claude.keyed, ["file-history", "session-env"]);
    }

    #[test]
    fn the_interests_are_the_projects_their_folders_the_keyed_places_and_the_registry() {
        let table = Table::shipped().unwrap();

        let interests = table.interests().unwrap();

        let patterns: Vec<_> = interests.iter().map(|interest| interest.pattern().clone()).collect();
        let under = |path: &str| Pattern::Under(KnownFolder::Home, path.into());
        assert_eq!(
            patterns,
            [
                under(".claude/projects/*/*"),
                under(".claude/projects/*"),
                under(".claude/file-history/*"),
                under(".claude/session-env/*"),
                under(".claude/sessions/*"),
            ]
        );
        let claims: Vec<_> = interests.iter().map(fresher_core::Interest::claim).collect();
        assert_eq!(claims, [Claim::Whole, Claim::Item, Claim::Whole, Claim::Whole, Claim::Item]);
        assert_eq!(interests[4].name_suffixes(), [".json"]);
        let places: Vec<_> = (0..6).map(|index| Table::place(&table, index)).collect();
        assert_eq!(
            places,
            [
                Some((0, Place::Project)),
                Some((0, Place::ProjectFolder)),
                Some((0, Place::Keyed(0))),
                Some((0, Place::Keyed(1))),
                Some((0, Place::Registry)),
                None,
            ]
        );
    }
}
