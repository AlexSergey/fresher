//! A development build's pretended lack of Full Disk Access (`FRESHER_PRETEND_NO_ACCESS=1`, debug builds only): the
//! access probe answers Full Disk Access as denied, at the engine's start and on every focus, until the user presses
//! Check again (the first-run screen's or Settings'); from then on the real probe answers. Denied only narrows what
//! the app may read: the wrapper never answers more than the real probe does.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fresher_core::{Access, AccessProbe, AccessStatus, Capability, CapabilityState, GuardedPlace};
use tauri::ipc::InvokeMessage;
use tauri::{Manager, Runtime};

/// The commands of the user's Check again: each ends the pretence before it runs.
const CHECKS: [&str; 2] = ["probe_system_access", "refresh_access"];

/// The real probe, answering Full Disk Access as denied while the pretence lasts.
pub(crate) struct PretendNoAccess {
    real: Arc<dyn AccessProbe>,
    pretending: Arc<AtomicBool>,
}

/// Ends the pretence of a [`PretendNoAccess`]: managed by the app, lifted by the user's Check again.
#[derive(Clone, Debug)]
pub(crate) struct PretendSwitch(Arc<AtomicBool>);

impl PretendSwitch {
    /// From now on the real probe answers.
    pub(crate) fn lift(&self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

impl PretendNoAccess {
    /// `real`, pretending until its switch is lifted.
    pub(crate) fn over(real: Arc<dyn AccessProbe>) -> (Self, PretendSwitch) {
        let pretending = Arc::new(AtomicBool::new(true));
        (Self { real, pretending: Arc::clone(&pretending) }, PretendSwitch(pretending))
    }

    fn pretending(&self) -> bool {
        self.pretending.load(Ordering::SeqCst)
    }
}

impl AccessProbe for PretendNoAccess {
    fn status(&self) -> AccessStatus {
        let mut status = self.real.status();
        if self.pretending() {
            match status.capabilities.iter_mut().find(|state| state.capability == Capability::AllFiles) {
                Some(state) => *state = CapabilityState::new(Capability::AllFiles, Access::Denied),
                None => status.capabilities.push(CapabilityState::new(Capability::AllFiles, Access::Denied)),
            }
        }
        status
    }

    fn guarded_places(&self, roots: &[PathBuf]) -> Vec<GuardedPlace> {
        self.real.guarded_places(roots)
    }

    fn try_place(&self, place: &GuardedPlace) -> Access {
        if self.pretending() && place.capability == Capability::AllFiles {
            return Access::Denied;
        }
        self.real.try_place(place)
    }
}

/// Whether `command` is one of the user's Check again.
fn is_check(command: &str) -> bool {
    CHECKS.contains(&command)
}

/// Lifts the app's pretence, when it has one, before a Check again runs; the window's focus is no command and keeps it.
pub(crate) fn observe<R: Runtime>(message: &InvokeMessage<R>) {
    if is_check(message.command())
        && let Some(switch) = message.webview_ref().try_state::<PretendSwitch>()
    {
        switch.lift();
    }
}

#[cfg(test)]
mod tests {
    use fresher_core::{Access, Capability, GuardedFolder, GuardedPlace};

    fn all_files_place() -> GuardedPlace {
        GuardedPlace { path: "/home/Library/Mail".into(), capability: Capability::AllFiles }
    }

    fn desktop_place() -> GuardedPlace {
        GuardedPlace { path: "/home/Desktop".into(), capability: Capability::Folder(GuardedFolder::Desktop) }
    }

    fn granted() -> [(Capability, Access); 2] {
        [(Capability::AllFiles, Access::Granted), (Capability::Folder(GuardedFolder::Desktop), Access::Granted)]
    }

    mod negative {
        use std::sync::Arc;

        use fresher_core::{Access, AccessProbe, Capability, GuardedFolder};
        use fresher_testing::FakeAccess;
        use tauri::Manager;

        use super::{all_files_place, granted};
        use crate::pretend_access::{PretendNoAccess, is_check};
        use crate::testing::Shell;

        #[test]
        fn granted_full_disk_access_is_denied_while_pretending() {
            let (probe, _switch) = PretendNoAccess::over(Arc::new(FakeAccess::with(&granted())));

            let status = probe.status();

            assert_eq!(status.access(&Capability::AllFiles), Access::Denied);
            assert_eq!(status.access(&Capability::Folder(GuardedFolder::Desktop)), Access::Granted);
        }

        #[test]
        fn a_probe_without_full_disk_access_gets_it_denied() {
            let (probe, _switch) = PretendNoAccess::over(Arc::new(FakeAccess::with(&[])));

            assert_eq!(probe.status().access(&Capability::AllFiles), Access::Denied);
        }

        #[test]
        fn a_full_disk_access_place_is_denied_untried_while_pretending() {
            let real = Arc::new(FakeAccess::with(&granted()).home("/home").answering("Library/Mail", Access::Granted));
            let (probe, _switch) = PretendNoAccess::over(Arc::<FakeAccess>::clone(&real));

            assert_eq!(probe.try_place(&all_files_place()), Access::Denied);
            assert_eq!(real.tried(), []);
        }

        #[test]
        fn the_pretence_never_widens_a_denied_answer() {
            let real = FakeAccess::with(&[(Capability::AllFiles, Access::Denied)]);
            let before = real.status();
            let (probe, switch) = PretendNoAccess::over(Arc::new(real));

            let pretended = probe.status();
            switch.lift();

            assert_eq!(pretended, before);
            assert_eq!(probe.status(), before);
        }

        #[test]
        fn other_commands_through_the_apps_handler_keep_the_pretence() {
            let (probe, switch) = PretendNoAccess::over(Arc::new(FakeAccess::with(&granted())));
            let shell = Shell::with_access(Arc::new(probe));
            shell.app.manage(switch);

            for command in ["get_access_status", "get_onboarding", "get_settings", "get_access_status"] {
                shell.invoke(command).unwrap();
            }
            shell.engine().refresh_access();

            assert_eq!(shell.engine().access_status().access(&Capability::AllFiles), Access::Denied);
        }

        #[test]
        fn only_check_again_lifts_the_pretence() {
            for command in ["get_access_status", "get_onboarding", "answer_onboarding", "start_scan", "subscribe"] {
                assert!(!is_check(command), "{command}");
            }
        }
    }

    mod positive {
        use std::sync::Arc;

        use fresher_core::{Access, AccessProbe, Capability};
        use fresher_testing::FakeAccess;
        use tauri::Manager;

        use super::{all_files_place, desktop_place, granted};
        use crate::pretend_access::{PretendNoAccess, is_check};
        use crate::testing::Shell;

        #[test]
        fn the_real_answer_is_used_once_the_switch_is_lifted() {
            let real = Arc::new(FakeAccess::with(&granted()).home("/home").answering("Library/Mail", Access::Granted));
            let (probe, switch) = PretendNoAccess::over(Arc::<FakeAccess>::clone(&real));

            switch.lift();

            assert_eq!(probe.status(), real.status());
            assert_eq!(probe.status().access(&Capability::AllFiles), Access::Granted);
            assert_eq!(probe.try_place(&all_files_place()), Access::Granted);
            assert_eq!(real.tried(), [all_files_place()]);
        }

        #[test]
        fn a_folder_place_and_the_guarded_places_are_the_real_probes() {
            let real = Arc::new(FakeAccess::with(&granted()).home("/home"));
            let (probe, _switch) = PretendNoAccess::over(Arc::<FakeAccess>::clone(&real));
            let roots = [std::path::PathBuf::from("~")];

            assert_eq!(probe.try_place(&desktop_place()), real.try_place(&desktop_place()));
            assert_eq!(probe.guarded_places(&roots), real.guarded_places(&roots));
        }

        /// The web view's Check again goes through the app's handler: the pretence ends before the command runs, so
        /// its answer, and every one after it, is the one of the same app without the pretence.
        #[test]
        fn check_again_through_the_apps_handler_answers_the_real_access() {
            for command in ["probe_system_access", "refresh_access"] {
                let real = Arc::new(FakeAccess::with(&granted()));
                let (probe, switch) = PretendNoAccess::over(Arc::<FakeAccess>::clone(&real));
                let shell = Shell::with_access(Arc::new(probe));
                shell.app.manage(switch);
                // The same app over the real probe alone answers what the real access is.
                let real_answer = Shell::with_access(real).invoke(command).unwrap();

                let pretended = shell.invoke("get_access_status").unwrap();
                let checked = shell.invoke(command).unwrap();
                shell.engine().refresh_access();
                let after = shell.invoke("get_access_status").unwrap();

                assert_ne!(pretended, real_answer, "{command}");
                assert_eq!(checked, real_answer, "{command}");
                assert_eq!(after, real_answer, "{command}");
                assert_eq!(shell.engine().access_status().access(&Capability::AllFiles), Access::Granted);
            }
        }

        #[test]
        fn both_check_again_commands_lift_the_pretence() {
            assert!(is_check("probe_system_access"));
            assert!(is_check("refresh_access"));
        }
    }
}
