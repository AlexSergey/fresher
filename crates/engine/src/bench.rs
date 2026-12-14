//! Entry points for the hand-run measurements (`crates/e2e/tests/storage_budget.rs`, `largest_budget.rs`): they reach
//! crate-private parts. Not part of the API.

use std::mem::size_of;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use fresher_core::{
    ByteSize, CategoryId, DiskState, FolderRow, FoldersPage, FoldersQuery, ItemRule, MAX_PAGE, PastPoint, PointOutcome,
    PointsError, ScanPoint, ScanPoints, SystemFacts, SystemPorts, Timestamp,
};

use crate::largest::folders::{Listed, folders_page, left_alone};
use crate::largest::{HomeItems, Item, Items, with_bare_ground};
use crate::point::{Categories, assemble};
use crate::point_home::home_parts;
use crate::results::Results;
use crate::settings::Ignored;
use crate::storage::attribution::AppPlaces;
use crate::storage::roots::RootVolumes;
use crate::storage::shares::Shares;
use crate::withheld::Withheld;

/// A scan points port that keeps nothing: for the engines of the measurements and of the tests that look at no point.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoPoints;

impl ScanPoints for NoPoints {
    fn append(&self, _point: &ScanPoint) -> Result<(), PointsError> {
        Ok(())
    }

    fn past(&self) -> Result<Vec<PastPoint>, PointsError> {
        Ok(Vec::new())
    }
}

/// The point of a scan of `state` over the home `home`, built as a scan's end builds it: the state's shares first (the
/// first map query then finds them built), then the home's apps and folders. Nothing ignored, no app installed, no
/// category total.
pub fn point_of(state: Arc<dyn DiskState>, home: &Path) -> Option<ScanPoint> {
    PointBench::build(state, home, AppPlaces::default(), Ignored::default()).point()
}

/// A committed state ready for its point: what a scan keeps at its commit is worked out, its shares are not.
#[derive(Debug)]
pub struct PointBench {
    results: Results,
    ignored: Ignored,
    home: PathBuf,
}

impl PointBench {
    /// `state` over the home `home` with the apps of `system` installed and the claims of `category` ignored.
    pub fn ignoring(state: Arc<dyn DiskState>, home: &Path, system: &SystemPorts, category: CategoryId) -> Self {
        let places = AppPlaces::of(&*state, &SystemFacts::new(system));
        let ignored = Ignored { categories: vec![category.as_str().to_owned()], ..Ignored::default() };
        Self::build(state, home, places, ignored)
    }

    fn build(state: Arc<dyn DiskState>, home: &Path, places: AppPlaces, ignored: Ignored) -> Self {
        let mut results = Results::new(Withheld::offered());
        results.set_ignored(ignored.clone());
        results.keep_state(state, places, RootVolumes::default(), Vec::new());
        Self { results, ignored, home: home.to_path_buf() }
    }

    /// The point, built as [`point_of`] says.
    pub fn point(&self) -> Option<ScanPoint> {
        let committed = self.results.committed()?;
        let parts = home_parts(&committed, &[], &self.ignored, &self.home);
        Some(assemble(Timestamp::from_secs(0), PointOutcome::Completed, None, Categories::default(), Vec::new(), parts))
    }
}

/// The shares of a state, built as the first map query after a commit builds them, with nothing ignored.
#[derive(Debug)]
pub struct SharesBench {
    shares: Shares,
}

impl SharesBench {
    /// Builds the shares of `state`, nothing ignored.
    pub fn build(state: &dyn DiskState) -> Self {
        Self { shares: Shares::of(state, &Ignored::default(), &Withheld::offered()) }
    }

    /// The bytes the shares hold on the heap.
    pub fn heap_bytes(&self) -> usize {
        self.shares.heap_bytes()
    }
}

/// The Files list's items of a state, built as the first Largest query after a commit builds them.
#[derive(Debug)]
pub struct LargestBench {
    items: Items,
}

impl LargestBench {
    /// The items of `state` below the node at `home` at least `min` large, by the engine's rule with no `Library` or
    /// Trash under the home; nothing when the state does not hold `home`.
    pub fn build(state: &dyn DiskState, home: &Path, min: ByteSize) -> Self {
        Self::build_with(state, home, &HomeItems::new(None, None), min)
    }

    /// The same with `rule` in place of the engine's: a rule that calls more nodes items fills the list to its cap.
    pub fn build_with(state: &dyn DiskState, home: &Path, rule: &dyn ItemRule, min: ByteSize) -> Self {
        let items = state.find(home).map_or_else(
            || Items { min, list: Vec::new(), truncated: false },
            |home| Items::of(state, home, rule, min),
        );
        Self { items }
    }

    /// How many items are kept.
    pub fn len(&self) -> usize {
        self.items.list.len()
    }

    /// Whether no item is kept.
    pub fn is_empty(&self) -> bool {
        self.items.list.is_empty()
    }

    /// The bytes the kept items hold on the heap: the list and each item's path.
    pub fn heap_bytes(&self) -> usize {
        let paths: usize = self.items.list.iter().map(|item| item.path.capacity()).sum();
        self.items.list.capacity() * size_of::<Item>() + paths
    }
}

/// The Folders list of a state and its first page, built as `Engine::largest_folders` builds them.
#[derive(Debug)]
pub struct FoldersBench {
    listed: Vec<Listed>,
    page: FoldersPage,
}

impl FoldersBench {
    /// The folders below the node at `home` of at least `min` large that nothing changed in since `before`, by the
    /// engine's rule with no `Library` or Trash under the home, over a ground that ignores and protects nothing, and
    /// the page of the first `MAX_PAGE`. Nothing when the state does not hold `home`.
    pub fn build(state: &dyn DiskState, home: &Path, min: ByteSize, before: Timestamp) -> Self {
        let Some(root) = state.find(home) else {
            let page = crate::largest::folders::empty_folders(0, min, 0);
            return Self { listed: Vec::new(), page };
        };
        with_bare_ground(state, home, |ground| {
            let listed = left_alone(ground, root, &HomeItems::new(None, None), min, before);
            let sizes = state.node(root).map(|node| node.sizes).unwrap_or_default();
            let page = folders_page(&listed, FoldersQuery { offset: 0, limit: MAX_PAGE }, ground, sizes, min, 0);
            Self { listed, page }
        })
    }

    /// How many folders are listed.
    pub fn len(&self) -> usize {
        self.listed.len()
    }

    /// Whether no folder is listed.
    pub fn is_empty(&self) -> bool {
        self.listed.is_empty()
    }

    /// The bytes the list and its page hold on the heap: the list, each folder's path and name, and the rows.
    pub fn heap_bytes(&self) -> usize {
        let each: usize = self.listed.iter().map(|(node, path, _)| path.capacity() + node.name.len()).sum();
        let rows: usize = self.page.rows.iter().map(|row| row.place.capacity() + row.node.name.len()).sum();
        self.listed.capacity() * size_of::<Listed>() + each + self.page.rows.capacity() * size_of::<FolderRow>() + rows
    }
}
