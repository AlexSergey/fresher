//! The two session files: `session.json`, the clean-exit marker, and `session.log`, the log of a session that
//! recorded one. Neither holds a path of the user's disk: the marker holds two values, the log what the app wrote.

mod log_file;
mod marker;

#[cfg(test)]
mod tests;

pub use log_file::{FileSessionLog, SESSION_LOG_CAP};
pub(crate) use marker::FILE_NAME as MARKER_FILE_NAME;
pub use marker::{FileSessionMarker, LastSession};
