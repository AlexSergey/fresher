//! `MacAccounts`: the other accounts of this Mac, named by the homes' folder.

use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use fresher_core::{Accounts, SystemError};

/// The lowest user id macOS gives a person's account; lower ids are the system's.
const FIRST_USER_ID: u32 = 501;
/// Folders of the homes' folder that are no one's home.
const NOT_HOMES: [&str; 2] = ["Shared", "Guest"];

/// The other accounts of this Mac, read from the homes' folder: each home is a folder named after its account's
/// short name and owned by it.
#[derive(Clone, Debug)]
pub struct MacAccounts {
    homes: PathBuf,
    me: u32,
}

impl MacAccounts {
    /// The accounts whose homes are in `homes` (the app passes `/Users`), but `me`'s (the current user's id).
    pub fn new(homes: impl Into<PathBuf>, me: u32) -> Self {
        Self { homes: homes.into(), me }
    }
}

impl Accounts for MacAccounts {
    fn others(&self) -> Result<Vec<String>, SystemError> {
        let entries = entries(&self.homes).map_err(|error| SystemError { reason: error.to_string() })?;
        Ok(other_accounts(entries, self.me))
    }
}

/// One entry of the homes' folder, as its own metadata says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HomeEntry {
    pub(crate) name: String,
    pub(crate) owner: u32,
    pub(crate) folder: bool,
}

/// The entries of `homes`, each read by its own metadata, which never follows a link. An entry whose name is not
/// UTF-8 or whose metadata cannot be read is skipped.
fn entries(homes: &Path) -> io::Result<Vec<HomeEntry>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(homes)? {
        let Ok(entry) = entry else { continue };
        let Ok(name) = entry.file_name().into_string() else { continue };
        let Ok(metadata) = entry.metadata() else { continue };
        found.push(HomeEntry { name, owner: metadata.uid(), folder: metadata.is_dir() });
    }
    Ok(found)
}

/// The names of the other accounts among `entries`: folders (not links, not files) owned by a user id of
/// `FIRST_USER_ID` or more that is not `me`, whose name does not start with `.` or `_` and is not in `NOT_HOMES`;
/// one name per owner (the first in sorted order), sorted.
pub(crate) fn other_accounts(entries: impl IntoIterator<Item = HomeEntry>, me: u32) -> Vec<String> {
    let mut homes: Vec<HomeEntry> = entries
        .into_iter()
        .filter(|entry| {
            entry.folder
                && entry.owner >= FIRST_USER_ID
                && entry.owner != me
                && !entry.name.starts_with(['.', '_'])
                && !NOT_HOMES.contains(&entry.name.as_str())
        })
        .collect();
    homes.sort_by(|a, b| a.name.cmp(&b.name));
    let mut owners = Vec::new();
    let mut names = Vec::new();
    for home in homes {
        if !owners.contains(&home.owner) {
            owners.push(home.owner);
            names.push(home.name);
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::HomeEntry;

    fn folder(name: &str, owner: u32) -> HomeEntry {
        HomeEntry { name: name.into(), owner, folder: true }
    }

    mod negative {
        use std::fs;
        use std::os::unix::fs::MetadataExt;

        use fresher_core::Accounts;

        use super::{HomeEntry, folder};
        use crate::MacAccounts;
        use crate::accounts::other_accounts;

        #[test]
        fn the_current_users_home_is_never_named() {
            assert_eq!(other_accounts([folder("me", 501)], 501), Vec::<String>::new());
        }

        #[test]
        fn a_system_owner_below_501_is_never_named() {
            assert_eq!(
                other_accounts([folder("daemon", 1), folder("root", 0), folder("low", 500)], 501),
                Vec::<String>::new()
            );
        }

        #[test]
        fn hidden_and_shared_folders_are_never_named() {
            let entries =
                [folder(".localized", 502), folder("_spare", 503), folder("Shared", 504), folder("Guest", 505)];
            assert_eq!(other_accounts(entries, 501), Vec::<String>::new());
        }

        #[test]
        fn a_file_or_a_link_is_never_named() {
            let entries = [
                HomeEntry { name: "notes.txt".into(), owner: 502, folder: false },
                HomeEntry { name: "link".into(), owner: 503, folder: false },
            ];
            assert_eq!(other_accounts(entries, 501), Vec::<String>::new());
        }

        #[test]
        fn a_second_folder_of_one_owner_is_not_a_second_account() {
            let entries = [folder("anna-old", 502), folder("anna", 502)];
            assert_eq!(other_accounts(entries, 501), vec!["anna".to_string()]);
        }

        #[test]
        fn a_missing_homes_folder_is_an_error() {
            let root = tempfile::tempdir().unwrap();
            let accounts = MacAccounts::new(root.path().join("absent"), 501);
            assert!(accounts.others().is_err());
        }

        #[test]
        fn the_adapter_names_none_of_the_current_users_folders() {
            let root = tempfile::tempdir().unwrap();
            fs::create_dir(root.path().join("anna")).unwrap();
            fs::create_dir(root.path().join("bob")).unwrap();
            let me = fs::metadata(root.path().join("anna")).unwrap().uid();

            assert_eq!(MacAccounts::new(root.path(), me).others(), Ok(Vec::new()));
        }
    }

    mod positive {
        use std::fs;
        use std::os::unix::fs::{MetadataExt, symlink};

        use super::{HomeEntry, folder};
        use crate::accounts::{entries, other_accounts};

        #[test]
        fn other_owners_folders_are_named_sorted() {
            let entries = [folder("zoe", 502), folder("anna", 503), folder("me", 501)];
            assert_eq!(other_accounts(entries, 501), vec!["anna".to_string(), "zoe".to_string()]);
        }

        #[test]
        fn the_adapter_reads_each_entry_own_metadata() {
            let root = tempfile::tempdir().unwrap();
            fs::create_dir(root.path().join("anna")).unwrap();
            fs::create_dir(root.path().join("bob")).unwrap();
            fs::write(root.path().join("notes.txt"), "x").unwrap();
            symlink(root.path().join("anna"), root.path().join("link")).unwrap();
            let owner = fs::metadata(root.path()).unwrap().uid();

            let mut found = entries(root.path()).unwrap();
            found.sort_by(|a, b| a.name.cmp(&b.name));

            let entry = |name: &str, folder| HomeEntry { name: name.into(), owner, folder };
            assert_eq!(
                found,
                vec![entry("anna", true), entry("bob", true), entry("link", false), entry("notes.txt", false)]
            );
        }
    }
}
