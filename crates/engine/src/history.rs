//! The History tab's timeline and two scans compared: the points file, and for a comparison the journal, read only
//! when the user asks, and what may be shown decided by the registry and the ignore lists at that moment.

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

use fresher_core::growth::GrowthRules;
use fresher_core::history::{self, History, HistoryProblem, HistoryRules, ScanComparison, ScanPair, ShownCategory};
use fresher_core::{ByteSize, CategoryDescriptor, PastPoint, PointsError};

use crate::cleanup::cleaned_since;
use crate::engine::Shared;
use crate::error::lock_anyway;
use crate::settings::Ignored;

/// Every scan kept, as the history file holds it now.
pub(crate) fn history(shared: &Shared) -> History {
    let past = match read(shared) {
        Ok(past) => past,
        Err(problem) => return History::failed(problem),
    };
    let now = Now::of(shared);
    history::timeline(&past, &HistoryRules::DEFAULT, &GrowthRules::DEFAULT, |id| now.shown(id))
}

/// The two scans of `pair` compared, with what was cleaned between them; `None` when the history cannot be read, a
/// scan of the pair is not kept, or both are the same.
pub(crate) fn compare(shared: &Shared, pair: ScanPair) -> Option<ScanComparison> {
    let past = read(shared).ok()?;
    let (from, to) = history::resolve(&past, pair)?;
    let (then, at) = (past.get(from)?.at, past.get(to)?.at);
    let now = Now::of(shared);
    let cleaned =
        shared.cleanup.as_ref().map_or(ByteSize::ZERO, |ports| cleaned_since(ports, then, at, &now.ignored).total);
    history::comparison(
        &past,
        from,
        to,
        &HistoryRules::DEFAULT,
        &GrowthRules::DEFAULT,
        |id| now.shown(id),
        |name| now.folder_shown(name),
        cleaned,
    )
}

/// The points of the history, or why they cannot be read (logged without a path).
fn read(shared: &Shared) -> Result<Vec<PastPoint>, HistoryProblem> {
    shared.ports.points.past().map_err(|error| match error {
        PointsError::NewerVersion => HistoryProblem::Newer,
        error => {
            tracing::warn!(%error, "the history of scans could not be read");
            HistoryProblem::Unreadable
        }
    })
}

/// What may be shown now: the registry's categories not counted by status, less what the ignore lists hide.
struct Now<'a> {
    categories: HashMap<&'static str, &'a CategoryDescriptor>,
    ignored: Ignored,
    home: Option<PathBuf>,
}

impl<'a> Now<'a> {
    fn of(shared: &'a Shared) -> Self {
        let ignored = lock_anyway(&shared.settings).ignored(&shared.registry);
        let categories = shared.registry.categories().map(|category| (category.id().as_str(), category)).collect();
        Self { categories, ignored, home: shared.home() }
    }

    fn shown(&self, id: &str) -> Option<ShownCategory> {
        let category = self.categories.get(id)?;
        if category.by_status() || self.ignored.hides_category(category.id()) {
            return None;
        }
        Some(ShownCategory { id: category.id(), icon: category.icon(), danger: category.danger() })
    }

    /// Whether the top-level folder `name` of the home is shown: a single name, not at or below an ignored path. With
    /// no home known, none is.
    fn folder_shown(&self, name: &str) -> bool {
        let single = matches!(Path::new(name).components().collect::<Vec<_>>()[..], [Component::Normal(_)]);
        self.home.as_ref().is_some_and(|home| single && !self.ignored.hides_path(&home.join(name)))
    }
}

#[cfg(test)]
#[path = "history_tests.rs"]
mod tests;
