//! `points.jsonl`: the core's `ScanPoints` on an appended file in the data folder.
//!
//! A header line, then one point per line, oldest first. A point is appended while the file stays within `LIMIT`;
//! past it the file is rewritten atomically without its oldest points. The file holds totals and plain names only,
//! never a path; it stays private to the user. A file of a newer version is never written, one that is not a points
//! file is renamed aside, never deleted.

mod file;
mod lines;
mod past;
mod trim;
mod view;

use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use fresher_core::{PastPoint, PointsError, ScanPoint, ScanPoints};

use self::file::{Appender, inspect, points_error, read_file};
use self::lines::{Found, header_line, to_line};
pub use self::lines::{StoredApp, StoredCategory, StoredEmpty, StoredFolder, StoredModule, StoredPoint};
use self::trim::{trim, write_whole};
use crate::DataFolder;

/// The points file.
pub(crate) const FILE_NAME: &str = "points.jsonl";
/// Where a file that is not a points file is kept, renamed, before the points are written again.
const BROKEN_FILE_NAME: &str = "points.broken.jsonl";
/// The most the file may take: 1 MiB.
const LIMIT: u64 = 1_048_576;
/// The most one point's line may take: 64 KiB.
const POINT_LIMIT: usize = 65_536;

/// The scan points in the data folder. Making it touches no file: the file is looked at only when a point is
/// appended or the points are read.
#[derive(Debug)]
pub struct FileScanPoints {
    folder: DataFolder,
    limit: u64,
    /// Held while the file is written or read, so no line is read half-written and two writes never interleave.
    writing: Mutex<()>,
}

/// The points a file holds, oldest first, and how many of its lines were skipped.
#[derive(Debug, Default)]
pub struct PointsRead {
    points: Vec<StoredPoint>,
    skipped: u32,
}

impl PointsRead {
    /// The points, oldest first.
    pub fn points(&self) -> &[StoredPoint] {
        &self.points
    }

    /// How many points the file holds.
    pub fn count(&self) -> usize {
        self.points.len()
    }

    /// How many lines did not parse: torn by a crash or not a point.
    pub const fn skipped(&self) -> u32 {
        self.skipped
    }
}

impl FileScanPoints {
    /// The points in `folder`.
    pub fn new(folder: &DataFolder) -> Self {
        Self::with_limit(folder, LIMIT)
    }

    fn with_limit(folder: &DataFolder, limit: u64) -> Self {
        Self { folder: folder.clone(), limit, writing: Mutex::new(()) }
    }

    /// Reads the points, oldest first. A missing file, or one that is not a points file, has none.
    pub fn read(&self) -> Result<PointsRead, PointsError> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let collected = read_file(&self.path(FILE_NAME)?, self.limit)?;
        let points = collected.kept.into_iter().map(|kept| kept.point).collect();
        Ok(PointsRead { points, skipped: collected.skipped })
    }

    fn path(&self, name: &str) -> Result<PathBuf, PointsError> {
        self.folder.file(name).map_err(|_| PointsError::Failed { reason: "no file name" })
    }

    /// Starts a new file: its header and `line`.
    fn start(&self, line: &[u8]) -> Result<(), PointsError> {
        write_whole(&self.folder, FILE_NAME, &[header_line()?, line.to_vec()].concat())
    }
}

impl ScanPoints for FileScanPoints {
    fn append(&self, point: &ScanPoint) -> Result<(), PointsError> {
        let line = to_line(&StoredPoint::new(point))?;
        if line.len() > POINT_LIMIT {
            return Err(PointsError::TooLarge);
        }
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let path = self.path(FILE_NAME)?;
        match inspect(&path) {
            Found::Unreadable => {
                tracing::warn!("the points file cannot be read; the point is not kept");
                Err(PointsError::Unreadable)
            }
            Found::Newer => {
                tracing::warn!("the points file is from a newer version; the point is not kept");
                Err(PointsError::NewerVersion)
            }
            Found::Broken => {
                fs::rename(&path, self.path(BROKEN_FILE_NAME)?)
                    .map_err(|error| points_error(&error, "rename failed"))?;
                tracing::warn!("the points file was not a points file; it was moved aside");
                self.start(&line)
            }
            Found::Missing => self.start(&line),
            Found::Current => {
                let appender = Appender::open(&path)?;
                if appender.length_with(&line) <= self.limit {
                    appender.append(&line)
                } else {
                    drop(appender);
                    trim(&self.folder, FILE_NAME, &line, self.limit)
                }
            }
        }
    }

    /// A line that does not parse is left out.
    fn past(&self) -> Result<Vec<PastPoint>, PointsError> {
        Ok(self.read()?.points.into_iter().map(PastPoint::from).collect())
    }
}

#[cfg(test)]
mod tests;
