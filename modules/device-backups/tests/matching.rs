//! What the module's interest matches, walked over a fixture tree by the reference walk.

#[cfg(test)]
mod support;

#[cfg(test)]
mod walked {
    use std::path::PathBuf;

    use fresher_core::{CancelToken, DiskWalk as _, InterestSet, Module as _, WalkMode, WalkRequest};
    use fresher_testing::{FixtureTree, NaiveWalk};

    use crate::support::device_backups;

    /// Every path the module's interest matches in the fixture tree `toml`, relative to the fixture root, sorted.
    pub(crate) fn matched_in(toml: &str) -> Vec<PathBuf> {
        let tree = FixtureTree::from_toml_str(toml).unwrap();
        let root = tree.canonical_root().to_path_buf();
        let module = device_backups();
        let mut interests = InterestSet::new();
        interests.add(module.descriptor().id(), module.interests());
        let roots = [root.clone()];
        let request =
            WalkRequest { roots: &roots, interests: &interests, avoid: &[], places: &[], mode: WalkMode::Full };
        let mut found = Vec::new();
        let walk = NaiveWalk::new(&root);
        walk.walk(&request, &CancelToken::new(), &mut |matched| found.push(matched.path), &mut |_| {}).unwrap();
        let mut found: Vec<PathBuf> =
            found.iter().map(|path| path.strip_prefix(&root).unwrap().to_path_buf()).collect();
        found.sort();
        found
    }
}

const TREE: &str = r#"
[[file]]
path = "Library/Application Support/MobileSync/Backup/00008110-001A2B3C4D5E801E/Info.plist"
size = 100

[[file]]
path = "Library/Application Support/MobileSync/Backup/00008110-001A2B3C4D5E801E/Manifest.plist"
size = 100

[[file]]
path = "Library/Application Support/MobileSync/Backup/.DS_Store"
size = 10

[[file]]
path = "Library/Application Support/MobileSync/Other/Info.plist"
size = 100

[[file]]
path = "Library/Application Support/Elsewhere/Backup/00008110-001A2B3C4D5E801E/Info.plist"
size = 100
"#;

mod negative {
    use std::path::PathBuf;

    use crate::TREE;
    use crate::walked::matched_in;

    #[test]
    fn mobile_sync_backup_and_what_is_beside_or_inside_a_backup_are_not_matched() {
        let found = matched_in(TREE);

        for not_matched in [
            "Library/Application Support/MobileSync",
            "Library/Application Support/MobileSync/Backup",
            "Library/Application Support/MobileSync/Other",
            "Library/Application Support/Elsewhere/Backup/00008110-001A2B3C4D5E801E",
            "Library/Application Support/MobileSync/Backup/00008110-001A2B3C4D5E801E/Info.plist",
            "Library/Application Support/MobileSync/Backup/00008110-001A2B3C4D5E801E/Manifest.plist",
        ] {
            assert!(!found.contains(&PathBuf::from(not_matched)), "{not_matched} was matched: {found:?}");
        }
    }
}

mod positive {
    use std::path::PathBuf;

    use fresher_core::{Claim, Module as _};

    use crate::TREE;
    use crate::support::device_backups;
    use crate::walked::matched_in;

    #[test]
    fn a_folder_right_under_backup_is_matched_with_the_file_beside_it_and_nothing_else() {
        let backups = "Library/Application Support/MobileSync/Backup";

        assert_eq!(
            matched_in(TREE),
            [
                PathBuf::from(format!("{backups}/.DS_Store")),
                PathBuf::from(format!("{backups}/00008110-001A2B3C4D5E801E"))
            ]
        );
    }

    #[test]
    fn the_interest_claims_a_backup_whole_and_holds_its_two_plists() {
        let module = device_backups();

        let interest = &module.interests()[0];

        assert_eq!(interest.claim(), Claim::Whole);
        assert_eq!(interest.holds(), ["Info.plist", "Manifest.plist"]);
    }
}
