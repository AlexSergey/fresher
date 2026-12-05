//! The system's interface on macOS: System Settings at a privacy pane, Finder, and the default browser at the
//! product's website, all through `/usr/bin/open`.

use std::path::Path;
use std::sync::Arc;

use fresher_core::{CancelToken, Capability, CommandRunner, SystemUi, SystemUiError};
use fresher_macos::{OPEN, Pane, open_args, open_folder_args, pane_of, reveal_args};

use crate::access::guard_of;

/// The product's website at its download section, where the latest version and its release date stand: the only
/// address the app ever opens. The browser loads it, as a program of its own; the app makes no request.
pub(crate) const WEBSITE: &str = "https://getfresher.app/#install";

/// Opens System Settings and Finder with `/usr/bin/open`, on the user's click only.
pub struct MacSystemUi {
    commands: Arc<dyn CommandRunner>,
}

impl std::fmt::Debug for MacSystemUi {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("MacSystemUi").finish_non_exhaustive()
    }
}

impl MacSystemUi {
    /// The interface that runs `/usr/bin/open` through `commands`.
    pub fn new(commands: Arc<dyn CommandRunner>) -> Self {
        Self { commands }
    }

    /// Runs `/usr/bin/open` with `args`. A fresh token: the call is the user's click, and `open` returns at once.
    fn open(&self, args: &[&str]) -> Result<(), SystemUiError> {
        match self.commands.run(OPEN, args, &CancelToken::new()) {
            Ok(output) if output.status == 0 => Ok(()),
            Ok(output) => Err(SystemUiError::Failed {
                reason: format!("{OPEN} exited with status {}: {}", output.status, output.stderr.trim()),
            }),
            Err(error) => Err(SystemUiError::Failed { reason: error.to_string() }),
        }
    }
}

impl SystemUi for MacSystemUi {
    fn open_access_settings(&self, capability: &Capability) -> Result<(), SystemUiError> {
        let pane = match capability {
            Capability::AppManagement => Pane::AppManagement,
            _ => pane_of(guard_of(*capability).ok_or(SystemUiError::Unsupported)?),
        };
        self.open(&open_args(pane))
    }

    /// Refuses a path that is not text, or not there (`lstat`, never opened), before anything runs: Finder would only
    /// fail.
    fn reveal(&self, path: &Path) -> Result<(), SystemUiError> {
        let [flag, shown] = reveal_args(path);
        let not_text = || SystemUiError::Failed { reason: "the path is not valid UTF-8".into() };
        let args = [flag.to_str().ok_or_else(not_text)?, shown.to_str().ok_or_else(not_text)?];
        if path.symlink_metadata().is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound) {
            return Err(SystemUiError::NotThere);
        }
        self.open(&args)
    }

    /// Refuses a path that is not absolute before anything runs (`open` would resolve it against its own folder), and
    /// one that is not a folder reached through no link in any of its names: a Trash folder replaced by a link to an
    /// app, or by a program, is never handed to `open`. Finder is named, so it only shows the folder. The names are
    /// checked with `lstat`, never opened: the Trash is a protected folder that the app may not read (no Full Disk
    /// Access), while Finder may.
    fn open_folder(&self, path: &Path) -> Result<(), SystemUiError> {
        if !path.is_absolute() {
            return Err(SystemUiError::Failed { reason: "the path is not absolute".into() });
        }
        if !is_folder_through_no_link(path) {
            return Err(SystemUiError::Failed { reason: "the path is not a folder reached through no link".into() });
        }
        let not_text = || SystemUiError::Failed { reason: "the path is not valid UTF-8".into() };
        let [app_flag, finder, path] = open_folder_args(path);
        let args = [app_flag.to_str().ok_or_else(not_text)?, finder.to_str().ok_or_else(not_text)?];
        self.open(&[args[0], args[1], path.to_str().ok_or_else(not_text)?])
    }

    fn open_website(&self) -> Result<(), SystemUiError> {
        self.open(&[WEBSITE])
    }
}

