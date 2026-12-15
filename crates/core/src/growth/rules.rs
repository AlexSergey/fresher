//! Whether an entry of two points may be compared at all, whichever way it moved. One rule per kind, shared by
//! [`compare`](super::compare) and [`change`](super::change): an entry they refuse is not told.

use crate::past::{PastApp, PastFolder, PastPoint};
use crate::{BundleId, ByteSize, PointSize};

/// The top-level folders that are never told: `Library` is told by the apps and the categories.
const NOT_TOLD: [&str; 2] = ["Library", "Applications"];

/// What a point knows of a category, listed or proven empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Known {
    pub(crate) revision: u32,
    /// What Clean up offered.
    pub(crate) size: PointSize,
    /// Everything the scan saw of it; `None` in a point of an older version.
    pub(crate) whole: Option<PointSize>,
    pub(crate) without: Option<u32>,
}

/// The category `id` of `to` and `from`, of `to` first, when the two may be compared: both know it (listed or empty),
/// the same revision, the same `without`, both `whole` there and complete, and every point of `between` knows it with
/// the same `without` as `to`. Whether its status keeps it out is the caller's to say.
pub(crate) fn comparable_category(
    id: &str,
    to: &PastPoint,
    from: &PastPoint,
    between: &[PastPoint],
) -> Option<(Known, Known)> {
    let (now, then) = (category_in(to, id)?, category_in(from, id)?);
    let complete = |known: &Known| known.whole.is_some_and(|whole| !whole.partial);
    let unbroken = between.iter().all(|point| category_in(point, id).is_some_and(|known| known.without == now.without));
    let comparable =
        now.revision == then.revision && now.without == then.without && complete(&now) && complete(&then) && unbroken;
    comparable.then_some((now, then))
}

/// The app `id` of `to` and `from`, of `to` first, when the two may be compared: both list it (the case of the id does
/// not matter; an id the core refuses matches nothing), installed in both, the same `without`, the number of its data
/// folders' names there and equal, both `data` there and complete, and every point of `between` lists it with the same
/// `without` as `to`.
pub(crate) fn comparable_app<'a>(
    id: &str,
    to: &'a PastPoint,
    from: &'a PastPoint,
    between: &[PastPoint],
) -> Option<(&'a PastApp, &'a PastApp)> {
    let id = BundleId::new(id).ok()?;
    let (now, then) = (app_in(to, &id)?, app_in(from, &id)?);
    let complete = |app: &PastApp| app.data.is_some_and(|data| !data.partial);
    let unbroken = between.iter().all(|point| app_in(point, &id).is_some_and(|app| app.without == now.without));
    let comparable = now.installed
        && then.installed
        && now.names.is_some()
        && now.names == then.names
        && now.without == then.without
        && complete(now)
        && complete(then)
        && unbroken;
    comparable.then_some((now, then))
}

/// The top-level folder `name` of `to` and `from`, of `to` first, when the two may be compared: not `Library`,
/// `Applications` or a hidden folder, in both, the same `without`, both sizes complete, and every point of `between`
/// lists it with the same `without` as `to`. A point of an older version keeps no number of what was ignored, so it
/// serves only a folder with nothing ignored inside it in `to`.
pub(crate) fn comparable_folder<'a>(
    name: &str,
    to: &'a PastPoint,
    from: &'a PastPoint,
    between: &[PastPoint],
) -> Option<(&'a PastFolder, &'a PastFolder)> {
    if NOT_TOLD.contains(&name) || name.starts_with('.') {
        return None;
    }
    let (now, then) = (folder_in(to, name)?, folder_in(from, name)?);
    let unbroken =
        between.iter().all(|point| folder_in(point, name).is_some_and(|folder| folder.without == now.without));
    let comparable = now.without == then.without && !now.size.partial && !then.size.partial && unbroken;
    comparable.then_some((now, then))
}

/// The category `id` in `point`; `None` when the point does not know it.
fn category_in(point: &PastPoint, id: &str) -> Option<Known> {
    let listed = point.categories.iter().find(|category| category.id == id).map(|category| Known {
        revision: category.revision,
        size: category.size,
        whole: category.whole,
        without: category.without,
    });
    listed.or_else(|| {
        let zero = PointSize { bytes: ByteSize::ZERO, partial: false };
        let empty = point.empty.iter().find(|empty| empty.id == id)?;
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
