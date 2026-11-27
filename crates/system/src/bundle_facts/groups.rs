//! The groups the user is in, as `id -G` lists them: what a folder's group write bit is read against.

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use fresher_core::{CancelToken, CommandRunError, CommandRunner, UserGroups};

/// The command that lists the ids of the groups the user that runs it is in, run by its full path, without a shell.
const ID: &str = "/usr/bin/id";

/// The user's groups read through `id -G` at their first use (never at the app's start), shared by the bundle reader
/// and the cleaner. Kept once read; a failed read is kept until the next run ([`UserGroups::start_run`]); a cancelled
/// read is not kept. Until they are read no group counts (fail closed).
pub struct IdGroups {
    runner: Option<Arc<dyn CommandRunner>>,
    state: Mutex<Read>,
}

/// What has been learnt of the groups so far.
#[derive(Debug, Default)]
struct Read {
    groups: Option<Vec<u32>>,
    /// The read failed in this run: no group counts until the next run.
    failed: bool,
}

impl fmt::Debug for IdGroups {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("IdGroups").field("runs", &self.runner.is_some()).finish_non_exhaustive()
    }
}

impl IdGroups {
    /// The Mac's groups, read through `runner`.
    pub fn mac(runner: Arc<dyn CommandRunner>) -> Self {
        Self { runner: Some(runner), state: Mutex::new(Read::default()) }
    }

    /// No groups and no command run: only the owner's and the others' write bits count. A sandbox's and a test's.
    pub fn none() -> Self {
        Self { runner: None, state: Mutex::new(Read::default()) }
    }

    fn lock(&self) -> MutexGuard<'_, Read> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl UserGroups for IdGroups {
    fn groups(&self, cancel: &CancelToken) -> Vec<u32> {
        let Some(runner) = self.runner.as_deref() else { return Vec::new() };
        let mut read = self.lock();
        if let Some(groups) = &read.groups {
            return groups.clone();
        }
        if read.failed {
            return Vec::new();
        }
        match user_groups(runner, cancel) {
            Ok(groups) => read.groups.insert(groups).clone(),
            Err(GroupsUnread::Failed) => {
                read.failed = true;
                Vec::new()
            }
            Err(GroupsUnread::Cancelled) => Vec::new(),
        }
    }

    fn start_run(&self) {
        self.lock().failed = false;
    }
}

/// Why the user's groups are not known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GroupsUnread {
    /// The run was cancelled: nothing was learnt.
    Cancelled,
    /// The command failed, ended with a status other than 0, or answered anything but a list of group ids.
    Failed,
}

