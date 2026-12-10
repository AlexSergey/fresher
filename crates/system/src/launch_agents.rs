//! The user's launch agents that name the program they run: what proves an agent is an app's, by its program inside
//! the app's bundle.

use std::fs;
use std::path::{Component, Path, PathBuf};

use fresher_core::LaunchAgent;
use fresher_core::plist::read_strings;

use crate::bundle::read_capped;

/// The key of the program a launch agent runs, a top-level string.
const PROGRAM: &str = "Program";

/// The launch agents of `folder`, by property list: each regular `*.plist` file directly in it (a link is not
/// followed) of at most `MAX_PLIST` bytes whose top-level `Program` is an absolute path with no `..` in it. Anything
/// else is skipped: a file that cannot be read or parsed, an agent that names its program only in
/// `ProgramArguments`, a relative program. Nothing is logged of a path.
pub(crate) fn launch_agents(folder: &Path) -> Vec<LaunchAgent> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            tracing::debug!(%error, "the launch agents folder cannot be read");
            return Vec::new();
        }
    };
    let mut agents: Vec<LaunchAgent> =
        entries.filter_map(Result::ok).filter_map(|entry| agent(&entry.path())).collect();
    agents.sort_by(|a, b| a.plist.cmp(&b.plist));
    agents
}

/// The agent of the property list at `plist`, when it names its program as `launch_agents` asks.
fn agent(plist: &Path) -> Option<LaunchAgent> {
    if plist.extension().is_none_or(|extension| extension != "plist") {
        return None;
    }
    let Some(bytes) = read_capped(plist) else {
        tracing::debug!("a launch agent is not a regular file of at most the property list cap");
        return None;
    };
    let strings = match read_strings(&bytes) {
        Ok(strings) => strings,
        Err(error) => {
            tracing::debug!(%error, "a launch agent cannot be read");
            return None;
        }
    };
    let program = PathBuf::from(strings.get(PROGRAM)?);
    if !is_plain_absolute(&program) {
        tracing::debug!("a launch agent's program is not a plain absolute path");
        return None;
    }
    Some(LaunchAgent { plist: plist.to_path_buf(), program })
}

/// Whether `path` is absolute and never climbs (`..`): its prefix is then the folders it is in.
fn is_plain_absolute(path: &Path) -> bool {
    path.is_absolute()
        && path.components().all(|component| matches!(component, Component::RootDir | Component::Normal(_)))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    /// An XML launch agent of `entries` (string values), after `padding` spaces inside its dictionary.
    fn xml(entries: &[(&str, &str)], padding: usize) -> String {
        let body: String =
            entries.iter().map(|(key, value)| ["<key>", key, "</key><string>", value, "</string>"].concat()).collect();
        let padding = " ".repeat(padding);
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\"><dict>{padding}{body}<key>RunAtLoad</key><true/></dict></plist>\n"
        )
    }

    /// Writes `contents` at `<folder>/<name>`.
    fn write(folder: &Path, name: &str, contents: impl AsRef<[u8]>) -> PathBuf {
        let path = folder.join(name);
        fs::write(&path, contents).unwrap();
        path
    }

    const PROGRAM: &str = "/Applications/Editor.app/Contents/MacOS/agent";

    mod negative {
        use std::os::unix::fs::symlink;

        use super::{PROGRAM, write, xml};
        use crate::launch_agents::launch_agents;
        use fresher_core::plist::MAX_PLIST;

        #[test]
        fn a_link_is_not_read() {
            let root = tempfile::tempdir().unwrap();
            let agents = root.path().join("LaunchAgents");
            std::fs::create_dir(&agents).unwrap();
            let real = write(root.path(), "real.plist", xml(&[("Label", "x"), ("Program", PROGRAM)], 0));
            symlink(&real, agents.join("com.example.Editor.plist")).unwrap();

            assert_eq!(launch_agents(&agents), []);
        }

        #[test]
        fn a_file_over_the_cap_is_skipped() {
            let root = tempfile::tempdir().unwrap();
            let entries = [("Label", "x"), ("Program", PROGRAM)];
            let spare = MAX_PLIST - xml(&entries, 0).len();
            write(root.path(), "large.plist", xml(&entries, spare + 1));
            write(root.path(), "small.plist", xml(&entries, spare));

            let agents = launch_agents(root.path());

            assert_eq!(agents.len(), 1);
            assert_eq!(agents[0].plist, root.path().join("small.plist"));
        }

        #[test]
        fn an_agent_with_only_program_arguments_is_skipped() {
            let root = tempfile::tempdir().unwrap();
            let plist = "<?xml version=\"1.0\"?>\n<plist version=\"1.0\"><dict><key>Label</key><string>x</string>\
                 <key>ProgramArguments</key><array><string>/Applications/Editor.app/Contents/MacOS/agent</string>\
                 </array></dict></plist>\n";
            write(root.path(), "com.example.Editor.plist", plist);

            assert_eq!(launch_agents(root.path()), []);
        }

        #[test]
        fn a_relative_program_is_skipped() {
            let root = tempfile::tempdir().unwrap();
            write(root.path(), "relative.plist", xml(&[("Program", "Editor.app/Contents/MacOS/agent")], 0));
            write(root.path(), "climbs.plist", xml(&[("Program", "/Applications/Editor.app/../../bin/sh")], 0));
            write(root.path(), "empty.plist", xml(&[("Program", "")], 0));

            assert_eq!(launch_agents(root.path()), []);
        }

        #[test]
        fn a_file_that_is_not_a_plist_is_skipped() {
            let root = tempfile::tempdir().unwrap();
            write(root.path(), "text.plist", format!("Program = {PROGRAM}"));
            write(root.path(), "broken.plist", "<plist><dict><key>Program</key>");
            write(root.path(), "agent.txt", xml(&[("Program", PROGRAM)], 0));
            std::fs::create_dir(root.path().join("folder.plist")).unwrap();

            assert_eq!(launch_agents(root.path()), []);
            assert_eq!(launch_agents(&root.path().join("missing")), []);
        }
    }

    mod positive {
        use fresher_core::LaunchAgent;

        use super::{PROGRAM, write, xml};
        use crate::launch_agents::launch_agents;

        /// A binary launch agent of `Label` = `x` and `Program` = [`PROGRAM`], as the system's writer lays it out.
        const BINARY_AGENT: &[u8] = b"bplist00\xd2\x01\x02\x03\x04ULabelWProgramQx\
            _\x10-/Applications/Editor.app/Contents/MacOS/agent\x08\x0d\x13\x1b\x1d\
            \x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x05\
            \x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00M";

        #[test]
        fn an_xml_agent_s_program_is_read() {
            let root = tempfile::tempdir().unwrap();
            let plist = write(root.path(), "com.example.Editor.plist", xml(&[("Label", "x"), ("Program", PROGRAM)], 0));

            assert_eq!(launch_agents(root.path()), [LaunchAgent { plist, program: PROGRAM.into() }]);
        }

        #[test]
        fn a_binary_agent_s_program_is_read() {
            let root = tempfile::tempdir().unwrap();
            let second = write(root.path(), "b.plist", BINARY_AGENT);
            let first = write(root.path(), "a.plist", BINARY_AGENT);

            assert_eq!(
                launch_agents(root.path()),
                [
                    LaunchAgent { plist: first, program: PROGRAM.into() },
                    LaunchAgent { plist: second, program: PROGRAM.into() },
                ]
            );
        }
    }
}
