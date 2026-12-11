//! `session.json`: written `running` at start and `ended` on the way out, so the next start knows how the last ended.

use std::sync::{Mutex, PoisonError};

use fresher_core::{FormatVersion, StoreError, VersionPolicy};
use serde::{Deserialize, Serialize};

use crate::DataFolder;
use crate::atomic::{read_file, write_atomic};
use crate::versioned::{Versioned, read_versioned, write_versioned};

pub(crate) const FILE_NAME: &str = "session.json";
const FORMAT: &str = "session";
const VERSION: FormatVersion = FormatVersion::new(1);

/// How the session before this one ended, as the store knows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LastSession {
    /// There was no marker: the first start in this folder.
    First,
    /// The last session wrote `ended`. A marker that is broken or from a newer version counts as this too: a doubt
    /// never alarms.
    Ended,
    /// The last session never wrote `ended`. `recorded_log` says whether it was recording `session.log`.
    Running { recorded_log: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum State {
    Running,
    Ended,
}

#[derive(Serialize, Deserialize)]
struct Body {
    state: State,
    log: bool,
}

/// The marker of this session in the data folder.
#[derive(Debug)]
pub struct FileSessionMarker {
    folder: DataFolder,
    /// Whether this session records a log; guarded because the marker is shared between threads.
    log: Mutex<bool>,
}

impl FileSessionMarker {
    /// Reads how the last session ended, then marks this one `running`.
    ///
    /// A missing file is `First`; `ended` is `Ended`; `running` is `Running`; a file that is empty, broken or from a
    /// newer version is `Ended` and is written over. Only a failure to read or write the file is an error.
    pub fn begin(folder: &DataFolder) -> Result<(Self, LastSession), StoreError> {
        let last = read_last(folder)?;
        let marker = Self { folder: folder.clone(), log: Mutex::new(false) };
        marker.write(State::Running, false)?;
        Ok((marker, last))
    }

    /// Reads how the last session ended and writes nothing, as `begin` reads it.
    pub fn last(folder: &DataFolder) -> Result<LastSession, StoreError> {
        read_last(folder)
    }

    /// Records that this session writes `session.log` (or no longer does), so a crash can say so.
    pub fn set_log(&self, recording: bool) -> Result<(), StoreError> {
        let mut log = self.log.lock().unwrap_or_else(PoisonError::into_inner);
        *log = recording;
        self.write(State::Running, recording)
    }

    /// Marks this session as ended cleanly.
    pub fn end(&self) -> Result<(), StoreError> {
        let log = self.log.lock().unwrap_or_else(PoisonError::into_inner);
        self.write(State::Ended, *log)
    }

    fn write(&self, state: State, log: bool) -> Result<(), StoreError> {
        let bytes = write_versioned(FORMAT, VERSION, &Body { state, log })?;
        write_atomic(&self.folder, FILE_NAME, &bytes)
    }
}

fn read_last(folder: &DataFolder) -> Result<LastSession, StoreError> {
    let Some(bytes) = read_file(folder, FILE_NAME)? else {
        return Ok(LastSession::First);
    };
    let body = match read_versioned(&bytes, FORMAT, VERSION, VersionPolicy::Discard) {
        Ok(Versioned::Current(body)) => serde_json::from_value::<Body>(body).ok(),
        Ok(_) | Err(_) => None,
    };
    Ok(match body {
        Some(Body { state: State::Running, log }) => LastSession::Running { recorded_log: log },
        Some(Body { state: State::Ended, .. }) => LastSession::Ended,
        None => {
            tracing::warn!("the session marker is not readable; the last session counts as ended");
            LastSession::Ended
        }
    })
}
