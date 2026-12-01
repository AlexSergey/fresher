//! The project a session belongs to, and whether an assistant works in it now.
//!
//! The assistant names a project's folder after its working folder with every character that is not an ASCII letter
//! or digit replaced by `-`, which cannot be undone. A project is claimed only when a path that exists encodes to
//! that name.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The project of a session.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Project {
    /// A folder that exists and encodes to the session's folder name.
    Found { path: PathBuf },
    /// No such folder was found; `name` is what the assistant named it, without the home's prefix.
    NotFound { name: String },
}

impl Project {
    /// What the session is titled by: the folder's last component, or the name.
    pub(crate) fn title(&self) -> String {
        match self {
            Self::Found { path } => path
                .file_name()
                .map_or_else(|| path.to_string_lossy().into_owned(), |name| name.to_string_lossy().into_owned()),
            Self::NotFound { name } => name.clone(),
        }
    }
}

/// The name the assistant gives a working folder: every character that is not an ASCII letter or digit becomes `-`.
pub(crate) fn encode(path: &Path) -> String {
    path.to_string_lossy().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect()
}

/// The project a session's folder name stands for: a live folder, a project root, or the decoded path when the walk
/// saw it; otherwise it is not found.
pub(crate) fn project_of(
    folder_name: &str,
    live_folders: &BTreeSet<PathBuf>,
    project_roots: &[PathBuf],
    home: &Path,
    walked: impl Fn(&Path) -> bool,
) -> Project {
    let known = live_folders.iter().chain(project_roots).find(|path| encode(path) == folder_name);
    if let Some(path) = known {
        return Project::Found { path: path.clone() };
    }
    if folder_name.starts_with('-') {
        let decoded = PathBuf::from(folder_name.replace('-', "/"));
        if walked(&decoded) {
            return Project::Found { path: decoded };
        }
    }
    let prefix = format!("{}-", encode(home));
    let name = folder_name.strip_prefix(&prefix).unwrap_or(folder_name);
    Project::NotFound { name: name.to_owned() }
}

/// Whether an assistant works in the project now: in a folder of its name or below it (by name, which also holds
/// when the project was not found), or inside the found project.
pub(crate) fn in_use(project: &Project, folder_name: &str, live_folders: &BTreeSet<PathBuf>) -> bool {
    live_folders
        .iter()
        .any(|live| named(live, folder_name) || matches!(project, Project::Found { path } if live.starts_with(path)))
}

/// Whether an assistant works in a folder of the name `folder_name` or below it.
pub(crate) fn in_use_by_name(folder_name: &str, live_folders: &BTreeSet<PathBuf>) -> bool {
    live_folders.iter().any(|live| named(live, folder_name))
}

