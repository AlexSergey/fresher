use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use fresher_core::WorkingFolder;
use fresher_testing::FakeProcess;

/// The first process id given to a stated process that names none.
const FIRST_PID: u32 = 4000;

/// A process of a sandbox's Mac: its short name, its id (given by [`StatedProcess::join`] when it names none) and its
/// working folder below the sandbox, or that it is another user's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StatedProcess {
    pub name: String,
    pub pid: Option<u32>,
    pub folder: Option<PathBuf>,
    pub other_user: bool,
}

impl StatedProcess {
    /// The processes with every id given, in order: one that names none takes the next of 4000, 4001... that no process
    /// names. `Err` holds an id two processes name.
    pub(crate) fn join(processes: Vec<Self>) -> Result<Vec<Self>, u32> {
        let mut taken = BTreeSet::new();
        for pid in processes.iter().filter_map(|process| process.pid) {
            if !taken.insert(pid) {
                return Err(pid);
            }
        }
        let mut next = FIRST_PID;
        Ok(processes
            .into_iter()
            .map(|mut process| {
                if process.pid.is_none() {
                    while taken.contains(&next) {
                        next += 1;
                    }
                    process.pid = Some(next);
                    next += 1;
                }
                process
            })
            .collect())
    }

    /// The process as the port answers it: its folder made absolute below `sandbox`.
    pub(crate) fn fake(&self, sandbox: &Path) -> FakeProcess {
        let folder = match (&self.folder, self.other_user) {
            (_, true) => WorkingFolder::OtherUser,
            (Some(folder), false) => WorkingFolder::At(sandbox.join(folder)),
            (None, false) => WorkingFolder::Unknown,
        };
        FakeProcess { pid: self.pid.unwrap_or_default(), name: self.name.clone(), folder }
    }
}
