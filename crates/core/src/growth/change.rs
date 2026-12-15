//! What moved, either way, between any two past points, for History: a category by the space it takes, an app by its
//! data, a folder by its size. Nothing about the points' time is read.

use std::cmp::Ordering;

use serde::Serialize;
use ts_rs::TS;

use super::GrowthRules;
use super::rules::{comparable_app, comparable_category, comparable_folder};
use crate::past::PastPoint;
use crate::{ByteSize, PointSize};

/// Which way a size moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Direction {
    Grew,
    Shrank,
}

/// How much a size moved, and which way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
pub struct Moved {
    pub direction: Direction,
    pub by: ByteSize,
}

impl Moved {
    /// How `to` moved from `from`; `None` when either is partial or the move is under `min`. Exactly `min` is told.
    pub fn between(from: PointSize, to: PointSize, min: ByteSize) -> Option<Self> {
        if from.partial || to.partial {
            return None;
        }
        Self::of(from.bytes, to.bytes, min)
    }

    /// How `to` moved from `from`; `None` when nothing moved or the move is under `min`. Exactly `min` is told.
    pub fn of(from: ByteSize, to: ByteSize, min: ByteSize) -> Option<Self> {
        let (from, to) = (from.bytes(), to.bytes());
        let moved = match to.cmp(&from) {
            Ordering::Greater => Self { direction: Direction::Grew, by: ByteSize::new(to - from) },
            Ordering::Less => Self { direction: Direction::Shrank, by: ByteSize::new(from - to) },
            Ordering::Equal => return None,
        };
        (moved.by >= min).then_some(moved)
    }
}

/// What moved between two points, by at least the rules' `min`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changed {
    /// The largest move first, whatever its direction, then by name.
    pub apps: Vec<ChangedApp>,
    /// The same order.
    pub folders: Vec<ChangedFolder>,
    /// The largest move first, then by id.
    pub categories: Vec<ChangedCategory>,
}

/// An app whose data moved, with its name in the later point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedApp {
    pub id: String,
    pub name: String,
    pub moved: Moved,
}

/// A top-level folder of the home that moved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedFolder {
    pub name: String,
    pub moved: Moved,
}

/// A category whose space moved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedCategory {
    pub id: String,
    pub moved: Moved,
}

/// What moved from `from` to `to`. `between` are the points strictly between them; `by_status` says which categories
/// are never compared. A category is measured by `whole`, an app by `data`, a folder by `size`. The caller passes the
/// older point as `from`.
pub fn change(
    from: &PastPoint,
    to: &PastPoint,
    between: &[PastPoint],
    rules: &GrowthRules,
    by_status: impl Fn(&str) -> bool,
) -> Changed {
    let min = rules.min;
    let mut apps: Vec<ChangedApp> = to
        .apps
        .iter()
        .filter_map(|app| {
            let (now, then) = comparable_app(&app.id, to, from, between)?;
            let moved = Moved::between(then.data?, now.data?, min)?;
            Some(ChangedApp { id: now.id.clone(), name: now.name.clone(), moved })
        })
        .collect();
    apps.sort_by(|a, b| b.moved.by.cmp(&a.moved.by).then_with(|| a.name.cmp(&b.name)));
    let mut folders: Vec<ChangedFolder> = to
        .folders
        .iter()
        .filter_map(|folder| {
            let (now, then) = comparable_folder(&folder.name, to, from, between)?;
            let moved = Moved::between(then.size, now.size, min)?;
            Some(ChangedFolder { name: now.name.clone(), moved })
        })
        .collect();
    folders.sort_by(|a, b| b.moved.by.cmp(&a.moved.by).then_with(|| a.name.cmp(&b.name)));
    let ids =
        to.categories.iter().map(|category| category.id.as_str()).chain(to.empty.iter().map(|empty| empty.id.as_str()));
    let mut categories: Vec<ChangedCategory> = ids
        .filter(|id| !by_status(id))
        .filter_map(|id| {
            let (now, then) = comparable_category(id, to, from, between)?;
            let moved = Moved::between(then.whole?, now.whole?, min)?;
            Some(ChangedCategory { id: id.to_owned(), moved })
        })
        .collect();
    categories.sort_by(|a, b| b.moved.by.cmp(&a.moved.by).then_with(|| a.id.cmp(&b.id)));
    Changed { apps, folders, categories }
}

#[cfg(test)]
#[path = "change_tests.rs"]
mod tests;