/// The user's group ids. Until they are known, no folder is writable through its group (fail closed).
fn user_groups(runner: &dyn CommandRunner, cancel: &CancelToken) -> Result<Vec<u32>, GroupsUnread> {
    let output = match runner.run(ID, &["-G"], cancel) {
        Ok(output) => output,
        Err(CommandRunError::Cancelled { .. }) => return Err(GroupsUnread::Cancelled),
        Err(error) => {
            tracing::warn!(%error, "the user's groups cannot be read");
            return Err(GroupsUnread::Failed);
        }
    };
    if output.status != 0 {
        tracing::warn!(status = output.status, "the user's groups cannot be read");
        return Err(GroupsUnread::Failed);
    }
    let groups: Option<Vec<u32>> = output.stdout.split_whitespace().map(|id| id.parse().ok()).collect();
    match groups {
        Some(groups) if !groups.is_empty() => Ok(groups),
        _ => {
            tracing::warn!("the user's groups are not a list of ids");
            Err(GroupsUnread::Failed)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use fresher_core::CommandRunner;
    use fresher_testing::FakeCommandRunner;

    use super::IdGroups;

    /// The groups read through `runner`, and the runner to count its calls.
    fn over(runner: FakeCommandRunner) -> (IdGroups, Arc<FakeCommandRunner>) {
        let runner = Arc::new(runner);
        (IdGroups::mac(Arc::clone(&runner) as Arc<dyn CommandRunner>), runner)
    }

    mod negative {
        use fresher_core::{CancelToken, CommandRunError, UserGroups as _};
        use fresher_testing::FakeCommandRunner;

        use super::over;
        use crate::bundle_facts::groups::{GroupsUnread, user_groups};

        #[test]
        fn anything_but_a_list_of_ids_is_unread() {
            let failed = CommandRunError::Failed { program: "/usr/bin/id".into(), reason: "stopped".into() };
            for runner in [
                FakeCommandRunner::default().answering("/usr/bin/id -G", "20 admin 80"),
                FakeCommandRunner::default().answering("/usr/bin/id -G", "20 -1"),
                FakeCommandRunner::default().answering("/usr/bin/id -G", ""),
                FakeCommandRunner::default().answering("id -G", "20 80"),
                FakeCommandRunner::default().exiting("/usr/bin/id -G", 1),
                FakeCommandRunner::default().failing("/usr/bin/id -G", failed),
                FakeCommandRunner::default(),
            ] {
                assert_eq!(user_groups(&runner, &CancelToken::new()), Err(GroupsUnread::Failed));
            }
        }

        #[test]
        fn a_cancelled_run_is_cancelled() {
            let cancel = CancelToken::new();
            cancel.cancel();
            let runner = FakeCommandRunner::default().answering("/usr/bin/id -G", "20 80");

            assert_eq!(user_groups(&runner, &cancel), Err(GroupsUnread::Cancelled));
        }

        #[test]
        fn a_failure_is_kept_until_the_next_run() {
            let (groups, runner) = over(FakeCommandRunner::default().exiting("/usr/bin/id -G", 1));

            assert_eq!(groups.groups(&CancelToken::new()), Vec::<u32>::new());
            assert_eq!(groups.groups(&CancelToken::new()), Vec::<u32>::new());

            assert_eq!(runner.calls(), ["/usr/bin/id -G"]);
        }

        #[test]
        fn a_cancelled_read_is_not_kept() {
            let (groups, runner) = over(FakeCommandRunner::default().answering("/usr/bin/id -G", "20 80"));
            let cancelled = CancelToken::new();
            cancelled.cancel();

            assert_eq!(groups.groups(&cancelled), Vec::<u32>::new());

            assert_eq!(groups.groups(&CancelToken::new()), vec![20, 80]);
            assert_eq!(runner.calls().len(), 2);
        }
    }

    mod positive {
        use fresher_core::{CancelToken, UserGroups as _};
        use fresher_testing::FakeCommandRunner;

        use super::over;
        use crate::bundle_facts::groups::{IdGroups, user_groups};

        #[test]
        fn the_ids_are_read_in_order() {
            let runner = FakeCommandRunner::default().answering("/usr/bin/id -G", "20 12 61 79 80 701\n");

            assert_eq!(user_groups(&runner, &CancelToken::new()), Ok(vec![20, 12, 61, 79, 80, 701]));
            assert_eq!(runner.calls(), ["/usr/bin/id -G"]);
        }

        #[test]
        fn the_groups_are_read_once() {
            let (groups, runner) = over(FakeCommandRunner::default().answering("/usr/bin/id -G", "20 80"));

            for _ in 0..2 {
                assert_eq!(groups.groups(&CancelToken::new()), vec![20, 80]);
                groups.start_run();
            }

            assert_eq!(runner.calls(), ["/usr/bin/id -G"]);
        }

        #[test]
        fn a_new_run_reads_them_again_after_a_failure() {
            let (groups, runner) = over(FakeCommandRunner::default().exiting("/usr/bin/id -G", 1));
            groups.groups(&CancelToken::new());

            groups.start_run();
            groups.groups(&CancelToken::new());

            assert_eq!(runner.calls().len(), 2);
        }

        #[test]
        fn none_answers_nothing() {
            assert_eq!(IdGroups::none().groups(&CancelToken::new()), Vec::<u32>::new());
        }
    }
}
