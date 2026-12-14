//! What grew between two scan points: pure logic, no clock and no disk. Whatever cannot be compared is left out
//! without a word: a growth missed once is far better than a wrong one. Then the form the interface gets it in.

use serde::Serialize;
use ts_rs::TS;

use crate::past::{PastApp, PastFolder, PastPoint};
use crate::{
    BundleId, ByteSize, CategoryId, PointApp, PointCategory, PointFolder, PointSize, ScanPoint, SystemVersion,
    Timestamp,
};

/// The top-level folders that are never told: `Library` is told by the apps and the categories.
const NOT_TOLD: [&str; 2] = ["Library", "Applications"];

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

/// What grew from `then` to `now` by at least `rules.min`. `between` are the points after `then`; `by_status` says
/// which categories are never compared.
pub fn compare(
    now: &ScanPoint,
    then: &PastPoint,
    between: &[PastPoint],
    rules: &GrowthRules,
    by_status: impl Fn(CategoryId) -> bool,
) -> Grew {
    let told = |by: &ByteSize| *by >= rules.min;
    let mut apps: Vec<GrownApp> = now
        .apps
        .iter()
        .filter_map(|app| {
            let by = app_growth(app, then, between).filter(told)?;
            Some(GrownApp { id: app.id.clone(), name: app.name.clone(), by })
        })
        .collect();
    apps.sort_by(|a, b| b.by.cmp(&a.by).then_with(|| a.name.cmp(&b.name)));
    let mut folders: Vec<GrownFolder> = now
        .folders
        .iter()
        .filter_map(|folder| {
            let by = folder_growth(folder, then, between).filter(told)?;
            Some(GrownFolder { name: folder.name.clone(), by })
        })
        .collect();
    folders.sort_by(|a, b| b.by.cmp(&a.by).then_with(|| a.name.cmp(&b.name)));
    let categories = now
        .categories
        .iter()
        .filter(|category| !by_status(category.id))
        .filter_map(|category| Some((category.id, category_growth(category, then, between).filter(told)?)))
        .collect();
    let macos = now.macos.filter(|version| then.macos.is_some_and(|before| before != *version));
    Grew { since: then.at, macos, apps, folders, categories }
}

/// The smaller of the growth of everything seen and of what is offered: an item that only became offered raises the
/// second alone, a new cache of an open app the first alone.
fn category_growth(now: &PointCategory, then: &PastPoint, between: &[PastPoint]) -> Option<ByteSize> {
    let before = category_in(then, now.id)?;
    let unbroken =
        between.iter().all(|point| category_in(point, now.id).is_some_and(|category| category.without == now.without));
    if before.revision != now.revision || before.without != now.without || !unbroken {
        return None;
    }
    let whole = growth(now.whole, before.whole?)?;
    let offered = growth(now.size, before.size)?;
    Some(whole.min(offered))
}

/// The growth of the app's data folders, while they have the same names.
fn app_growth(now: &PointApp, then: &PastPoint, between: &[PastPoint]) -> Option<ByteSize> {
    let before = app_in(then, &now.id)?;
    let unbroken = between.iter().all(|point| app_in(point, &now.id).is_some_and(|app| app.without == now.without));
    let same_folders = now.names.is_some() && before.names == now.names;
    if !now.installed || !before.installed || !same_folders || before.without != now.without || !unbroken {
        return None;
    }
    growth(now.data, before.data?)
}

/// The growth of a top-level folder. A point of an older version keeps no number of what was ignored, so it serves
/// only a folder with nothing ignored inside it now.
fn folder_growth(now: &PointFolder, then: &PastPoint, between: &[PastPoint]) -> Option<ByteSize> {
    if NOT_TOLD.contains(&now.name.as_str()) || now.name.starts_with('.') {
        return None;
    }
    let before = folder_in(then, &now.name)?;
    let unbroken =
        between.iter().all(|point| folder_in(point, &now.name).is_some_and(|folder| folder.without == now.without));
    if before.without != now.without || !unbroken {
        return None;
    }
    growth(now.size, before.size)
}

/// How much `now` is above `then`; `None` when either is not known in full or it shrank.
fn growth(now: PointSize, then: PointSize) -> Option<ByteSize> {
    if now.partial || then.partial {
        return None;
    }
    now.bytes.bytes().checked_sub(then.bytes.bytes()).map(ByteSize::new)
}

/// What a past point knows of a category, listed or proven empty.
struct Known {
    revision: u32,
    size: PointSize,
    whole: Option<PointSize>,
    without: Option<u32>,
}

/// The category `id` in `point`; `None` when the point does not know it.
fn category_in(point: &PastPoint, id: CategoryId) -> Option<Known> {
    let listed = point.categories.iter().find(|category| category.id == id.as_str()).map(|category| Known {
        revision: category.revision,
        size: category.size,
        whole: category.whole,
        without: category.without,
    });
    listed.or_else(|| {
        let zero = PointSize { bytes: ByteSize::ZERO, partial: false };
        let empty = point.empty.iter().find(|empty| empty.id == id.as_str())?;
        Some(Known { revision: empty.revision, size: zero, whole: Some(zero), without: None })
    })
}

/// The app `id` in `point`, whatever the case of its letters: two ids equal so are the same `BundleId`, and a text
/// that is no bundle id equals none.
fn app_in<'a>(point: &'a PastPoint, id: &BundleId) -> Option<&'a PastApp> {
    point.apps.iter().find(|app| app.id.eq_ignore_ascii_case(id.folded()))
}

/// The top-level folder `name` in `point`.
fn folder_in<'a>(point: &'a PastPoint, name: &str) -> Option<&'a PastFolder> {
    point.folders.iter().find(|folder| folder.name == name)
}

#[cfg(test)]
#[path = "growth_tests.rs"]
mod tests;
