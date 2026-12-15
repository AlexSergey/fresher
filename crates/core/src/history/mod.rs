//! The History tab's timeline of the disk and its categories, two scans compared, and what keeps growing or came back
//! after a cleanup: pure logic, no clock, no disk and no registry. The caller says which categories may be shown. Two
//! scans that cannot be compared are neither joined nor compared, nor found.

mod compare;
mod findings;
#[cfg(test)]
mod test_scans;
mod timeline;
mod view;

use crate::{ByteSize, CategoryIcon, CategoryId, DangerLevel};

pub use compare::{comparison, resolve};
pub use findings::{PastCleanup, findings};
pub use timeline::timeline;
pub use view::{
    CategoryChange, CategorySeries, ComparisonNote, DiskChange, Finding, FindingSubject, History, HistoryProblem,
    HistoryScan, Link, Pattern, PlaceChange, ScanComparison, ScanPair, SeriesChange, SeriesValue,
};

/// When the timeline joins two scans, and how much it lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HistoryRules {
    /// Two comparable scans further apart than this, in seconds, are joined by a dashed line.
    pub gap: u64,
    /// How many categories get a tile.
    pub tiles: usize,
    /// How many lines each list of a comparison holds.
    pub listed: usize,
    /// The fewest scans in a run that keeps growing.
    pub run: usize,
    /// The least time, in seconds, from the first scan a finding measures from to the newest: a rate needs time.
    pub span: u64,
    /// The least growth a finding tells, and the least cleanup that can come back.
    pub least: ByteSize,
    /// How many findings are told.
    pub findings: usize,
}

impl HistoryRules {
    /// 14 days, 12 tiles, 8 lines; a finding over 3 scans and 3 days, from 100 MB, at most 6.
    pub const DEFAULT: Self = Self {
        gap: 14 * 86_400,
        tiles: 12,
        listed: 8,
        run: 3,
        span: 3 * 86_400,
        least: ByteSize::new(100_000_000),
        findings: 6,
    };
}

/// What the caller knows of a category now: `None` from `shown` when it is not to be shown (unknown to the registry,
/// hidden by the ignore lists now, or `by_status`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShownCategory {
    pub id: CategoryId,
    pub icon: CategoryIcon,
    pub danger: DangerLevel,
}