/// Whether `live` encodes to `folder_name`, or is below a folder that does.
fn named(live: &Path, folder_name: &str) -> bool {
    let encoded = encode(live);
    encoded == folder_name || encoded.strip_prefix(folder_name).is_some_and(|rest| rest.starts_with('-'))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};

    use super::{Project, encode, in_use, in_use_by_name, project_of};

    fn set(paths: &[&str]) -> BTreeSet<PathBuf> {
        paths.iter().map(PathBuf::from).collect()
    }

    mod negative {
        use super::*;

        #[test]
        fn a_sibling_with_a_longer_name_does_not_make_a_project_in_use() {
            let project = Project::Found { path: PathBuf::from("/a/b") };
            assert!(!in_use(&project, "-a-b", &set(&["/a/bc/d"])));
        }

        #[test]
        fn a_decoded_path_the_walk_did_not_see_is_not_found() {
            let project = project_of("-Users-me-code-app", &set(&[]), &[], Path::new("/Users/me"), |_| false);
            assert_eq!(project, Project::NotFound { name: "code-app".to_owned() });
        }

        #[test]
        fn a_candidate_of_another_encoding_is_not_taken() {
            let roots = vec![PathBuf::from("/Users/me/other")];
            let project =
                project_of("-Users-me-app", &set(&["/Users/me/elsewhere"]), &roots, Path::new("/Users/me"), |_| false);
            assert_eq!(project, Project::NotFound { name: "app".to_owned() });
        }

        #[test]
        fn not_found_strips_only_the_homes_prefix() {
            let home = Path::new("/Users/me");
            let name = |folder: &str| match project_of(folder, &set(&[]), &[], home, |_| false) {
                Project::NotFound { name } => name,
                Project::Found { .. } => String::new(),
            };
            assert_eq!(name("-Users-me-work"), "work");
            assert_eq!(name("-Users-meow-work"), "-Users-meow-work");
            assert_eq!(name("-opt-work"), "-opt-work");
        }

        #[test]
        fn a_folder_of_another_name_or_a_longer_one_is_not_in_use_by_name() {
            assert!(!in_use_by_name("-a-b", &set(&["/a/bc", "/a/c", "/a"])));
            assert!(!in_use_by_name("-a-b", &set(&[])));
        }

        #[test]
        fn a_sibling_folder_does_not_make_a_project_in_use() {
            let project = Project::Found { path: PathBuf::from("/a/b") };
            assert!(!in_use(&project, "-a-b", &set(&["/a/bc"])));
        }
    }

    mod positive {
        use super::*;

        #[test]
        fn an_assistant_in_a_subfolder_of_a_not_found_project_makes_it_in_use() {
            let project = Project::NotFound { name: "proj".to_owned() };
            assert!(in_use(&project, "-x-proj", &set(&["/x/proj/sub"])));
        }

        #[test]
        fn an_assistant_in_a_subfolder_of_a_lossy_twin_makes_it_in_use() {
            let project = Project::Found { path: PathBuf::from("/a/b-c") };
            assert!(in_use(&project, "-a-b-c", &set(&["/a/b/c/d"])));
        }

        #[test]
        fn a_folder_of_the_name_or_below_it_is_in_use_by_name() {
            assert!(in_use_by_name("-a-b", &set(&["/a/b"])));
            assert!(in_use_by_name("-a-b", &set(&["/x", "/a/b/c"])));
        }

        #[test]
        fn a_live_folder_names_the_project() {
            let project = project_of("-a-b", &set(&["/a/b"]), &[], Path::new("/Users/me"), |_| false);
            assert_eq!(project, Project::Found { path: PathBuf::from("/a/b") });
            assert_eq!(project.title(), "b");
        }

        #[test]
        fn a_found_projects_root_names_it() {
            let roots = vec![PathBuf::from("/a/b")];
            let project = project_of("-a-b", &set(&[]), &roots, Path::new("/Users/me"), |_| false);
            assert_eq!(project, Project::Found { path: PathBuf::from("/a/b") });
        }

        #[test]
        fn a_walked_decoded_path_names_it() {
            let project = project_of("-a-b", &set(&[]), &[], Path::new("/Users/me"), |path| path == Path::new("/a/b"));
            assert_eq!(project, Project::Found { path: PathBuf::from("/a/b") });
        }

        #[test]
        fn dots_underscores_and_spaces_match_by_encoding() {
            let path = "/Users/me/my.proj_x y";
            assert_eq!(encode(Path::new(path)), "-Users-me-my-proj-x-y");
            let project = project_of("-Users-me-my-proj-x-y", &set(&[path]), &[], Path::new("/Users/me"), |_| false);
            assert_eq!(project, Project::Found { path: PathBuf::from(path) });
            assert_eq!(project.title(), "my.proj_x y");
        }

        #[test]
        fn an_assistant_inside_the_project_makes_it_in_use() {
            let project = Project::Found { path: PathBuf::from("/a/b") };
            assert!(in_use(&project, "-a-b", &set(&["/a/b/src"])));
            let gone = Project::NotFound { name: "b".to_owned() };
            assert!(in_use(&gone, "-a-b", &set(&["/a/b"])));
        }
    }
}
