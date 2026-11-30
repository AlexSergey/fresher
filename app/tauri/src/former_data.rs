//! The data of the app's former id, carried over once (plan 048): on the first start of the release id, its data
//! folder not there yet, the settings and the cleanup journal of `io.github.alexsergey.fresher` are copied into the
//! new folder. Only the app's own two folders are read, never the user's files; the scan cache is not copied (the
//! next scan makes it again) and the former folder is left as it is.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use fresher_store::DataFolder;

/// The release id, whose first start carries the former data over (`tauri.conf.json`).
const RELEASE: &str = "app.getfresher.fresher";
/// The id of Fresher up to 0.1.0, whose data folder is the former one.
const FORMER: &str = "io.github.alexsergey.fresher";
/// The files carried over: the settings and the cleanup journal.
const CARRIED: [&str; 2] = ["settings.json", "cleanups.jsonl"];

/// What a carry-over did.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Carried {
    pub(crate) copied: usize,
    pub(crate) failed: usize,
}

/// Whether the data folder at `data` is missing, so this is the first start of the id. Noted before the folder is
/// opened, which creates it.
pub(crate) fn is_first_start(data: &Path) -> bool {
    matches!(fs::symlink_metadata(data), Err(error) if error.kind() == io::ErrorKind::NotFound)
}

/// The former data folder of `identifier`, whose data folder is `data`: beside it, for the release id only. The
/// development id has none: its data is thrown away anyway.
fn former_folder(identifier: &str, data: &Path) -> Option<PathBuf> {
    (identifier == RELEASE).then(|| data.with_file_name(FORMER))
}

/// Carries the former data into `folder` on the first start of `identifier`; a failure is logged and the app starts
/// without that file. Called once the single-instance lock is held.
pub(crate) fn carry_over_at_start(identifier: &str, folder: &DataFolder) {
    let Some(former) = former_folder(identifier, folder.path()) else { return };
    let carried = carry_over(&former, folder);
    if carried.failed > 0 {
        tracing::warn!(copied = carried.copied, failed = carried.failed, "the former data was carried over in part");
    } else if carried.copied > 0 {
        tracing::info!(copied = carried.copied, "the former data was carried over");
    }
}

/// Copies each carried file that is a plain file in the folder `former` (a real folder, not a link) into `folder`.
fn carry_over(former: &Path, folder: &DataFolder) -> Carried {
    let mut carried = Carried::default();
    if !fs::symlink_metadata(former).is_ok_and(|metadata| metadata.is_dir()) {
        return carried;
    }
    for name in CARRIED {
        match copy_file(former, folder, name) {
            Ok(true) => carried.copied += 1,
            Ok(false) => {}
            Err(error) => {
                tracing::warn!(file = name, kind = %error.kind(), "a file of the former data could not be carried over");
                carried.failed += 1;
            }
        }
    }
    carried
}

