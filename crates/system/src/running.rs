//! `MacRunningApps`: the processes that run from a bundle, as their apps.

use std::collections::HashMap;
use std::path::PathBuf;

use fresher_core::{BundleId, ProcessEntry, RunningApp, RunningApps, SystemError, WorkingFolder};
use fresher_macos::{Process, all_processes, current_user, process, process_owner, running_processes, working_folder};

use crate::bundle::{Bundle, is_bundle, read_bundle};

/// The running apps of the process table: every process whose executable the system names, the user's own and,
/// where the system allows it, other users' services.
#[derive(Clone, Copy, Debug, Default)]
pub struct MacRunningApps;

impl MacRunningApps {
    pub const fn new() -> Self {
        Self
    }
}

impl RunningApps for MacRunningApps {
    fn list(&self) -> Result<Vec<RunningApp>, SystemError> {
        let processes = running_processes().map_err(|error| SystemError { reason: error.to_string() })?;
        Ok(apps_of(processes.into_iter().filter_map(|process| process.executable)))
    }

    /// Every process but this one, named by its short name or, when that cannot be read, by its executable's file
    /// name; a process whose name and executable both cannot be read has no name: it may be anything.
    fn processes(&self) -> Result<Vec<ProcessEntry>, SystemError> {
        let processes = all_processes().map_err(|error| SystemError { reason: error.to_string() })?;
        Ok(entries_of(processes))
    }

    /// `OtherUser` when the owner's id is read and is not this user's, or when the owner, the name and the executable
    /// all cannot be read: the system hides those only of another user's or a protected process, or of one that
    /// ended. A process whose
    /// owner alone cannot be read cannot be told, so it is `Unknown`.
    fn working_folder(&self, pid: u32) -> WorkingFolder {
        let Ok(pid) = i32::try_from(pid) else { return WorkingFolder::Unknown };
        match process_owner(pid) {
            Ok(owner) if owner != current_user() => return WorkingFolder::OtherUser,
            Ok(_) => {}
            Err(_) => return owner_unread(&process(pid)),
        }
        match working_folder(pid) {
            Ok(Some(folder)) => WorkingFolder::At(folder),
            _ => WorkingFolder::Unknown,
        }
    }
}

/// The process entries of `processes`: a pid that is not positive is dropped; a process whose short name was not
/// read is named by its executable's file name, and has no name when that was not read either.
pub(crate) fn entries_of(processes: impl IntoIterator<Item = Process>) -> Vec<ProcessEntry> {
    processes
        .into_iter()
        .filter_map(|process| {
            let pid = u32::try_from(process.pid).ok()?;
            let from_executable = || process.executable.as_deref()?.file_name()?.to_str().map(str::to_owned);
            let name = process.name.clone().or_else(from_executable);
            Some(ProcessEntry { pid, name })
        })
        .collect()
}

/// Where `process`, whose owner could not be read, works: another user's when its name and executable cannot be
/// read either, as the system hides all three only of another user's or a protected process; otherwise unknown.
pub(crate) fn owner_unread(process: &Process) -> WorkingFolder {
    if process.name.is_none() && process.executable.is_none() {
        WorkingFolder::OtherUser
    } else {
        WorkingFolder::Unknown
    }
}

/// The app of each executable that runs from a bundle: the ids of every enclosing bundle (innermost first) and the
/// name of the outermost one. An executable outside any bundle, or whose bundles have no id, gives no app. Each
/// bundle is read once; the same app from several processes is listed once.
pub(crate) fn apps_of(executables: impl IntoIterator<Item = PathBuf>) -> Vec<RunningApp> {
    let mut read: HashMap<PathBuf, Option<Bundle>> = HashMap::new();
    let mut apps: Vec<RunningApp> = Vec::new();
    for executable in executables {
        let bundles: Vec<Bundle> = executable
            .ancestors()
            .skip(1)
            .filter(|folder| is_bundle(folder))
            .filter_map(|folder| read.entry(folder.to_path_buf()).or_insert_with(|| read_bundle(folder)).clone())
            .collect();
        let Some(outermost) = bundles.last() else { continue };
        let app = RunningApp {
            name: outermost.name.clone(),
            bundle_ids: bundles.iter().map(|bundle| bundle.id.clone()).collect::<Vec<BundleId>>(),
        };
        if !apps.contains(&app) {
            apps.push(app);
        }
    }
    apps
}

#[cfg(test)]
mod tests {
    mod negative {
        use std::fs;
        use std::process::Command;

        use fresher_core::{RunningApps, WorkingFolder};

        use fresher_macos::Process;

        use crate::running::{MacRunningApps, apps_of, entries_of, owner_unread};

        fn process(pid: i32, name: Option<&str>, executable: Option<&str>) -> Process {
            Process { pid, name: name.map(str::to_owned), executable: executable.map(Into::into) }
        }

        #[test]
        fn a_pid_that_is_not_positive_is_dropped() {
            assert_eq!(entries_of([process(-1, Some("x"), None), process(-7, None, None)]), []);
        }

