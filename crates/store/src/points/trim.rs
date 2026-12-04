//! The rewrite at the limit: the oldest points dropped, only as many as the new one needs room for, and the whole file
//! written atomically.

use fresher_core::{PointsError, StoreError};

use super::file::{error_of_kind, read_file};
use super::lines::header_line;
use crate::DataFolder;
use crate::atomic::write_atomic;

/// Rewrites the file `name` as its header, the newest points that fit beside `line` within `limit`, then `line`. A
/// line that does not parse is left out. "Oldest" is the order in the file, never a point's time: a clock can jump.
pub(super) fn trim(folder: &DataFolder, name: &str, line: &[u8], limit: u64) -> Result<(), PointsError> {
    let path = folder.file(name).map_err(|_| PointsError::Failed { reason: "no file name" })?;
    let collected = read_file(&path, limit)?;
    let mut bytes = header_line()?;
    let room = usize::try_from(limit).unwrap_or(usize::MAX).saturating_sub(bytes.len()).saturating_sub(line.len());
    let mut taken = 0_usize;
    let first = collected
        .kept
        .iter()
        .rposition(|kept| {
            taken = taken.saturating_add(kept.line.len());
            taken > room
        })
        .map_or(0, |last_dropped| last_dropped + 1);
    for kept in collected.kept.get(first..).unwrap_or_default() {
        bytes.extend_from_slice(&kept.line);
    }
    bytes.extend_from_slice(line);
    write_whole(folder, name, &bytes)
}

/// Writes `bytes` as the file `name` through a private temporary file and a rename: a crash leaves the old file or
/// the new one.
pub(super) fn write_whole(folder: &DataFolder, name: &str, bytes: &[u8]) -> Result<(), PointsError> {
    write_atomic(folder, name, bytes).map_err(|error| match error {
        StoreError::Io { kind } => error_of_kind(kind, "rewrite failed"),
        StoreError::NewerVersion { .. } | StoreError::Broken | StoreError::TooLarge { .. } => {
            PointsError::Failed { reason: "rewrite failed" }
        }
    })
}
