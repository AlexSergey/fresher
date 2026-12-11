//! `session.log`: the lines of one session, kept private to the user and bounded by a cap.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use fresher_core::StoreError;

use crate::DataFolder;
use crate::atomic::{file_path, io_error};

const FILE_NAME: &str = "session.log";
const PREVIOUS_FILE_NAME: &str = "session.previous.log";
const PRIVATE_MODE: u32 = 0o600;
/// What the log's last line says, once the cap is reached.
const LIMIT_LINE: &str = "the log reached its limit";

/// The most bytes a session's log holds: 1 MiB.
pub const SESSION_LOG_CAP: u64 = 1024 * 1024;

/// The log of this session, open for appending. Shared between threads: every call takes `&self`.
#[derive(Debug)]
pub struct FileSessionLog {
    cap: u64,
    inner: Mutex<Inner>,
}

#[derive(Debug)]
struct Inner {
    file: File,
    written: u64,
    full: bool,
}

impl FileSessionLog {
    /// Starts the log of a new session: a `session.log` of the last one becomes `session.previous.log`, and a new
    /// `session.log` (mode 0600) is opened. A `session.log` that is a link is refused.
    pub fn start(folder: &DataFolder, cap: u64) -> Result<Self, StoreError> {
        let current = file_path(folder, FILE_NAME)?;
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.is_file() => {
                fs::rename(&current, file_path(folder, PREVIOUS_FILE_NAME)?).map_err(|error| io_error(&error))?;
            }
            Ok(_) => return Err(StoreError::Io { kind: io::ErrorKind::InvalidInput }),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(io_error(&error)),
        }
        // `create_new` never follows a link that appeared since the check.
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(PRIVATE_MODE)
            .open(&current)
            .map_err(|error| io_error(&error))?;
        Ok(Self { cap, inner: Mutex::new(Inner { file, written: 0, full: false }) })
    }

    /// Adds one line. Past the cap it writes one last line saying so and nothing more. A line that cannot be
    /// written is dropped: the log never fails the app.
    pub fn append(&self, line: &str) {
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if inner.full {
            return;
        }
        let text = one_line(line);
        let length = u64::try_from(text.len()).unwrap_or(u64::MAX);
        let (text, full) = if inner.written.saturating_add(length) > self.cap {
            (format!("{LIMIT_LINE}\n"), true)
        } else {
            (text, false)
        };
        if inner.file.write_all(text.as_bytes()).is_ok() {
            inner.written = inner.written.saturating_add(u64::try_from(text.len()).unwrap_or(u64::MAX));
            inner.full = full;
        }
    }

    /// At most the last `lines` lines of `session.log`, oldest first; nothing when there is no file. Reads no more
    /// than the cap. A `session.log` that is a link is refused.
    pub fn read_last(folder: &DataFolder, lines: usize) -> Result<Vec<String>, StoreError> {
        let path = file_path(folder, FILE_NAME)?;
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_file() => {}
            Ok(_) => return Err(StoreError::Io { kind: io::ErrorKind::InvalidInput }),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(io_error(&error)),
        }
        let bytes = read_tail(&path)?;
        let text = String::from_utf8_lossy(&bytes);
        let all: Vec<&str> = text.lines().collect();
        let skip = all.len().saturating_sub(lines);
        Ok(all[skip..].iter().map(|line| (*line).to_owned()).collect())
    }
}

/// `line` ended by one newline, with none inside it.
fn one_line(line: &str) -> String {
    let mut text = line.replace(['\n', '\r'], " ");
    text.push('\n');
    text
}

/// The last `SESSION_LOG_CAP` bytes of the file, from the start of a whole line.
fn read_tail(path: &Path) -> Result<Vec<u8>, StoreError> {
    let mut file = File::open(path).map_err(|error| io_error(&error))?;
    let length = file.metadata().map_err(|error| io_error(&error))?.len();
    let start = length.saturating_sub(SESSION_LOG_CAP);
    file.seek(SeekFrom::Start(start)).map_err(|error| io_error(&error))?;
    let mut bytes = Vec::new();
    file.take(SESSION_LOG_CAP).read_to_end(&mut bytes).map_err(|error| io_error(&error))?;
    if start > 0 {
        let first_line = bytes.iter().position(|byte| *byte == b'\n').map_or(bytes.len(), |end| end + 1);
        bytes.drain(..first_line);
    }
    Ok(bytes)
}