        #[test]
        fn a_process_with_a_name_or_an_executable_whose_owner_cannot_be_read_cannot_be_told() {
            assert_eq!(owner_unread(&process(7, Some("claude.exe"), None)), WorkingFolder::Unknown);
            assert_eq!(owner_unread(&process(7, None, Some("/bin/claude"))), WorkingFolder::Unknown);
        }

        #[test]
        fn an_executable_outside_a_bundle_or_in_one_without_an_id_gives_no_app() {
            let root = tempfile::tempdir().unwrap();
            let nameless = root.path().join("Nameless.app");
            fs::create_dir_all(nameless.join("Contents/MacOS")).unwrap();

            let apps = apps_of([
                root.path().join("bin/tool"),
                nameless.join("Contents/MacOS/Nameless"),
                "/nonexistent/Gone.app/Contents/MacOS/Gone".into(),
            ]);

            assert_eq!(apps, []);
        }

        /// A process that ended hides its owner, name and executable as another user's does: it works nowhere.
        #[test]
        fn a_pid_that_is_not_running_is_ignored_as_another_users() {
            let mut child = Command::new("/bin/sleep").arg("0").spawn().unwrap();
            let pid = child.id();
            child.wait().unwrap();

            assert_eq!(MacRunningApps::new().working_folder(pid), WorkingFolder::OtherUser);
        }
    }

    mod positive {
        use std::process::Command;

        use fresher_core::{BundleId, ProcessEntry, RunningApps, WorkingFolder};

        use crate::bundle::fixture::{app, bundle};
        use fresher_macos::Process;

        use crate::running::{MacRunningApps, apps_of, entries_of, owner_unread};

        fn process(pid: i32, name: Option<&str>, executable: Option<&str>) -> Process {
            Process { pid, name: name.map(str::to_owned), executable: executable.map(Into::into) }
        }

        #[test]
        fn a_process_is_named_by_its_short_name_then_its_executable_or_listed_without_a_name() {
            let entries = entries_of([
                process(7, None, None),
                process(8, Some("claude.exe"), Some("/opt/x/other")),
                process(9, None, Some("/sbin/launchd")),
                process(10, None, Some("/Users/me/.local/bin/claude")),
            ]);

            let named = |pid, name: Option<&str>| ProcessEntry { pid, name: name.map(str::to_owned) };
            assert_eq!(
                entries,
                [named(7, None), named(8, Some("claude.exe")), named(9, Some("launchd")), named(10, Some("claude"))]
            );
        }

        #[test]
        fn a_process_whose_owner_name_and_executable_cannot_be_read_is_another_users() {
            assert_eq!(owner_unread(&process(1, None, None)), WorkingFolder::OtherUser);
        }

        #[test]
        fn a_helper_gives_its_own_id_and_its_apps_under_the_apps_name() {
            let root = tempfile::tempdir().unwrap();
            let editor = app(root.path(), "Editor", "com.example.Editor");
            let helper = bundle(
                &editor.join("Contents/Frameworks/Editor Helper.app"),
                &[("CFBundleIdentifier", "com.example.Editor.Helper"), ("CFBundleName", "Editor Helper")],
            );

            let apps = apps_of([
                helper.join("Contents/MacOS/Editor Helper"),
                editor.join("Contents/MacOS/Editor"),
                editor.join("Contents/MacOS/Editor"),
            ]);

            let id = |id| BundleId::new(id).unwrap();
            assert_eq!(apps.len(), 2);
            assert_eq!(apps[0].name, "Editor");
            assert_eq!(apps[0].bundle_ids, [id("com.example.Editor.Helper"), id("com.example.Editor")]);
            assert_eq!(apps[1].bundle_ids, [id("com.example.Editor")]);
        }

        #[test]
        fn this_macs_processes_include_a_child_by_its_short_name() {
            let mut child = Command::new("/bin/sleep").arg("5").spawn().unwrap();

            let processes = MacRunningApps::new().processes();

            child.kill().unwrap();
            child.wait().unwrap();
            let processes = processes.unwrap();
            let sleeping = processes.iter().find(|process| process.pid == child.id()).unwrap();
            assert_eq!(sleeping.name.as_deref(), Some("sleep"));
        }

        #[test]
        fn the_working_folder_of_a_child_is_at_its_folder() {
            let folder = tempfile::tempdir().unwrap();
            let canonical = folder.path().canonicalize().unwrap();
            let mut child = Command::new("/bin/sleep").arg("5").current_dir(&canonical).spawn().unwrap();

            let read = MacRunningApps::new().working_folder(child.id());

            child.kill().unwrap();
            child.wait().unwrap();
            assert_eq!(read, WorkingFolder::At(canonical));
        }

        /// Reads this Mac's process table, read-only: the call itself must succeed.
        #[test]
        fn the_process_table_of_this_mac_can_be_listed() {
            assert!(RunningApps::list(&MacRunningApps::new()).is_ok());
        }
    }
}
