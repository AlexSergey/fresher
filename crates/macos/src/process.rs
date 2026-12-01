//! Facts about the running process, and the other processes of the system.

use std::io;
use std::path::PathBuf;

use fresher_core::ByteSize;
use libc::pid_t;

use crate::ffi::{libproc, rusage};

/// A process of the system, as the process table names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Process {
    pub pid: i32,
    /// Its short name, if the system gives one.
    pub name: Option<String>,
    /// Its executable's path, if the system gives one (it may not for another user's process).
    pub executable: Option<PathBuf>,
}

/// Every process of the system but this one, with what the process table tells of it: only reads. A process that
/// ended meanwhile is left out; only a failure to list the processes at all is an error.
pub fn running_processes() -> io::Result<Vec<Process>> {
    let this = pid_t::try_from(std::process::id()).unwrap_or(0);
    let processes: Vec<Process> = libproc::all_pids()?
        .into_iter()
        .filter(|&pid| pid > 0 && pid != this)
        .map(process)
        .filter(|process| process.name.is_some() || process.executable.is_some())
        .collect();
    tracing::debug!(processes = processes.len(), "running processes");
    Ok(processes)
}

/// Every process of the system but this one, with what the process table tells of it: unlike
/// [`running_processes`], a process whose name and executable cannot be read is listed too. Only a failure to list
/// the processes at all is an error.
pub fn all_processes() -> io::Result<Vec<Process>> {
    let this = pid_t::try_from(std::process::id()).unwrap_or(0);
    let processes: Vec<Process> =
        libproc::all_pids()?.into_iter().filter(|&pid| pid > 0 && pid != this).map(process).collect();
    tracing::debug!(processes = processes.len(), "all processes");
    Ok(processes)
}

/// Process `pid` with its short name and its executable's path, each when the system gives it.
pub fn process(pid: i32) -> Process {
    Process { pid, name: libproc::short_name(pid), executable: libproc::executable(pid) }
}

/// The working folder of process `pid`: `Ok(Some(path))`, `Ok(None)` when the system names none, an error when the
/// process is another user's (`EPERM`), ended (`ESRCH`) or could not be asked.
pub fn working_folder(pid: i32) -> io::Result<Option<PathBuf>> {
    libproc::working_folder(pid)
}

/// The owner of process `pid`: an error when the process is another user's (`EPERM`), ended (`ESRCH`) or could not
/// be asked.
pub fn process_owner(pid: i32) -> io::Result<u32> {
    libproc::owner(pid)
}

/// The user this process runs as (`getuid`): the owner the cleaner compares an item's with.
pub fn current_user() -> u32 {
    libproc::user_id()
}

/// The largest resident memory the process has used so far; zero if the system does not tell.
pub fn peak_memory() -> ByteSize {
    match rusage::peak_resident_bytes() {
        Ok(bytes) => ByteSize::new(u64::try_from(bytes).unwrap_or(0)),
        Err(error) => {
            tracing::warn!(%error, "the peak memory is unknown");
            ByteSize::ZERO
        }
    }
}

#[cfg(test)]
mod tests {
    mod negative {
        use std::process::Command;

        use crate::working_folder;

        #[test]
        fn a_process_that_ended_has_no_working_folder() {
            let mut child = Command::new("/bin/sleep").arg("0").spawn().unwrap();
            let pid = i32::try_from(child.id()).unwrap();
            child.wait().unwrap();

            assert!(working_folder(pid).is_err());
        }
    }

    mod positive {
        use std::hint::black_box;
        use std::os::unix::fs::MetadataExt as _;
        use std::process::Command;

        use crate::{all_processes, current_user, peak_memory, process_owner, running_processes, working_folder};

        #[test]
        fn the_working_folder_of_a_child_is_read() {
            let folder = tempfile::tempdir().unwrap();
            let canonical = folder.path().canonicalize().unwrap();
            let mut child = Command::new("/bin/sleep").arg("5").current_dir(&canonical).spawn().unwrap();
            let pid = i32::try_from(child.id()).unwrap();

            let read = working_folder(pid);
            let owner = process_owner(pid);

            child.kill().unwrap();
            child.wait().unwrap();
            assert_eq!(read.unwrap(), Some(canonical));
            assert_eq!(owner.unwrap(), current_user());
        }

        #[test]
        fn the_running_processes_hold_a_child_and_not_this_process() {
            let mut child = Command::new("/bin/sleep").arg("5").spawn().unwrap();
            let pid = i32::try_from(child.id()).unwrap();

            let processes = running_processes();

            child.kill().unwrap();
            child.wait().unwrap();
            let processes = processes.unwrap();
            let sleeping = processes.iter().find(|process| process.pid == pid).unwrap();
            assert_eq!(sleeping.executable.as_deref(), Some(std::path::Path::new("/bin/sleep")));
            assert_eq!(sleeping.name.as_deref(), Some("sleep"));
            let this = i32::try_from(std::process::id()).unwrap();
            assert!(processes.iter().all(|process| process.pid != this));
        }

        #[test]
        fn all_processes_hold_a_child_by_its_name_and_not_this_process() {
            let mut child = Command::new("/bin/sleep").arg("5").spawn().unwrap();
            let pid = i32::try_from(child.id()).unwrap();

            let processes = all_processes();

            child.kill().unwrap();
            child.wait().unwrap();
            let processes = processes.unwrap();
            let sleeping = processes.iter().find(|process| process.pid == pid).unwrap();
            assert_eq!(sleeping.name.as_deref(), Some("sleep"));
            assert_eq!(sleeping.executable.as_deref(), Some(std::path::Path::new("/bin/sleep")));
            let this = i32::try_from(std::process::id()).unwrap();
            assert!(processes.iter().all(|process| process.pid != this && process.pid > 0));
        }

        #[test]
        fn the_current_user_owns_a_new_temporary_file() {
            let file = tempfile::NamedTempFile::new().unwrap();

            assert_eq!(file.as_file().metadata().unwrap().uid(), current_user());
        }

        #[test]
        fn peak_memory_grows_after_a_large_allocation() {
            const SIZE: usize = 256 * 1024 * 1024;
            let before = peak_memory();

            let touched = black_box(vec![1_u8; SIZE]);
            let after = peak_memory();
            drop(touched);

            assert!(before.bytes() > 0);
            assert!(after.bytes() >= before.bytes() + (SIZE as u64) / 2, "{before} -> {after}");
        }
    }
}
