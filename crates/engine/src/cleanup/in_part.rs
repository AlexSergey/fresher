//! The paths of the items the cleanups removed in part: what is at or below one is smaller than its known size says,
//! so while that size is the one in use no plan takes it, but for an uninstall, which counts it as of a size not known.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use fresher_core::{Finding, own_file};

use crate::cleanup::plan::removal_parts;

/// The paths removed in part, kept apart by where a size comes from: a finding's from the scan that found it, a pick's
/// and an app's part's from the disk state, which outlives a scan that commits none.
#[derive(Clone, Debug, Default)]
pub(crate) struct InPart {
    findings: HashSet<PathBuf>,
    state: HashSet<PathBuf>,
}

impl InPart {
    /// A cleanup removed in part what was at `paths`, whatever it was: both sizes of them are too large now.
    pub(crate) fn keep(&mut self, paths: Vec<PathBuf>) {
        self.findings.extend(paths.iter().cloned());
        self.state.extend(paths);
    }

    /// The findings are those of a new scan from now on.
    pub(crate) fn forget_for_findings(&mut self) {
        self.findings.clear();
    }

    /// The disk state is a new one from now on.
    pub(crate) fn forget_for_state(&mut self) {
        self.state.clear();
    }

    /// Whether a part of `finding`, a scan's or a pick, is at or below a path removed in part since its size was read.
    pub(crate) fn holds(&self, finding: &Finding) -> bool {
        let new = finding.finding();
        let paths = if new.category() == own_file().id() { &self.state } else { &self.findings };
        removal_parts(new.removal()).iter().any(|part| is_within(part, paths))
    }

    /// Whether `path` is at or below a path removed in part since the disk state was kept.
    pub(crate) fn holds_in_state(&self, path: &Path) -> bool {
        is_within(path, &self.state)
    }
}

fn is_within(path: &Path, paths: &HashSet<PathBuf>) -> bool {
    path.ancestors().any(|at| paths.contains(at))
}
