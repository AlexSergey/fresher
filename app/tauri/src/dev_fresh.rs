//! A fresh start of a development build (`npm run dev:fresh`, debug builds only): `FRESHER_DATA_DIR=<absolute folder>`,
//! a folder that does not exist yet and that the app creates, keeps the app's own data (settings, the agreement, the cleanup history, the scan cache) there instead of the
//! identifier's data folder, and `FRESHER_PRETEND_NO_ACCESS=1` shows Full Disk Access as denied until the user checks
//! again (`pretend_access`). Neither is taken in sandbox mode, whose sandbox keeps its own data and access. A release
//! build reads neither variable: this module is not in it.

use std::ffi::OsString;
use std::io;
use std::path::{Component, Path, PathBuf};

const DATA_VARIABLE: &str = "FRESHER_DATA_DIR";
const PRETEND_VARIABLE: &str = "FRESHER_PRETEND_NO_ACCESS";
const SANDBOX_VARIABLE: &str = "FRESHER_SANDBOX";

/// Why a fresh start is refused: the app does not start rather than run on the wrong data folder.
#[derive(Debug, thiserror::Error)]
pub(crate) enum FreshRefusal {
    #[error("{DATA_VARIABLE} is not an absolute path: {}", path.display())]
    NotAbsolute { path: PathBuf },
    #[error("{DATA_VARIABLE} goes up with `..`: {}", path.display())]
    GoesUp { path: PathBuf },
    #[error("{DATA_VARIABLE} names something that already exists, a new folder is needed: {}", path.display())]
    Exists { path: PathBuf },
    #[error("{DATA_VARIABLE} cannot be checked: {}: {source}", path.display())]
    Unchecked { path: PathBuf, source: io::Error },
    #[error("{PRETEND_VARIABLE} takes only 1, not {value:?}")]
    NotOne { value: OsString },
    #[error("{DATA_VARIABLE} and {PRETEND_VARIABLE} are refused with {SANDBOX_VARIABLE}: a sandbox keeps its own data")]
    WithSandbox,
}

/// What the environment asks of a fresh start.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct FreshStart {
    /// The data folder to use instead of the identifier's, when one is named.
    pub(crate) data_folder: Option<PathBuf>,
    /// Whether Full Disk Access is shown as denied until the user checks again.
    pub(crate) pretend_no_access: bool,
}

impl FreshStart {
    /// The fresh start the environment, read through `var`, asks for; nothing asked when neither variable is set.
    pub(crate) fn from_env(var: impl Fn(&str) -> Option<OsString>) -> Result<Self, FreshRefusal> {
        let data_folder = var(DATA_VARIABLE).map(PathBuf::from);
        if let Some(path) = &data_folder {
            check_new_folder(path)?;
        }
        let pretend_no_access = match var(PRETEND_VARIABLE) {
            None => false,
            Some(value) if value == "1" => true,
            Some(value) => return Err(FreshRefusal::NotOne { value }),
        };
        let fresh = Self { data_folder, pretend_no_access };
        if fresh != Self::default() && var(SANDBOX_VARIABLE).is_some() {
            return Err(FreshRefusal::WithSandbox);
        }
        Ok(fresh)
    }
}

