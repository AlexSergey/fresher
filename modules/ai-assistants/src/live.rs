//! What assistants work on now: the sessions that are open and the folders they work in, or that it cannot be told.

use std::collections::BTreeSet;
use std::path::PathBuf;

use fresher_core::{PlaceSeen, ProcessEntry, SmallFile, WorkingFolder};

use crate::registry;
use crate::session_id::SessionId;

/// What runs now.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Live {
    Known {
        sessions: BTreeSet<SessionId>,
        folders: BTreeSet<PathBuf>,
    },
    /// Something could not be read or told: nothing of the assistant is offered.
    CannotTell,
}

impl Live {
    /// The folders worked in now; `None` when it cannot be told.
    pub(crate) fn folders(&self) -> Option<&BTreeSet<PathBuf>> {
        match self {
            Self::Known { folders, .. } => Some(folders),
            Self::CannotTell => None,
        }
    }
}

/// What `live` decides from.
pub(crate) struct LiveInputs<'a> {
    /// The process table, or that it could not be listed.
    pub processes: Result<&'a [ProcessEntry], ()>,
    /// What the walk saw of the running sessions' place.
    pub registry_seen: PlaceSeen,
    /// Each running session's file, with the process id its name holds.
    pub registry: Vec<(u32, SmallFile)>,
    /// Whether the registry holds a `.json` entry that is not a running session's file: one may be open unseen.
    pub odd_registry: bool,
    /// The short names of the assistant's process.
    pub assistant_names: &'a [String],
}

