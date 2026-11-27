//! Which copy of an app macOS opens: versions compared as the user reads them, and the choice among the copies of one
//! bundle id. Pure: no disk, no clock.

use std::cmp::Ordering;
use std::path::Path;

use super::InstalledApp;

/// The most digits of a segment that fit a `u64`.
const MAX_DIGITS: usize = 19;

/// A segment of a version: its leading digits and what follows them.
fn split_segment(segment: &str) -> Option<(u64, &str)> {
    let end = segment.find(|c: char| !c.is_ascii_digit()).unwrap_or(segment.len());
    let (digits, tail) = segment.split_at(end);
    if digits.len() > MAX_DIGITS {
        return None;
    }
    let number = if digits.is_empty() { 0 } else { digits.parse().ok()? };
    Some((number, tail))
}

/// Whether the version starts with a digit and none of its segments is too long to read.
fn is_readable(version: &str) -> bool {
    version.starts_with(|c: char| c.is_ascii_digit()) && version.split('.').all(|s| split_segment(s).is_some())
}

/// Compares two versions the way a person reads them: `26.10` is newer than `26.9`, `26.2` equals `26.2.0`, and
/// `26.2b1` is older than `26.2`. A version that is missing, empty, does not start with a digit or has a segment of
/// more than 19 digits is older than any readable one; two unreadable ones are equal.
pub fn compare_versions(a: Option<&str>, b: Option<&str>) -> Ordering {
    match (a.filter(|v| is_readable(v)), b.filter(|v| is_readable(v))) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Less,
        (Some(_), None) => Ordering::Greater,
        (Some(a), Some(b)) => compare_readable(a, b),
    }
}

fn compare_readable(a: &str, b: &str) -> Ordering {
    let mut a = a.split('.');
    let mut b = b.split('.');
    loop {
        let (x, y) = match (a.next(), b.next()) {
            (None, None) => return Ordering::Equal,
            (x, y) => (x.unwrap_or("0"), y.unwrap_or("0")),
        };
        let (Some((nx, tx)), Some((ny, ty))) = (split_segment(x), split_segment(y)) else {
            return Ordering::Equal;
        };
        let order = nx.cmp(&ny).then_with(|| match (tx.is_empty(), ty.is_empty()) {
            (true, true) => Ordering::Equal,
            (false, true) => Ordering::Less,
            (true, false) => Ordering::Greater,
            (false, false) => tx.cmp(ty),
        });
        if order != Ordering::Equal {
            return order;
        }
    }
}