/// Refuses `path` unless it is absolute, never goes up and names nothing yet: the app's data goes only into a folder it
/// creates itself, never one that holds anything already.
fn check_new_folder(path: &Path) -> Result<(), FreshRefusal> {
    if !path.is_absolute() {
        return Err(FreshRefusal::NotAbsolute { path: path.to_path_buf() });
    }
    if path.components().any(|component| component == Component::ParentDir) {
        return Err(FreshRefusal::GoesUp { path: path.to_path_buf() });
    }
    match std::fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(FreshRefusal::Unchecked { path: path.to_path_buf(), source }),
        Ok(_) => Err(FreshRefusal::Exists { path: path.to_path_buf() }),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    /// The environment of `pairs`.
    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        let pairs: Vec<(String, OsString)> =
            pairs.iter().map(|(name, value)| ((*name).to_owned(), OsString::from(value))).collect();
        move |name| pairs.iter().find(|(known, _)| known == name).map(|(_, value)| value.clone())
    }

    mod negative {
        use std::os::unix::fs::symlink;
        use std::path::Path;

        use super::env;
        use crate::dev_fresh::{FreshRefusal, FreshStart};

        #[test]
        fn nothing_set_asks_for_nothing() {
            assert_eq!(FreshStart::from_env(|_| None).unwrap(), FreshStart::default());
        }

        #[test]
        fn a_relative_data_folder_is_refused() {
            let result = FreshStart::from_env(env(&[("FRESHER_DATA_DIR", "dev-fresh")]));

            assert!(
                matches!(result, Err(FreshRefusal::NotAbsolute { path }) if path.as_path() == Path::new("dev-fresh"))
            );
        }

        #[test]
        fn an_existing_folder_is_refused() {
            let existing = tempfile::tempdir().unwrap();
            let value = existing.path().to_str().unwrap();

            let result = FreshStart::from_env(env(&[("FRESHER_DATA_DIR", value)]));

            assert!(matches!(result, Err(FreshRefusal::Exists { path }) if path == existing.path()));
        }

        #[test]
        fn an_existing_file_is_refused() {
            let root = tempfile::tempdir().unwrap();
            let file = root.path().join("settings.json");
            std::fs::write(&file, "{}").unwrap();

            let result = FreshStart::from_env(env(&[("FRESHER_DATA_DIR", file.to_str().unwrap())]));

            assert!(matches!(result, Err(FreshRefusal::Exists { .. })), "{result:?}");
        }

        #[test]
        fn a_symlinked_folder_is_refused() {
            let (root, target) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
            let link = root.path().join("fresh");
            symlink(target.path(), &link).unwrap();

            let result = FreshStart::from_env(env(&[("FRESHER_DATA_DIR", link.to_str().unwrap())]));

            assert!(matches!(result, Err(FreshRefusal::Exists { .. })), "{result:?}");
        }

        #[test]
        fn a_dangling_symlink_is_refused() {
            let root = tempfile::tempdir().unwrap();
            let link = root.path().join("fresh");
            symlink(root.path().join("missing"), &link).unwrap();

            let result = FreshStart::from_env(env(&[("FRESHER_DATA_DIR", link.to_str().unwrap())]));

            assert!(matches!(result, Err(FreshRefusal::Exists { .. })), "{result:?}");
        }

        #[test]
        fn a_folder_that_goes_up_is_refused() {
            let root = tempfile::tempdir().unwrap();
            let up = root.path().join("new").join("..").join("other");

            let result = FreshStart::from_env(env(&[("FRESHER_DATA_DIR", up.to_str().unwrap())]));

            assert!(matches!(result, Err(FreshRefusal::GoesUp { path }) if path == up));
        }

        #[test]
        fn a_pretend_value_other_than_one_is_refused() {
            for value in ["0", "true", "yes", ""] {
                let result = FreshStart::from_env(env(&[("FRESHER_PRETEND_NO_ACCESS", value)]));

                assert!(matches!(result, Err(FreshRefusal::NotOne { .. })), "{value:?}: {result:?}");
            }
        }

        #[test]
        fn either_variable_with_a_sandbox_is_refused() {
            let root = tempfile::tempdir().unwrap();
            let new = root.path().join("fresh");
            for asked in [("FRESHER_DATA_DIR", new.to_str().unwrap()), ("FRESHER_PRETEND_NO_ACCESS", "1")] {
                let result = FreshStart::from_env(env(&[asked, ("FRESHER_SANDBOX", "/private/tmp/sandbox")]));

                assert!(matches!(result, Err(FreshRefusal::WithSandbox)), "{asked:?}: {result:?}");
            }
        }

        #[test]
        fn a_sandbox_alone_is_no_fresh_start() {
            let fresh = FreshStart::from_env(env(&[("FRESHER_SANDBOX", "/private/tmp/sandbox")])).unwrap();

            assert_eq!(fresh, FreshStart::default());
        }
    }

    mod positive {
        use super::env;
        use crate::dev_fresh::FreshStart;

        #[test]
        fn a_new_absolute_data_folder_and_pretend_one_are_taken() {
            let root = tempfile::tempdir().unwrap();
            let new = root.path().join("fresh").join("2026-11-27T10-15-30-123Z");

            let fresh = FreshStart::from_env(env(&[
                ("FRESHER_DATA_DIR", new.to_str().unwrap()),
                ("FRESHER_PRETEND_NO_ACCESS", "1"),
            ]))
            .unwrap();

            assert_eq!(fresh, FreshStart { data_folder: Some(new), pretend_no_access: true });
            assert!(!root.path().join("fresh").exists());
        }
    }
}