/// Whether `path` and each of its ancestors is a folder and not a link, by `lstat` alone (no read permission needed).
fn is_folder_through_no_link(path: &Path) -> bool {
    path.ancestors().all(|name| std::fs::symlink_metadata(name).is_ok_and(|status| status.is_dir()))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use fresher_testing::FakeCommandRunner;

    use crate::MacSystemUi;

    fn ui(runner: &Arc<FakeCommandRunner>) -> MacSystemUi {
        MacSystemUi::new(Arc::clone(runner) as _)
    }

    mod negative {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt as _;
        use std::path::Path;
        use std::sync::Arc;

        use fresher_core::{Capability, CommandRunError, SystemUi, SystemUiError, ToolId};
        use fresher_macos::{Pane, pane_address};
        use fresher_testing::FakeCommandRunner;

        use super::ui;
        use crate::system_ui::WEBSITE;

        #[test]
        fn reveal_of_a_path_that_is_not_there_runs_nothing() {
            let temp = tempfile::tempdir().unwrap();
            let runner = Arc::new(FakeCommandRunner::default());

            assert_eq!(ui(&runner).reveal(&temp.path().join("gone")), Err(SystemUiError::NotThere));
            assert_eq!(runner.calls(), Vec::<String>::new());
        }

        #[test]
        fn a_tool_has_no_settings_pane() {
            let runner = Arc::new(FakeCommandRunner::default());
            let tool = Capability::Tool(ToolId::new("docker").unwrap());

            assert_eq!(ui(&runner).open_access_settings(&tool), Err(SystemUiError::Unsupported));
            assert_eq!(runner.calls(), Vec::<String>::new());
        }

        #[test]
        fn a_failed_open_is_reported_as_a_system_ui_error() {
            let address = pane_address(Pane::FullDiskAccess);
            let exiting = Arc::new(FakeCommandRunner::default().exiting(&format!("/usr/bin/open {address}"), 1));
            let temp = tempfile::tempdir().unwrap();
            let item = std::fs::canonicalize(temp.path()).unwrap();
            let error = CommandRunError::Failed { program: "/usr/bin/open".into(), reason: "no".into() };
            let failing =
                Arc::new(FakeCommandRunner::default().failing(&format!("/usr/bin/open -R {}", item.display()), error));

            let exited = ui(&exiting).open_access_settings(&Capability::AllFiles);
            let failed = ui(&failing).reveal(&item);

            assert!(matches!(exited, Err(SystemUiError::Failed { .. })), "{exited:?}");
            assert!(matches!(failed, Err(SystemUiError::Failed { .. })), "{failed:?}");
        }

        #[test]
        fn a_path_that_is_not_utf8_is_not_revealed() {
            let runner = Arc::new(FakeCommandRunner::default());
            let path = Path::new(OsStr::from_bytes(b"/tmp/not-\xFF-text"));

            let result = ui(&runner).reveal(path);

            assert!(matches!(result, Err(SystemUiError::Failed { .. })), "{result:?}");
            assert_eq!(runner.calls(), Vec::<String>::new());
        }

        #[test]
        fn a_relative_folder_is_not_opened_and_nothing_runs() {
            let runner = Arc::new(FakeCommandRunner::default());

            let result = ui(&runner).open_folder(Path::new(".Trash"));

            assert_eq!(result, Err(SystemUiError::Failed { reason: "the path is not absolute".into() }));
            assert_eq!(runner.calls(), Vec::<String>::new());
        }

        #[test]
        fn a_folder_replaced_by_a_link_or_a_program_is_not_opened_and_nothing_runs() {
            let temp = tempfile::tempdir().unwrap();
            let root = std::fs::canonicalize(temp.path()).unwrap();
            std::fs::create_dir(root.join("App.app")).unwrap();
            std::os::unix::fs::symlink(root.join("App.app"), root.join(".Trash")).unwrap();
            std::fs::write(root.join("program"), b"#!/bin/sh\n").unwrap();
            std::fs::create_dir(root.join("real")).unwrap();
            std::os::unix::fs::symlink(root.join("real"), root.join("linked")).unwrap();
            let runner = Arc::new(FakeCommandRunner::default());

            for path in [root.join(".Trash"), root.join("program"), root.join("linked/inner"), root.join("missing")] {
                let result = ui(&runner).open_folder(&path);

                assert!(matches!(result, Err(SystemUiError::Failed { .. })), "{path:?}: {result:?}");
            }
            assert_eq!(runner.calls(), Vec::<String>::new());
        }

        #[test]
        fn a_folder_path_that_is_not_utf8_is_not_opened() {
            let runner = Arc::new(FakeCommandRunner::default());
            let path = Path::new(OsStr::from_bytes(b"/tmp/not-\xFF-text"));

            let result = ui(&runner).open_folder(path);

            assert!(matches!(result, Err(SystemUiError::Failed { .. })), "{result:?}");
            assert_eq!(runner.calls(), Vec::<String>::new());
        }

        #[test]
        fn a_failing_open_of_the_website_is_a_system_ui_error() {
            let exiting = Arc::new(FakeCommandRunner::default().exiting(&format!("/usr/bin/open {WEBSITE}"), 1));

            let result = ui(&exiting).open_website();

            assert!(matches!(result, Err(SystemUiError::Failed { .. })), "{result:?}");
        }

        #[test]
        fn the_website_is_never_a_plain_http_or_another_address() {
            assert!(WEBSITE.starts_with("https://"), "{WEBSITE}");
            assert!(!WEBSITE.contains('?'), "no query, no tracking mark: {WEBSITE}");
            assert_eq!(WEBSITE, "https://getfresher.app/#install");
        }

        #[test]
        fn a_failing_open_of_a_folder_is_a_system_ui_error() {
            let temp = tempfile::tempdir().unwrap();
            let folder = std::fs::canonicalize(temp.path()).unwrap();
            let call = format!("/usr/bin/open -a Finder {}", folder.display());
            let exiting = Arc::new(FakeCommandRunner::default().exiting(&call, 1));
            let error = CommandRunError::Failed { program: "/usr/bin/open".into(), reason: "no".into() };
            let failing = Arc::new(FakeCommandRunner::default().failing(&call, error));

            let exited = ui(&exiting).open_folder(&folder);
            let failed = ui(&failing).open_folder(&folder);

            assert!(matches!(exited, Err(SystemUiError::Failed { .. })), "{exited:?}");
            assert!(matches!(failed, Err(SystemUiError::Failed { .. })), "{failed:?}");
        }
    }

    mod positive {
        use std::sync::Arc;

        use fresher_core::{Capability, GuardedFolder, SystemUi, VolumeKind};
        use fresher_macos::{Pane, pane_address};
        use fresher_testing::FakeCommandRunner;

        use super::ui;

        #[test]
        fn open_access_settings_runs_open_with_the_pane_address() {
            let open = |pane| format!("/usr/bin/open {}", pane_address(pane));
            let runner = Arc::new(
                FakeCommandRunner::default()
                    .answering(&open(Pane::FullDiskAccess), "")
                    .answering(&open(Pane::FilesAndFolders), "")
                    .answering(&open(Pane::PrivacyAndSecurity), "")
                    .answering(&open(Pane::AppManagement), ""),
            );
            let ui = ui(&runner);

            for capability in [
                Capability::AllFiles,
                Capability::Folder(GuardedFolder::Documents),
                Capability::Volume(VolumeKind::Network),
                Capability::OtherAppsData,
                Capability::AppManagement,
            ] {
                assert_eq!(ui.open_access_settings(&capability), Ok(()), "{capability:?}");
            }

            assert_eq!(
                runner.calls(),
                [
                    "/usr/bin/open x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles",
                    "/usr/bin/open x-apple.systempreferences:com.apple.preference.security?Privacy_FilesAndFolders",
                    "/usr/bin/open x-apple.systempreferences:com.apple.preference.security?Privacy_FilesAndFolders",
                    "/usr/bin/open x-apple.systempreferences:com.apple.preference.security?Privacy",
                    "/usr/bin/open x-apple.systempreferences:com.apple.preference.security?Privacy_AppBundles",
                ]
            );
        }

        #[test]
        fn reveal_runs_open_with_dash_r_and_the_path() {
            let temp = tempfile::tempdir().unwrap();
            let item = std::fs::canonicalize(temp.path()).unwrap().join("a b it's");
            std::fs::write(&item, "x").unwrap();
            let call = format!("/usr/bin/open -R {}", item.display());
            let runner = Arc::new(FakeCommandRunner::default().answering(&call, ""));

            assert_eq!(ui(&runner).reveal(&item), Ok(()));
            assert_eq!(runner.calls(), [call]);
        }

        #[test]
        fn a_folder_the_app_may_not_read_is_still_opened_with_finder() {
            use std::os::unix::fs::PermissionsExt as _;

            let temp = tempfile::tempdir().unwrap();
            let folder = std::fs::canonicalize(temp.path()).unwrap().join(".Trash");
            std::fs::create_dir(&folder).unwrap();
            std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o000)).unwrap();
            let call = format!("/usr/bin/open -a Finder {}", folder.display());
            let runner = Arc::new(FakeCommandRunner::default().answering(&call, ""));

            let result = ui(&runner).open_folder(&folder);

            std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
            assert_eq!(result, Ok(()));
            assert_eq!(runner.calls(), [call]);
        }

        #[test]
        fn open_website_runs_open_with_the_download_section_of_getfresher_app() {
            let runner =
                Arc::new(FakeCommandRunner::default().answering("/usr/bin/open https://getfresher.app/#install", ""));

            assert_eq!(ui(&runner).open_website(), Ok(()));
            assert_eq!(runner.calls(), ["/usr/bin/open https://getfresher.app/#install"]);
        }

        #[test]
        fn open_folder_runs_open_with_finder_and_the_path() {
            let temp = tempfile::tempdir().unwrap();
            let folder = std::fs::canonicalize(temp.path()).unwrap().join("a b");
            std::fs::create_dir(&folder).unwrap();
            let call = format!("/usr/bin/open -a Finder {}", folder.display());
            let runner = Arc::new(FakeCommandRunner::default().answering(&call, ""));

            assert_eq!(ui(&runner).open_folder(&folder), Ok(()));
            assert_eq!(runner.calls(), [call]);
        }
    }
}
