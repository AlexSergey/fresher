//! The problems of this session, kept for the Advanced page and the report: at most 50, the oldest dropped and
//! counted. They are read off the bus's events, and their texts keep no path.

use std::sync::{Arc, Mutex, PoisonError};

use fresher_core::{
    Clock, DETAIL_ARG, Event, FailureKind, ItemOutcome, ModuleOutcome, ProblemKind, RecentProblem, RecentProblems,
    ScanOutcome, Text, TextArg, Timestamp, scan_stopped_text,
};

/// How many problems are kept.
const CAPACITY: usize = 50;

/// What `Problems` holds: the list, and the failed items of the cleanup that runs, per kind in the order seen.
#[derive(Debug, Default)]
struct Kept {
    list: RecentProblems,
    failed: Vec<(FailureKind, Text, u64)>,
    /// A module failed in the scan that runs: that is the scan's problem, not a second one.
    module_failed: bool,
    /// The user cancelled the scan that runs; cleared when it finishes.
    cancelled: bool,
}

/// The keeper of the recent problems; it reads the time from the engine's clock.
pub(crate) struct Problems {
    clock: Arc<dyn Clock>,
    kept: Mutex<Kept>,
}

impl std::fmt::Debug for Problems {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Problems").field("kept", &self.kept).finish_non_exhaustive()
    }
}

impl Problems {
    pub(crate) fn new(clock: Arc<dyn Clock>) -> Self {
        Self { clock, kept: Mutex::new(Kept::default()) }
    }

    /// Keeps what `event` tells of a problem; every other event changes nothing. A stopped scan is a problem only
    /// when no failed module explains it and the user did not cancel it.
    pub(crate) fn observe(&self, event: &Event) {
        match event {
            Event::ScanStarted { .. } => self.lock().module_failed = false,
            Event::ModuleFinished { module, outcome: ModuleOutcome::Failed { reason }, .. } => {
                let mut kept = self.lock();
                kept.module_failed = true;
                kept.push(self.now(), ProblemKind::ModuleFailed { module: *module }, without_paths(reason));
            }
            Event::ScanFinished { outcome, .. } => {
                let mut kept = self.lock();
                if *outcome == ScanOutcome::Stopped && !kept.module_failed && !kept.cancelled {
                    kept.push(self.now(), ProblemKind::ScanStopped, scan_stopped_text());
                }
                // A cancel is asked only of a running scan, and that scan always ends here; it may come before
                // the scan's own `ScanStarted` is published, so the mark is not cleared there.
                kept.module_failed = false;
                kept.cancelled = false;
            }
            Event::CleanupStarted { .. } => self.lock().failed.clear(),
            Event::CleanupItems { items, .. } => {
                let mut kept = self.lock();
                for item in items {
                    if let ItemOutcome::Failed { reason } = &item.outcome {
                        kept.count_failure(reason);
                    }
                }
            }
            Event::CleanupFinished { .. } => {
                let mut kept = self.lock();
                let at = self.now();
                for (failure, text, count) in std::mem::take(&mut kept.failed) {
                    kept.push(at, ProblemKind::CleanupFailed { failure, count }, text);
                }
            }
            _ => {}
        }
    }

    /// The user asked the running scan to stop: its `Stopped` is not a problem.
    pub(crate) fn scan_cancelled(&self) {
        self.lock().cancelled = true;
    }

    fn now(&self) -> Timestamp {
        Timestamp::from_system_time(self.clock.now())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn snapshot(&self) -> RecentProblems {
        self.lock().list.clone()
    }
}

impl Kept {
    fn push(&mut self, at: Timestamp, kind: ProblemKind, text: Text) {
        if self.list.problems.len() == CAPACITY {
            self.list.problems.remove(0);
            self.list.dropped += 1;
        }
        self.list.problems.push(RecentProblem { at, kind, text });
    }

    /// Counts one failed item under its kind; a reason that is not a failure's text is not a problem of ours.
    fn count_failure(&mut self, reason: &Text) {
        // A failed item whose text is not a `core.cleanup.failed.*` one is not a failure of ours to report.
        let Some(kind) = FailureKind::of_text(reason) else { return };
        match self.failed.iter_mut().find(|(seen, ..)| *seen == kind) {
            Some((.., count)) => *count += 1,
            None => self.failed.push((kind, without_paths(reason), 1)),
        }
    }
}

/// `text` without the tool's detail line and without any argument that is a path or holds a `/`.
fn without_paths(text: &Text) -> Text {
    text.args()
        .iter()
        .filter(|(name, arg)| {
            name.as_str() != DETAIL_ARG
                && match arg {
                    TextArg::Path(_) => false,
                    TextArg::Text(value) => !value.contains('/'),
                    TextArg::Count(_) | TextArg::Size(_) | TextArg::Date(_) | TextArg::Moment(_) => true,
                }
        })
        .fold(Text::new(text.key().clone()), |kept, (name, arg)| kept.with(name.clone(), arg.clone()))
}