/// Copies `former/name` to a temporary file in `folder`, then renames it to `name`, never over a file already there.
/// `false` when the former folder has no plain file of that name. A failed copy leaves no temporary file behind.
fn copy_file(former: &Path, folder: &DataFolder, name: &str) -> io::Result<bool> {
    let source = former.join(name);
    match fs::symlink_metadata(&source) {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => return Ok(false),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    }
    let target = folder.file(name).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
    let mut reader = File::open(&source)?;
    let prefix = format!(".{name}.");
    let mut temporary = tempfile::Builder::new().prefix(&prefix).suffix(".tmp").tempfile_in(folder.path())?;
    io::copy(&mut reader, temporary.as_file_mut())?;
    temporary.as_file().sync_all()?;
    temporary.persist_noclobber(&target).map_err(|error| error.error)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use fresher_store::DataFolder;
    use tempfile::TempDir;

    /// A temporary `Application Support` with the former data folder holding `files` (name, contents), and the new
    /// data folder's path, not created.
    struct Support {
        _root: TempDir,
        former: PathBuf,
        data: PathBuf,
    }

    impl Support {
        fn new(files: &[(&str, &str)]) -> Self {
            let root = TempDir::new().unwrap();
            let path = fs::canonicalize(root.path()).unwrap();
            let former = path.join(super::FORMER);
            fs::create_dir(&former).unwrap();
            for (name, contents) in files {
                fs::write(former.join(name), contents).unwrap();
            }
            Self { _root: root, former, data: path.join(super::RELEASE) }
        }

        fn open(&self) -> DataFolder {
            DataFolder::open(&self.data).unwrap()
        }

        fn names(&self) -> Vec<String> {
            let mut names: Vec<String> = fs::read_dir(&self.data)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        }
    }

    mod negative {
        use std::fs;
        use std::os::unix::fs::{PermissionsExt, symlink};

        use tempfile::TempDir;

        use super::Support;
        use crate::former_data::{Carried, carry_over, carry_over_at_start, former_folder, is_first_start};

        #[test]
        fn an_existing_data_folder_is_not_a_first_start() {
            let root = TempDir::new().unwrap();

            assert!(!is_first_start(root.path()));
        }

        #[test]
        fn the_development_id_and_any_other_id_have_no_former_folder() {
            let support = Support::new(&[("settings.json", "{}")]);
            for identifier in ["app.getfresher.fresher.dev", "io.github.alexsergey.fresher", "com.example.Other"] {
                assert_eq!(former_folder(identifier, &support.data), None, "{identifier}");
            }

            carry_over_at_start("app.getfresher.fresher.dev", &support.open());

            assert_eq!(support.names(), Vec::<String>::new());
        }

        #[test]
        fn nothing_is_carried_without_a_former_folder() {
            let support = Support::new(&[]);
            let missing = support.former.with_file_name("missing");

            assert_eq!(carry_over(&missing, &support.open()), Carried::default());
            assert_eq!(support.names(), Vec::<String>::new());
        }

        #[test]
        fn a_former_folder_that_is_a_link_is_not_followed() {
            let support = Support::new(&[("settings.json", "{}")]);
            let link = support.former.with_file_name("link");
            symlink(&support.former, &link).unwrap();

            assert_eq!(carry_over(&link, &support.open()), Carried::default());
            assert_eq!(support.names(), Vec::<String>::new());
        }

        #[test]
        fn a_link_or_a_folder_named_like_a_carried_file_is_not_copied() {
            let support = Support::new(&[("elsewhere.json", "{}")]);
            symlink(support.former.join("elsewhere.json"), support.former.join("settings.json")).unwrap();
            fs::create_dir(support.former.join("cleanups.jsonl")).unwrap();

            assert_eq!(carry_over(&support.former, &support.open()), Carried::default());
            assert_eq!(support.names(), Vec::<String>::new());
        }

        #[test]
        fn a_file_already_in_the_new_folder_is_never_replaced() {
            let support = Support::new(&[("settings.json", "former")]);
            let folder = support.open();
            fs::write(support.data.join("settings.json"), "new").unwrap();

            assert_eq!(carry_over(&support.former, &folder), Carried { copied: 0, failed: 1 });
            assert_eq!(fs::read_to_string(support.data.join("settings.json")).unwrap(), "new");
            assert_eq!(support.names(), ["settings.json"]);
        }

        #[test]
        fn a_file_that_cannot_be_read_fails_alone_and_leaves_no_temporary_file() {
            let support = Support::new(&[("settings.json", "{}"), ("cleanups.jsonl", "{}\n")]);
            let unreadable = support.former.join("settings.json");
            fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o000)).unwrap();

            let carried = carry_over(&support.former, &support.open());

            fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o600)).unwrap();
            assert_eq!(carried, Carried { copied: 1, failed: 1 });
            assert_eq!(support.names(), ["cleanups.jsonl"]);
        }
    }

    mod positive {
        use std::fs;

        use tempfile::TempDir;

        use super::Support;
        use crate::former_data::{Carried, carry_over, carry_over_at_start, former_folder, is_first_start};

        #[test]
        fn a_missing_data_folder_is_a_first_start() {
            let root = TempDir::new().unwrap();

            assert!(is_first_start(&root.path().join("app.getfresher.fresher")));
        }

        #[test]
        fn the_release_id_s_former_folder_is_beside_its_data_folder() {
            let support = Support::new(&[]);

            assert_eq!(former_folder("app.getfresher.fresher", &support.data), Some(support.former.clone()));
        }

        #[test]
        fn the_settings_and_the_journal_are_copied_and_the_former_folder_is_left_as_it_was() {
            let files = [("settings.json", "{\"a\":1}"), ("cleanups.jsonl", "{}\n"), ("scan-1.bin", "cache")];
            let support = Support::new(&files);

            let carried = carry_over(&support.former, &support.open());

            assert_eq!(carried, Carried { copied: 2, failed: 0 });
            assert_eq!(support.names(), ["cleanups.jsonl", "settings.json"]);
            assert_eq!(fs::read_to_string(support.data.join("settings.json")).unwrap(), "{\"a\":1}");
            assert_eq!(fs::read_to_string(support.data.join("cleanups.jsonl")).unwrap(), "{}\n");
            for (name, contents) in files {
                assert_eq!(fs::read_to_string(support.former.join(name)).unwrap(), contents);
            }
        }

        #[test]
        fn only_the_files_the_former_folder_has_are_copied() {
            let support = Support::new(&[("cleanups.jsonl", "{}\n")]);

            assert_eq!(carry_over(&support.former, &support.open()), Carried { copied: 1, failed: 0 });
            assert_eq!(support.names(), ["cleanups.jsonl"]);
        }

        #[test]
        fn the_release_id_carries_over_at_start() {
            let support = Support::new(&[("settings.json", "{}")]);
            assert!(is_first_start(&support.data));

            carry_over_at_start("app.getfresher.fresher", &support.open());

            assert_eq!(support.names(), ["settings.json"]);
        }
    }
}
