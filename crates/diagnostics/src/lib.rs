//! The session log of Fresher and its privacy rules: a `tracing` subscriber that keeps the session's lines in memory,
//! with the home written `~` and every value that holds another path left out whole.
//!
//! A library with no IO: the store writes the log file, the app writes the report.

#![forbid(unsafe_code)]

mod english;
mod line;
mod log;
mod previous;
mod redact;
mod report;
mod time;
mod visit;

#[cfg(test)]
mod tests;

pub use english::english;
pub use line::{LogField, LogLine};
pub use log::{LogSink, SESSION_LOG_CAPACITY, SessionLog, is_writing};
pub use redact::{LogValue, MAX_VALUE_CHARS, Redactor};
pub use report::{Report, ReportInput, file_name};
pub use time::utc_date;
