//! Tests of the session log and its privacy rules. Every test drives the log through
//! `tracing::subscriber::with_default`: no global state.

mod log;
mod property;
mod redact;
mod report;
mod time;

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use fresher_core::{Clock, ReportPaths};
use fresher_testing::FakeClock;

use crate::{LogSink, SESSION_LOG_CAPACITY, SessionLog};

/// 2026-12-11T14:03:05Z.
pub(super) const NOW: u64 = 1_796_997_785;
pub(super) const HOME: &str = "/Users/ann";

/// A log at `NOW`, its home set to `HOME`.
pub(super) fn log_with_home() -> Arc<SessionLog> {
    let log = log_without_home();
    log.set_home(Path::new(HOME));
    log
}

/// A log at `NOW` that does not know the home yet.
pub(super) fn log_without_home() -> Arc<SessionLog> {
    Arc::new(SessionLog::new(None, Arc::new(FakeClock::at(NOW)) as Arc<dyn Clock>, SESSION_LOG_CAPACITY))
}

/// Runs `events` with `log` as the default subscriber of this thread.
pub(super) fn with_log(log: &Arc<SessionLog>, events: impl FnOnce()) {
    tracing::subscriber::with_default(Arc::clone(log), events);
}

/// Every line of the ring, written both ways.
pub(super) fn written(log: &SessionLog) -> Vec<String> {
    log.lines().iter().flat_map(|line| [line.write(ReportPaths::InHome), line.write(ReportPaths::LeftOut)]).collect()
}

/// A sink that keeps what it is given.
#[derive(Clone, Debug, Default)]
pub(super) struct RecordingSink {
    lines: Arc<Mutex<Vec<String>>>,
}

impl RecordingSink {
    pub(super) fn lines(&self) -> Vec<String> {
        self.lines.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

impl LogSink for RecordingSink {
    fn write(&self, line: &str) {
        self.lines.lock().unwrap_or_else(PoisonError::into_inner).push(line.to_owned());
    }
}
