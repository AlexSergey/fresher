//! What grew between two scan points, and what moved either way between any two: pure logic, no clock and no disk.
//! Whatever cannot be compared is left out without a word: a growth missed once is far better than a wrong one. Then
//! the form the interface gets it in.

mod change;
mod compare;
pub(crate) mod rules;
#[cfg(test)]
pub(crate) mod test_points;

use serde::Serialize;
use ts_rs::TS;

use crate::past::PastPoint;
use crate::{BundleId, ByteSize, CategoryId, SystemVersion, Timestamp};

pub use change::{Changed, ChangedApp, ChangedCategory, ChangedFolder, Direction, Moved, change};
pub use compare::compare;

/// When a growth is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GrowthRules {
    /// The smallest growth told.
    pub min: ByteSize,
    /// The youngest a reference may be, in seconds before the scan.
    pub youngest: u64,
    /// The oldest a reference may be, in seconds before the scan.
    pub oldest: u64,
    /// How many lines the card lists.
    pub listed: usize,
}

impl GrowthRules {
    /// 100 MB, between 20 hours and 730 days, five lines.
    pub const DEFAULT: Self =
        Self { min: ByteSize::new(100_000_000), youngest: 20 * 3_600, oldest: 730 * 86_400, listed: 5 };

    /// The point a scan made at `now` compares with, the newest by the file's order whose age is in the limits, and
    /// the points after it in the file. A point dated after `now` is passed over.
    pub fn reference<'a>(&self, now: Timestamp, past: &'a [PastPoint]) -> Option<(&'a PastPoint, &'a [PastPoint])> {
        let fits = |point: &PastPoint| {
            let age = now.secs().checked_sub(point.at.secs());
            age.is_some_and(|age| (self.youngest..=self.oldest).contains(&age))
        };
        past.get(past.iter().rposition(fits)?..)?.split_first()
    }
}

/// What grew since an earlier point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grew {
    /// When the earlier point was made.
    pub since: Timestamp,
    /// The scan's version of macOS when the earlier point has another one; `None` when either is unknown.
    pub macos: Option<SystemVersion>,
    /// The largest growth first, then by name.
    pub apps: Vec<GrownApp>,
    /// The largest growth first, then by name.
    pub folders: Vec<GrownFolder>,
    /// In the point's order.
    pub categories: Vec<(CategoryId, ByteSize)>,
}

/// An app whose data grew, with its name now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrownApp {
    pub id: BundleId,
    pub name: String,
    pub by: ByteSize,
}

/// A top-level folder of the home that grew.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrownFolder {
    pub name: String,
    pub by: ByteSize,
}

/// What grew since an earlier scan and what the user cleaned since then, as the interface shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Growth {
    /// When the earlier scan ended.
    pub since: Timestamp,
    /// macOS's version now, `27.2`, when the earlier scan ran on another one.
    pub macos: Option<String>,
    /// The apps and folders that grew the most, at most five.
    pub largest: Vec<GrownItem>,
    /// How many more grew.
    pub more: u32,
    /// The categories that grew, or of which the user cleaned something, in the registry's order.
    pub categories: Vec<CategoryGrowth>,
    /// What the user cleaned with Fresher since then, put back items left out.
    pub cleaned: ByteSize,
}

/// An app whose data grew, or a top-level folder of the home that grew.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct GrownItem {
    pub kind: GrownKind,
    pub name: String,
    pub by: ByteSize,
    /// Whether Apps has a row of it; false for a folder.
    pub listed: bool,
}

/// What a grown item is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum GrownKind {
    App,
    Folder,
}

/// How much a category grew and how much of it the user cleaned; either may be zero, never both.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
pub struct CategoryGrowth {
    pub category: CategoryId,
    pub by: ByteSize,
    pub cleaned: ByteSize,
}

/// How much something grew, and since when.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
pub struct GrownSince {
    pub by: ByteSize,
    pub since: Timestamp,
}
