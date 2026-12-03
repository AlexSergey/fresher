//! The two shapes of a folder's name a row may require: `project-hash` (a derived data folder, `<project>-<28 letters>`)
//! and `version` (two or three groups of digits joined by `.`, the first of 1 to 3, as `24.15.0` or `5.4`).

use std::ffi::OsStr;

/// How many letters follow the project's name.
const HASH_LENGTH: usize = 28;

/// The project of a `project-hash` name: the name split at its last `-` into a non-empty project and exactly 28 ASCII
/// lowercase letters. `None` for any other name, and for a name that is not UTF-8.
pub(crate) fn project(name: &OsStr) -> Option<&str> {
    let (project, hash) = name.to_str()?.rsplit_once('-')?;
    let hash_fits = hash.len() == HASH_LENGTH && hash.bytes().all(|byte| byte.is_ascii_lowercase());
    (!project.is_empty() && hash_fits).then_some(project)
}

/// The most digits in the first group of a version.
const FIRST_GROUP_DIGITS: usize = 3;

/// The most digits in any other group of a version.
const GROUP_DIGITS: usize = 9;

/// The name itself when it is a `version`: two or three groups of ASCII digits joined by `.`, the first of 1 to 3 digits, the others of 1 to 9. `None` for any
/// other name, and for a name that is not UTF-8.
pub(crate) fn version(name: &OsStr) -> Option<&str> {
    let name = name.to_str()?;
    let groups: Vec<&str> = name.split('.').collect();
    let group_fits = |(index, group): (usize, &&str)| {
        let most = if index == 0 { FIRST_GROUP_DIGITS } else { GROUP_DIGITS };
        (1..=most).contains(&group.len()) && group.bytes().all(|byte| byte.is_ascii_digit())
    };
    ((2..=3).contains(&groups.len()) && groups.iter().enumerate().all(group_fits)).then_some(name)
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    /// 28 lowercase letters.
    const HASH: &str = "abcdefghijklmnopqrstuvwxyzab";

    mod negative {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt as _;

        use super::HASH;
        use crate::name::{project, version};

        #[test]
        fn a_name_that_is_not_a_version_is_refused() {
            for name in [
                "v24.15.0",
                "iojs-1.0.0",
                "latest",
                "5",
                "5.",
                ".5",
                "5..4",
                "1.2.3.4.5",
                "1234567890.1",
                "2024.1",
                "1.2.3.4",
                "",
            ] {
                assert_eq!(version(OsStr::new(name)), None, "{name}");
            }
        }

        #[test]
        fn a_version_that_is_not_utf8_is_refused() {
            assert_eq!(version(OsStr::from_bytes(b"5.\xff")), None);
        }

        #[test]
        fn a_short_hash_is_refused() {
            assert_eq!(project(OsStr::new("Demo-abc")), None);
        }

        #[test]
        fn a_hash_of_27_or_29_letters_is_refused() {
            assert_eq!(project(OsStr::new("Demo-bcdefghijklmnopqrstuvwxyzab")), None);
            assert_eq!(project(OsStr::new(&format!("Demo-{HASH}a"))), None);
        }

        #[test]
        fn a_hash_with_an_upper_case_letter_or_a_digit_is_refused() {
            assert_eq!(project(OsStr::new("Demo-Abcdefghijklmnopqrstuvwxyzab")), None);
            assert_eq!(project(OsStr::new("Demo-abcdefghijklmnopqrstuvwxy1ab")), None);
        }

        #[test]
        fn a_name_with_no_project_or_no_dash_is_refused() {
            assert_eq!(project(OsStr::new(&format!("-{HASH}"))), None);
            assert_eq!(project(OsStr::new("Demo")), None);
            assert_eq!(project(OsStr::new(HASH)), None);
        }

        #[test]
        fn a_name_that_is_not_utf8_is_refused() {
            let mut name = b"Demo\xff-".to_vec();
            name.extend_from_slice(HASH.as_bytes());

            assert_eq!(project(OsStr::from_bytes(&name)), None);
        }
    }

    mod positive {
        use super::{HASH, OsStr};
        use crate::name::{project, version};

        #[test]
        fn a_version_of_two_or_three_groups_is_taken() {
            for name in ["5.4", "24.15.0", "999.1.2"] {
                assert_eq!(version(OsStr::new(name)), Some(name));
            }
        }

        #[test]
        fn the_project_is_the_name_before_the_hash() {
            assert_eq!(project(OsStr::new(&format!("Demo-{HASH}"))), Some("Demo"));
        }

        #[test]
        fn a_project_with_dashes_keeps_them() {
            assert_eq!(project(OsStr::new(&format!("My-App-{HASH}"))), Some("My-App"));
        }
    }
}
