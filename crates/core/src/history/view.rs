//! What the History tab gets: the timeline of the disk and its categories, and two scans compared.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::growth::{Direction, GrownKind, Moved};
use crate::{ByteSize, CategoryIcon, CategoryId, DangerLevel, Timestamp};

/// The answer of `get_history`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct History {
    pub problem: Option<HistoryProblem>,
    /// Every scan kept, oldest first.
    pub scans: Vec<HistoryScan>,
    /// The used space of the disk at each scan, in the order of `scans`.
    pub used: Vec<SeriesValue>,
    /// The capacity of the newest scan with a volume.
    pub capacity: Option<ByteSize>,
    /// At most `tiles`, the largest at its newest value first, then by id.
    pub categories: Vec<CategorySeries>,
    /// The pair the comparison starts with; `None` with fewer than two scans.
    pub pair: Option<ScanPair>,
}

impl History {
    /// A history that could not be read: the problem, nothing else.
    pub fn failed(problem: HistoryProblem) -> Self {
        Self {
            problem: Some(problem),
            scans: Vec::new(),
            used: Vec::new(),
            capacity: None,
            categories: Vec::new(),
            pair: None,
        }
    }
}

/// Why the history could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum HistoryProblem {
    /// A newer version of Fresher wrote it.
    Newer,
    Unreadable,
}

/// One scan kept.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HistoryScan {
    pub at: Timestamp,
    pub partial: bool,
    /// macOS's version, `27.2`, when it differs from that of the last earlier scan whose version is known.
    pub macos: Option<String>,
}

/// A value of a series at one scan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SeriesValue {
    /// `None`: not known at that scan.
    pub bytes: Option<ByteSize>,
    /// A lower bound; never linked.
    pub partial: bool,
    /// The line to the value of the scan just before.
    pub link: Link,
}

/// How a value is joined to the value of the scan just before.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Link {
    /// The two may not be compared: no line.
    None,
    /// A solid line.
    Joined,
    /// A dashed line: the two may be compared, but a long time lies between them.
    Gap,
}

/// A category over time, a tile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CategorySeries {
    pub category: CategoryId,
    pub icon: CategoryIcon,
    pub danger: DangerLevel,
    /// One per scan, in the order of the scans.
    pub values: Vec<SeriesValue>,
    /// The newest known value.
    pub latest: ByteSize,
    /// How the newest unbroken run moved.
    pub change: Option<SeriesChange>,
}

/// How a series moved over its newest unbroken run, and since when.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SeriesChange {
    pub direction: Direction,
    pub by: ByteSize,
    pub since: Timestamp,
}

/// Two scans by their times; also the input of `compare_scans`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScanPair {
    pub from: Timestamp,
    pub to: Timestamp,
}

/// The answer of `compare_scans`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ScanComparison {
    pub from: Timestamp,
    pub to: Timestamp,
    /// `None` when the two scans may not be compared by their disk.
    pub disk: Option<DiskChange>,
    /// Apps and folders, the largest move first, then by name.
    pub places: Vec<PlaceChange>,
    pub more_places: u32,
    /// The largest move first, then by id.
    pub categories: Vec<CategoryChange>,
    pub more_categories: u32,
    /// What the user cleaned with Fresher between the two scans.
    pub cleaned: ByteSize,
    /// The smallest move told: "Nothing … changed by {min} or more".
    pub min: ByteSize,
    /// The version of `to` when `from` ran another one, both known.
    pub macos: Option<String>,
    pub notes: Vec<ComparisonNote>,
}

/// The used space of the disk at both scans.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiskChange {
    pub from: ByteSize,
    pub to: ByteSize,
    /// `None`: about the same.
    pub moved: Option<Moved>,
}

/// An app whose data moved, or a top-level folder of the home that moved.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PlaceChange {
    pub kind: GrownKind,
    pub name: String,
    pub moved: Moved,
}

/// A category whose space moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CategoryChange {
    pub category: CategoryId,
    pub icon: CategoryIcon,
    pub moved: Moved,
}

/// Why a comparison says less than it might.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum ComparisonNote {
    /// Either scan is of the older form: only folders and the disk can speak.
    OlderScan,
    /// Either scan's outcome is partial.
    PartialScan,
    /// Either scan has no volume, or their capacities differ.
    OtherDisk,
}
