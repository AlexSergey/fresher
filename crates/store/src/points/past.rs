//! A point of the file as the core compares it.

use fresher_core::{PastApp, PastCategory, PastEmpty, PastFolder, PastPoint};

use super::lines::{SizeForm, StoredApp, StoredCategory, StoredEmpty, StoredFolder, StoredPoint};

impl From<StoredPoint> for PastPoint {
    fn from(point: StoredPoint) -> Self {
        Self {
            at: point.at(),
            macos: point.macos(),
            outcome: point.outcome(),
            volume: point.volume(),
            categories: point.categories.into_iter().map(category).collect(),
            empty: point.empty.into_iter().map(|StoredEmpty { id, revision }| PastEmpty { id, revision }).collect(),
            apps: point.apps.into_iter().map(app).collect(),
            folders: point.folders.into_iter().map(folder).collect(),
        }
    }
}

fn category(stored: StoredCategory) -> PastCategory {
    PastCategory {
        id: stored.id,
        revision: stored.revision,
        size: stored.size.size(),
        whole: stored.whole.map(SizeForm::size),
        without: stored.without,
    }
}

fn app(stored: StoredApp) -> PastApp {
    PastApp {
        id: stored.id,
        name: stored.name,
        installed: stored.installed,
        size: stored.size.size(),
        data: stored.data.map(SizeForm::size),
        without: stored.without,
        names: stored.names,
    }
}

fn folder(stored: StoredFolder) -> PastFolder {
    PastFolder { name: stored.name, size: stored.size.size(), without: stored.without }
}
