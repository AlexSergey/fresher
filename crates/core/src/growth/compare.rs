//! What grew since a reference, for the Clean up tile and the apps: only growth, of what can be removed.

use super::rules::{comparable_app, comparable_category, comparable_folder};
use super::{Grew, GrownApp, GrownFolder, GrowthRules};
use crate::past::PastPoint;
use crate::{ByteSize, CategoryId, PointSize, ScanPoint};

/// What grew from `then` to `now` by at least `rules.min`. `between` are the points after `then`; `by_status` says
/// which categories are never compared.
pub fn compare(
    now: &ScanPoint,
    then: &PastPoint,
    between: &[PastPoint],
    rules: &GrowthRules,
    by_status: impl Fn(CategoryId) -> bool,
) -> Grew {
    let to = PastPoint::from(now);
    let told = |by: &ByteSize| *by >= rules.min;
    let mut apps: Vec<GrownApp> = now
        .apps
        .iter()
        .filter_map(|app| {
            let (now_app, then_app) = comparable_app(app.id.as_str(), &to, then, between)?;
            let by = growth(now_app.data?, then_app.data?).filter(told)?;
            Some(GrownApp { id: app.id.clone(), name: app.name.clone(), by })
        })
        .collect();
    apps.sort_by(|a, b| b.by.cmp(&a.by).then_with(|| a.name.cmp(&b.name)));
    let mut folders: Vec<GrownFolder> = now
        .folders
        .iter()
        .filter_map(|folder| {
            let (now_folder, then_folder) = comparable_folder(&folder.name, &to, then, between)?;
            let by = growth(now_folder.size, then_folder.size).filter(told)?;
            Some(GrownFolder { name: folder.name.clone(), by })
        })
        .collect();
    folders.sort_by(|a, b| b.by.cmp(&a.by).then_with(|| a.name.cmp(&b.name)));
    let categories = now
        .categories
        .iter()
        .filter(|category| !by_status(category.id))
        .filter_map(|category| {
            let (now_known, then_known) = comparable_category(category.id.as_str(), &to, then, between)?;
            // The smaller of the growth of everything seen and of what is offered: an item that only became offered
            // raises the second alone, a new cache of an open app the first alone. What is offered must be known in
            // full too, which the shared rule does not ask.
            let whole = growth(now_known.whole?, then_known.whole?)?;
            let offered = growth(now_known.size, then_known.size)?;
            let by = whole.min(offered);
            told(&by).then_some((category.id, by))
        })
        .collect();
    let macos = now.macos.filter(|version| then.macos.is_some_and(|before| before != *version));
    Grew { since: then.at, macos, apps, folders, categories }
}

/// How much `now` is above `then`; `None` when either is not known in full or it shrank.
fn growth(now: PointSize, then: PointSize) -> Option<ByteSize> {
    if now.partial || then.partial {
        return None;
    }
    now.bytes.bytes().checked_sub(then.bytes.bytes()).map(ByteSize::new)
}

#[cfg(test)]
#[path = "compare_tests.rs"]
mod tests;