/// The sessions open and the folders worked in now; any doubt is `CannotTell`. A process of another user is
/// ignored, a file of a process that ended is ignored, and any process of a pid counts (a reused pid keeps).
/// A process whose name cannot be read may be an assistant, so its folder is asked too.
pub(crate) fn live(inputs: LiveInputs<'_>, working_folder: impl Fn(u32) -> WorkingFolder) -> Live {
    let LiveInputs { processes, registry_seen, registry, odd_registry, assistant_names } = inputs;
    let Ok(processes) = processes else { return Live::CannotTell };
    if !registry_seen.is_complete() || odd_registry {
        return Live::CannotTell;
    }
    let mut sessions = BTreeSet::new();
    let mut folders = BTreeSet::new();
    for (pid, file) in registry {
        if !processes.iter().any(|process| process.pid == pid) {
            continue;
        }
        let SmallFile::Text(text) = &file else { return Live::CannotTell };
        let Some((id, folder)) = registry::read(text) else { return Live::CannotTell };
        sessions.insert(id);
        folders.insert(folder);
    }
    for process in processes {
        let possible = process.name.as_ref().is_none_or(|name| assistant_names.contains(name));
        if !possible {
            continue;
        }
        match working_folder(process.pid) {
            WorkingFolder::At(folder) => {
                folders.insert(folder);
            }
            WorkingFolder::OtherUser => {}
            WorkingFolder::Unknown => return Live::CannotTell,
        }
    }
    Live::Known { sessions, folders }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use fresher_core::{PlaceSeen, ProcessEntry, SmallFile, WorkingFolder};

    use super::{Live, LiveInputs, live};

    const ID: &str = "0a1b2c3d-4e5f-6789-abcd-ef0123456789";

    fn process(pid: u32, name: &str) -> ProcessEntry {
        ProcessEntry { pid, name: Some(name.into()) }
    }

    fn file(folder: &str) -> SmallFile {
        SmallFile::Text(format!(r#"{{"sessionId":"{ID}","cwd":"{folder}"}}"#))
    }

    fn nothing() -> Live {
        Live::Known { sessions: BTreeSet::new(), folders: BTreeSet::new() }
    }

    fn names() -> Vec<String> {
        vec!["claude.exe".into()]
    }

    fn run(
        processes: Result<&[ProcessEntry], ()>,
        seen: PlaceSeen,
        registry: Vec<(u32, SmallFile)>,
        folder: &WorkingFolder,
    ) -> Live {
        let names = names();
        live(
            LiveInputs { processes, registry_seen: seen, registry, odd_registry: false, assistant_names: &names },
            |_| folder.clone(),
        )
    }

    mod negative {
        use super::*;

        #[test]
        fn a_process_table_error_cannot_tell() {
            let live = run(Err(()), PlaceSeen::Read, vec![], &WorkingFolder::Unknown);
            assert_eq!(live, Live::CannotTell);
        }

        #[test]
        fn an_unread_registry_place_cannot_tell() {
            for seen in [PlaceSeen::Unread, PlaceSeen::Folded, PlaceSeen::NotScanned, PlaceSeen::Unknown] {
                let live = run(Ok(&[]), seen, vec![], &WorkingFolder::Unknown);
                assert_eq!(live, Live::CannotTell, "{seen:?}");
            }
        }

        #[test]
        fn an_odd_registry_entry_cannot_tell() {
            let names = names();
            let inputs = LiveInputs {
                processes: Ok(&[]),
                registry_seen: PlaceSeen::Read,
                registry: vec![],
                odd_registry: true,
                assistant_names: &names,
            };
            assert_eq!(live(inputs, |_| WorkingFolder::Unknown), Live::CannotTell);
        }

        #[test]
        fn a_running_sessions_file_that_is_not_json_cannot_tell() {
            let table = [process(4, "node")];
            let registry = vec![(4, SmallFile::Text("pid 4".into()))];
            assert_eq!(run(Ok(&table), PlaceSeen::Read, registry, &WorkingFolder::Unknown), Live::CannotTell);
        }

        #[test]
        fn a_running_sessions_file_without_a_session_id_cannot_tell() {
            let table = [process(4, "node")];
            let registry = vec![(4, SmallFile::Text(r#"{"cwd":"/work"}"#.into()))];
            assert_eq!(run(Ok(&table), PlaceSeen::Read, registry, &WorkingFolder::Unknown), Live::CannotTell);
        }

        #[test]
        fn a_running_sessions_file_with_a_relative_folder_cannot_tell() {
            let table = [process(4, "node")];
            let registry = vec![(4, file("work"))];
            assert_eq!(run(Ok(&table), PlaceSeen::Read, registry, &WorkingFolder::Unknown), Live::CannotTell);
        }

        #[test]
        fn a_running_sessions_file_that_is_not_text_cannot_tell() {
            let table = [process(4, "node")];
            for unread in [SmallFile::NotText, SmallFile::TooLong, SmallFile::Unreadable, SmallFile::Missing] {
                let registry = vec![(4, unread.clone())];
                let live = run(Ok(&table), PlaceSeen::Read, registry, &WorkingFolder::Unknown);
                assert_eq!(live, Live::CannotTell, "{unread:?}");
            }
        }

        #[test]
        fn an_assistant_whose_folder_cannot_be_read_cannot_tell() {
            let table = [process(9, "claude.exe")];
            assert_eq!(run(Ok(&table), PlaceSeen::Read, vec![], &WorkingFolder::Unknown), Live::CannotTell);
        }

        #[test]
        fn a_file_of_a_process_that_ended_is_ignored() {
            let table = [process(5, "node")];
            let registry = vec![(4, SmallFile::NotText), (6, file("/work"))];
            let live = run(Ok(&table), PlaceSeen::Read, registry, &WorkingFolder::Unknown);
            assert_eq!(live, nothing());
        }

        #[test]
        fn another_users_assistant_is_ignored() {
            let table = [process(9, "claude.exe")];
            let live = run(Ok(&table), PlaceSeen::Read, vec![], &WorkingFolder::OtherUser);
            assert_eq!(live, nothing());
        }

        #[test]
        fn an_unnamed_process_whose_folder_cannot_be_read_cannot_tell() {
            let table = [ProcessEntry { pid: 9, name: None }];
            assert_eq!(run(Ok(&table), PlaceSeen::Read, vec![], &WorkingFolder::Unknown), Live::CannotTell);
        }

        #[test]
        fn a_process_of_another_name_is_ignored() {
            let table = [process(9, "claudette"), process(10, "Claude")];
            let live = run(Ok(&table), PlaceSeen::Read, vec![], &WorkingFolder::Unknown);
            assert_eq!(live, nothing());
        }
    }

    mod positive {
        use std::path::PathBuf;

        use super::*;
        use crate::session_id::SessionId;

        #[test]
        fn a_running_session_adds_its_id_and_folder() {
            let table = [process(4, "node")];
            let live = run(Ok(&table), PlaceSeen::Read, vec![(4, file("/work"))], &WorkingFolder::Unknown);
            let sessions = [SessionId::parse(ID).unwrap()].into();
            assert_eq!(live, Live::Known { sessions, folders: [PathBuf::from("/work")].into() });
        }

        #[test]
        fn an_assistant_process_adds_its_folder() {
            let table = [process(9, "claude.exe")];
            let live = run(Ok(&table), PlaceSeen::Read, vec![], &WorkingFolder::At("/other".into()));
            assert_eq!(live, Live::Known { sessions: BTreeSet::new(), folders: [PathBuf::from("/other")].into() });
        }

        #[test]
        fn an_unnamed_process_adds_its_folder_or_is_ignored_for_another_user() {
            let table = [ProcessEntry { pid: 9, name: None }];
            let live = run(Ok(&table), PlaceSeen::Read, vec![], &WorkingFolder::At("/other".into()));
            assert_eq!(live, Live::Known { sessions: BTreeSet::new(), folders: [PathBuf::from("/other")].into() });
            assert_eq!(run(Ok(&table), PlaceSeen::Read, vec![], &WorkingFolder::OtherUser), nothing());
        }

        #[test]
        fn an_absent_registry_place_is_known() {
            let live = run(Ok(&[]), PlaceSeen::Absent, vec![], &WorkingFolder::Unknown);
            assert_eq!(live, nothing());
        }
    }
}