/// The index, into `copies`, of the copy macOS opens among the copies of one bundle id: the newest version, then the
/// newest build; at equal versions the copy directly in `applications`, then the path with fewer components, then the
/// path's own order, so the same copies in any order give the same one. `None` when there are no copies.
pub fn carrier(copies: &[&InstalledApp], applications: &Path) -> Option<usize> {
    let rank = |a: &InstalledApp, b: &InstalledApp| {
        compare_versions(a.version.as_deref(), b.version.as_deref())
            .then_with(|| compare_versions(a.build.as_deref(), b.build.as_deref()))
            .then_with(|| (a.path.parent() == Some(applications)).cmp(&(b.path.parent() == Some(applications))))
            .then_with(|| b.path.components().count().cmp(&a.path.components().count()))
            .then_with(|| b.path.cmp(&a.path))
    };
    (0..copies.len()).max_by(|&i, &j| rank(copies[i], copies[j]))
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;
    use std::path::{Path, PathBuf};

    use super::{carrier, compare_versions};
    use crate::{BundleId, InstalledApp};

    const APPS: &str = "/Applications";

    fn copy(path: &str, version: Option<&str>, build: Option<&str>) -> InstalledApp {
        InstalledApp {
            bundle_id: BundleId::new("com.example.App").unwrap(),
            team_id: None,
            name: "App".to_owned(),
            version: version.map(str::to_owned),
            build: build.map(str::to_owned),
            path: PathBuf::from(path),
            helpers: Vec::new(),
            changed: None,
        }
    }

    fn carrier_path(copies: &[InstalledApp]) -> Option<PathBuf> {
        let refs: Vec<&InstalledApp> = copies.iter().collect();
        carrier(&refs, Path::new(APPS)).map(|i| copies[i].path.clone())
    }

    mod negative {
        use super::*;

        #[test]
        fn an_unreadable_version_is_older_than_any_readable_one() {
            for unreadable in [None, Some(""), Some("beta")] {
                assert_eq!(compare_versions(unreadable, Some("0")), Ordering::Less);
                assert_eq!(compare_versions(Some("0.0.1"), unreadable), Ordering::Greater);
            }
        }

        #[test]
        fn two_unreadable_versions_are_equal() {
            assert_eq!(compare_versions(None, Some("")), Ordering::Equal);
            assert_eq!(compare_versions(Some("beta"), Some("alpha")), Ordering::Equal);
        }

        #[test]
        fn a_segment_too_long_is_unreadable() {
            let long = "1.12345678901234567890";
            assert_eq!(compare_versions(Some(long), Some("0")), Ordering::Less);
            assert_eq!(compare_versions(Some(long), None), Ordering::Equal);
            assert_eq!(compare_versions(Some("1.1234567890123456789"), Some("0")), Ordering::Greater);
        }

        #[test]
        fn a_pre_release_tail_is_older() {
            assert_eq!(compare_versions(Some("26.2b1"), Some("26.2")), Ordering::Less);
            assert_eq!(compare_versions(Some("26.2"), Some("26.2b1")), Ordering::Greater);
        }

        #[test]
        fn an_empty_list_has_no_carrier() {
            assert_eq!(carrier(&[], Path::new(APPS)), None);
        }
    }

    mod positive {
        use super::*;

        #[test]
        fn numbers_compare_as_numbers() {
            assert_eq!(compare_versions(Some("26.10"), Some("26.9")), Ordering::Greater);
        }

        #[test]
        fn two_tails_compare_as_text() {
            assert_eq!(compare_versions(Some("1.2b1"), Some("1.2b2")), Ordering::Less);
        }

        #[test]
        fn missing_segments_are_zero() {
            assert_eq!(compare_versions(Some("26.2"), Some("26.2.0")), Ordering::Equal);
            assert_eq!(compare_versions(Some("26.2"), Some("26.2.1")), Ordering::Less);
        }

        #[test]
        fn the_newest_version_carries() {
            let copies = [
                copy("/Applications/App.app", Some("1.9"), None),
                copy("/Users/u/Applications/App.app", Some("1.10"), None),
            ];
            assert_eq!(carrier_path(&copies), Some(PathBuf::from("/Users/u/Applications/App.app")));
        }

        #[test]
        fn at_equal_versions_the_build_decides() {
            let copies = [
                copy("/Applications/App.app", Some("1.0"), Some("100")),
                copy("/Users/u/Applications/App.app", Some("1.0.0"), Some("101")),
            ];
            assert_eq!(carrier_path(&copies), Some(PathBuf::from("/Users/u/Applications/App.app")));
        }

        #[test]
        fn at_equal_builds_the_apps_folder_copy_carries() {
            let copies = [
                copy("/Users/u/App.app", Some("1.0"), Some("7")),
                copy("/Applications/App.app", Some("1.0"), Some("7")),
            ];
            assert_eq!(carrier_path(&copies), Some(PathBuf::from("/Applications/App.app")));
        }

        #[test]
        fn then_the_shorter_path_carries() {
            let copies =
                [copy("/Users/u/Deep/er/App.app", Some("1.0"), None), copy("/Users/u/App.app", Some("1.0"), None)];
            assert_eq!(carrier_path(&copies), Some(PathBuf::from("/Users/u/App.app")));
        }

        #[test]
        fn at_equal_versions_and_builds_the_apps_folder_beats_a_shorter_path_elsewhere() {
            let copies =
                [copy("/App.app", Some("1.0"), Some("7")), copy("/Applications/App.app", Some("1.0"), Some("7"))];
            assert_eq!(carrier_path(&copies), Some(PathBuf::from("/Applications/App.app")));
        }

        #[test]
        fn a_missing_build_is_older_than_a_readable_one_at_equal_versions() {
            let copies =
                [copy("/Applications/App.app", Some("1.0"), None), copy("/Users/u/App.app", Some("1.0"), Some("1"))];
            assert_eq!(carrier_path(&copies), Some(PathBuf::from("/Users/u/App.app")));
        }

        #[test]
        fn a_newer_build_beats_the_apps_folder_copy_at_equal_versions() {
            let copies = [
                copy("/Applications/App.app", Some("1.0"), Some("7")),
                copy("/Users/u/App.app", Some("1.0"), Some("8")),
            ];
            assert_eq!(carrier_path(&copies), Some(PathBuf::from("/Users/u/App.app")));
        }

        #[test]
        fn the_same_copies_in_any_order_give_the_same_carrier() {
            let a = copy("/Users/u/A/App.app", Some("1.0"), None);
            let b = copy("/Users/u/B/App.app", Some("1.0"), None);
            let c = copy("/Users/u/C/App.app", Some("1.0"), None);
            let expected = carrier_path(&[a.clone(), b.clone(), c.clone()]);
            assert_eq!(expected, Some(PathBuf::from("/Users/u/A/App.app")));
            for order in [[&a, &c, &b], [&b, &a, &c], [&b, &c, &a], [&c, &a, &b], [&c, &b, &a]] {
                let copies: Vec<InstalledApp> = order.iter().map(|app| (*app).clone()).collect();
                assert_eq!(carrier_path(&copies), expected);
            }
        }
    }
}
