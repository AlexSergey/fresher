//! The parts of a scan point read from the home in the committed state: the storage map's app groups and the home's
//! top-level folders, each less what the ignore lists hide inside it, and the home's volume.

use std::path::{Path, PathBuf};

use fresher_core::{
    ChildOrder, DiskSpace, DiskState, Finding, MeaningGroup, NodeId, NodeKind, PointApp, PointFolder, Sizes,
};

use crate::claims::minus;
use crate::point::{plain, point_size};
use crate::results::{Committed, add};
use crate::settings::Ignored;
use crate::storage::meaning::meaning;
use crate::storage::shares::Shares;

/// The apps and top-level folders of the home, in no particular order, and the home's volume.
pub(crate) struct HomeParts {
    pub(crate) apps: Vec<PointApp>,
    pub(crate) folders: Vec<PointFolder>,
    /// `None` when the volume's space could not be read.
    pub(crate) volume: Option<DiskSpace>,
}

/// The parts of `home` in `committed`. The apps are the storage map's app groups over the home built from `findings`
/// (the shown ones that name their app), each data folder less what is hidden inside it; an app left with nothing has
/// no entry. Each top-level folder is its whole size less what is hidden inside it; an ignored one has no entry, and
/// so has a top-level file, whose name is an item's.
pub(crate) fn home_parts(committed: &Committed, findings: &[Finding], ignored: &Ignored, home: &Path) -> HomeParts {
    let state = &*committed.state;
    let volume = committed.volumes.group(&[home.to_path_buf()]).into_iter().find_map(|group| group.space.cloned());
    let Some(root) = state.find(home) else { return HomeParts { apps: Vec::new(), folders: Vec::new(), volume } };
    let shares = committed.shares();
    let hidden = Hidden::of(state, shares, ignored, home);
    let apps = meaning(state, shares, &committed.places, findings, &[root])
        .into_iter()
        .filter_map(|group| app(group, state, ignored, &hidden))
        .collect();
    HomeParts { apps, folders: folders(state, root, ignored, &hidden), volume }
}

/// An app group of the map as a point's app, its data folders less what is hidden inside them (a data folder at or
/// below a hidden place or an ignored path adds nothing); `None` for any other group or an app with no byte left. A
/// data folder's bytes are those no counted owner keeps, as a hidden place's are: nothing is taken out twice.
fn app(group: MeaningGroup, state: &dyn DiskState, ignored: &Ignored, hidden: &Hidden) -> Option<PointApp> {
    let MeaningGroup::App { app, categories, data, .. } = group else { return None };
    let kept = categories.iter().map(|share| share.sizes);
    let left = data.iter().map(|place| match state.path(place.node) {
        Some(path) if hidden.covers(&path) || ignored.paths.iter().any(|ignored| path.starts_with(ignored)) => {
            Sizes::ZERO
        }
        Some(path) => minus(place.sizes, hidden.inside(&path)),
        None => place.sizes,
    });
    let sizes = kept.chain(left).fold(Sizes::ZERO, add);
    (sizes.allocated.bytes() > 0).then(|| PointApp {
        id: app.id,
        name: plain(&app.name),
        installed: app.installed,
        size: point_size(sizes),
    })
}

/// The top-level folders of the home node `root`, each less what is hidden inside it; an ignored folder, a folder
/// with no byte left and a top-level file have no entry.
fn folders(state: &dyn DiskState, root: NodeId, ignored: &Ignored, hidden: &Hidden) -> Vec<PointFolder> {
    let Some(page) = state.children(root, ChildOrder::ByName, 0, u32::MAX) else { return Vec::new() };
    page.nodes
        .into_iter()
        .filter(|child| child.kind == NodeKind::Folder)
        .filter_map(|child| {
            let path = state.path(child.id)?;
            if ignored.paths.iter().any(|ignored| path.starts_with(ignored)) {
                return None;
            }
            let sizes = minus(child.sizes, hidden.inside(&path));
            (sizes.allocated.bytes() > 0).then(|| PointFolder { name: plain(&child.name), size: point_size(sizes) })
        })
        .collect()
}

/// The topmost places below the home the ignore lists hide (an ignored path, or a claim of an ignored category,
/// module or group), each with its bytes no counted owner keeps: the bytes a total of the home leaves out.
struct Hidden(Vec<(PathBuf, Sizes)>);

impl Hidden {
    fn of(state: &dyn DiskState, shares: &Shares, ignored: &Ignored, home: &Path) -> Self {
        if ignored.paths.is_empty() && ignored.categories.is_empty() && ignored.hidden_modules.is_empty() {
            return Self(Vec::new());
        }
        let mut paths: Vec<PathBuf> = ignored.paths.iter().filter(|path| path.starts_with(home)).cloned().collect();
        paths.extend(state.owned().into_iter().filter_map(|(node, category)| {
            let path = state.path(node)?;
            (path.starts_with(home) && ignored.hides_place(category, &path)).then_some(path)
        }));
        // Sorted by components, a place's descendants follow it: only the first of each run is topmost.
        paths.sort();
        let mut topmost: Vec<PathBuf> = Vec::new();
        for path in paths {
            if !topmost.last().is_some_and(|above| path.starts_with(above)) {
                topmost.push(path);
            }
        }
        let places = topmost
            .into_iter()
            .filter_map(|path| {
                let node = state.find(&path)?;
                let sizes = state.node(node)?.sizes;
                Some((path, minus(sizes, shares.explained(state, node))))
            })
            .collect();
        Self(places)
    }

    /// Whether `path` is at or below a hidden place.
    fn covers(&self, path: &Path) -> bool {
        self.0.iter().any(|(place, _)| path.starts_with(place))
    }

    /// The hidden bytes at or below `path`.
    fn inside(&self, path: &Path) -> Sizes {
        self.0.iter().filter(|(place, _)| place.starts_with(path)).map(|&(_, sizes)| sizes).fold(Sizes::ZERO, add)
    }
}
