//! The trace of what is ignored, could not be judged or was not entered for lack of access, in a scan point: one number
//! made from its reasons. It cannot be turned back into a path; it only tells "the same was left out" from "something
//! else was".

use std::borrow::Cow;
use std::path::Path;

use fresher_core::CategoryId;
pub(crate) use fresher_core::fingerprint;

/// The reason an ignored `path` is: relative to `home`, the whole path when it is outside. Never logged or written.
pub(crate) fn path_reason(path: &Path, home: &Path) -> String {
    format!("path:{}", relative(path, home))
}

/// The reason an ignored `path` is when the scan's tree holds no node of it, so nothing is taken out for it.
pub(crate) fn unseen_reason(path: &Path, home: &Path) -> String {
    format!("unseen:{}", relative(path, home))
}

/// The reason a `path` is that the scan did not enter for lack of access.
pub(crate) fn access_reason(path: &Path, home: &Path) -> String {
    format!("access:{}", relative(path, home))
}

/// The reason the item at `path` is that its module could not judge.
pub(crate) fn unjudged_reason(path: &Path, home: &Path) -> String {
    format!("unjudged:{}", relative(path, home))
}

/// The reason a claim of `path` by an ignored `category` is.
pub(crate) fn claim_reason(category: CategoryId, path: &Path, home: &Path) -> String {
    format!("category:{category}:{}", relative(path, home))
}

fn relative<'a>(path: &'a Path, home: &Path) -> Cow<'a, str> {
    path.strip_prefix(home).unwrap_or(path).to_string_lossy()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    fn reasons(paths: &[&str]) -> BTreeSet<String> {
        paths.iter().map(|path| super::path_reason(path.as_ref(), "/home".as_ref())).collect()
    }

    mod negative {
        use super::super::fingerprint;
        use super::reasons;

        #[test]
        fn no_reason_has_no_number() {
            assert_eq!(fingerprint(&reasons(&[])), None);
        }
    }

    mod positive {
        use super::super::fingerprint;
        use super::reasons;

        #[test]
        fn the_same_reasons_in_any_order_give_the_same_number() {
            let number = fingerprint(&reasons(&["/home/a", "/home/b"]));

            assert!(number.is_some());
            assert_eq!(number, fingerprint(&reasons(&["/home/b", "/home/a"])));
        }

        #[test]
        fn another_path_gives_another_number() {
            let number = fingerprint(&reasons(&["/home/a"]));

            assert_ne!(number, fingerprint(&reasons(&["/home/b"])));
            assert_ne!(number, fingerprint(&reasons(&["/home/a", "/home/b"])));
        }

        #[test]
        fn a_reason_is_relative_to_the_home_and_whole_outside_it() {
            assert_eq!(reasons(&["/home/a/b", "/data/c"]), ["path:/data/c", "path:a/b"].map(String::from).into());
        }
    }
}
