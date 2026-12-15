//! The History tab's timeline of the disk and its categories, and two scans compared: pure logic, no clock, no disk
//! and no registry. The caller says which categories may be shown. Two scans that cannot be compared are neither
//! joined nor compared.

mod compare;
#[cfg(test)]
mod test_scans;
mod timeline;
mod view;

use crate::{CategoryIcon, CategoryId, DangerLevel};

pub use compare::{comparison, resolve};
pub use timeline::timeline;
pub use view::{
    CategoryChange, CategorySeries, ComparisonNote, DiskChange, History, HistoryProblem, HistoryScan, Link,
    PlaceChange, ScanComparison, ScanPair, SeriesChange, SeriesValue,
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
}

impl HistoryRules {
    /// 14 days, 12 tiles, 8 lines.
    pub const DEFAULT: Self = Self { gap: 14 * 86_400, tiles: 12, listed: 8 };
}

/// What the caller knows of a category now: `None` from `shown` when it is not to be shown (unknown to the registry,
/// hidden by the ignore lists now, or `by_status`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShownCategory {
    pub id: CategoryId,
    pub icon: CategoryIcon,
    pub danger: DangerLevel,
}
