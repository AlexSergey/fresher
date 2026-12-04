//! The points file on the disk: what its first line says it is, reading it line by line, and appending to its end.

use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::fs::FileExt;
use std::path::Path;

use fresher_core::PointsError;

use super::lines::{Found, StoredPoint, header_of};

/// The most of a file read to find its header: a first line longer than this is not a points header.
const HEADER_LIMIT: u64 = 4096;

/// Reads the first line of the file at `path`.
pub(super) fn inspect(path: &Path) -> Found {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Found::Missing,
        Err(_) => return Found::Unreadable,
    };
    let mut first = Vec::new();
    match BufReader::new(file).take(HEADER_LIMIT).read_until(b'\n', &mut first) {
        Ok(0) => Found::Missing,
        Ok(_) => header_of(&first),
        Err(_) => Found::Unreadable,
    }
}

/// One point read back, with its line as the file holds it.
#[derive(Debug)]
pub(super) struct Kept {
    /// The line with its newline.
    pub(super) line: Vec<u8>,
    pub(super) point: StoredPoint,
}

/// The points of a file, oldest first, and how many lines did not parse.
#[derive(Debug, Default)]
pub(super) struct Collected {
    pub(super) kept: Vec<Kept>,
    pub(super) skipped: u32,
}

/// Reads at most `limit` bytes of the points file at `path`, line by line. A missing file or one that is not a points
/// file has no points; a newer one is not read. A line that does not parse is skipped and counted.
pub(super) fn read_file(path: &Path, limit: u64) -> Result<Collected, PointsError> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Collected::default()),
        Err(_) => return Err(PointsError::Unreadable),
    };
    let mut reader = BufReader::new(file).take(limit);
    let mut line = Vec::new();
    (&mut reader).take(HEADER_LIMIT).read_until(b'\n', &mut line).map_err(|_| PointsError::Unreadable)?;
    match header_of(&line) {
        Found::Current => {}
        Found::Newer => return Err(PointsError::NewerVersion),
        Found::Missing | Found::Broken | Found::Unreadable => return Ok(Collected::default()),
    }
    let mut collected = Collected::default();
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line).map_err(|_| PointsError::Unreadable)? == 0 {
            return Ok(collected);
        }
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        match serde_json::from_slice::<StoredPoint>(&line) {
            Ok(point) => {
                if line.last() != Some(&b'\n') {
                    line.push(b'\n');
                }
                collected.kept.push(Kept { line: line.clone(), point });
            }
            Err(_) => collected.skipped = collected.skipped.saturating_add(1),
        }
    }
}

/// The points file open at its end, for a line that fits.
#[derive(Debug)]
pub(super) struct Appender {
    file: File,
    /// The bytes to write before the next line: a newline that closes a last line torn by a crash, or nothing.
    closing: &'static [u8],
    length: u64,
}

impl Appender {
    /// Opens the existing file at `path` for appending.
    pub(super) fn open(path: &Path) -> Result<Self, PointsError> {
        let file = OpenOptions::new()
            .read(true)
            .append(true)
            .open(path)
            .map_err(|error| points_error(&error, "open failed"))?;
        let length = file.metadata().map_err(|error| points_error(&error, "open failed"))?.len();
        let mut last = *b"\n";
        if length > 0 {
            file.read_exact_at(&mut last, length - 1).map_err(|error| points_error(&error, "open failed"))?;
        }
        let closing: &'static [u8] = if last == *b"\n" { b"" } else { b"\n" };
        Ok(Self { file, closing, length })
    }

    /// The length of the file once `line` is appended.
    pub(super) fn length_with(&self, line: &[u8]) -> u64 {
        self.length.saturating_add(self.closing.len() as u64).saturating_add(line.len() as u64)
    }

    /// Appends `line` (a whole line with its newline) and makes it durable.
    pub(super) fn append(mut self, line: &[u8]) -> Result<(), PointsError> {
        let bytes = [self.closing, line].concat();
        self.file.write_all(&bytes).map_err(|error| points_error(&error, "write failed"))?;
        self.file.sync_data().map_err(|error| points_error(&error, "sync failed"))
    }
}

/// The error of an I/O error: a full disk is told apart; the rest is `reason`, never the error's text, which can hold a
/// path.
pub(super) fn points_error(error: &io::Error, reason: &'static str) -> PointsError {
    error_of_kind(error.kind(), reason)
}

pub(super) fn error_of_kind(kind: io::ErrorKind, reason: &'static str) -> PointsError {
    match kind {
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => PointsError::NoSpace,
        _ => PointsError::Failed { reason },
    }
}

#[cfg(test)]
mod tests {
    mod negative {
        use std::io;

        use fresher_core::PointsError;

        use crate::points::file::points_error;

        #[test]
        fn a_full_disk_is_told_apart_and_no_error_holds_a_path() {
            let full = io::Error::new(io::ErrorKind::StorageFull, "/home/secret");
            let denied = io::Error::new(io::ErrorKind::PermissionDenied, "/home/secret");

            assert_eq!(points_error(&full, "write failed"), PointsError::NoSpace);
            assert_eq!(points_error(&denied, "write failed"), PointsError::Failed { reason: "write failed" });
        }
    }
}
