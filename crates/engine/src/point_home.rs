//! The parts of a scan point read from the home in the committed state: the storage map's app groups and the home's
//! top-level folders, each less what the ignore lists hide inside it, and the home's volume.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use fresher_core::{
    BundleId, ChildOrder, DiskSpace, DiskState, Finding, MeaningGroup, NodeId, NodeKind, PointApp, PointFolder, Sizes,
    data_names,
};

use crate::claims::minus;
use crate::fingerprint::fingerprint;
use crate::point::{plain, point_size};
use crate::point_hidden::Hidden;
use crate::results::{Committed, add};
use crate::settings::Ignored;
use crate::storage::attribution::AppPlaces;
use crate::storage::meaning::meaning;

/// The apps and top-level folders of the home, in no particular order, and the home's volume.
pub(crate) struct HomeParts {
    pub(crate) apps: Vec<PointApp>,
    pub(crate) folders: Vec<PointFolder>,
    /// `None` when the volume's space could not be read.
    pub(crate) volume: Option<DiskSpace>,
    /// Where each installed app's data folders are in the home, the ignored ones too. Never written.
    pub(crate) places: HashMap<BundleId, Vec<PathBuf>>,
}

/// The parts of `home` in `committed`. The apps are the storage map's app groups over the home built from `findings`
/// (the shown ones that name their app), each data folder less what is hidden inside it; an app left with nothing has
/// no entry. Its data are its data folders whole, whatever is claimed in them. Each top-level folder is its whole size
/// less what is hidden inside it; an ignored one has no entry, and so has a top-level file, whose name is an item's.
pub(crate) fn home_parts(committed: &Committed, findings: &[Finding], ignored: &Ignored, home: &Path) -> HomeParts {
    let state = &*committed.state;
    let volume = committed.volumes.group(&[home.to_path_buf()]).into_iter().find_map(|group| group.space.cloned());
    let Some(root) = state.find(home) else {
        return HomeParts { apps: Vec::new(), folders: Vec::new(), volume, places: HashMap::new() };
    };
    let shares = committed.shares();
    let hidden = Hidden::of(state, shares, ignored, home);
    let folders_of = data_folders(state, &committed.places, home);
    let apps = meaning(state, shares, &committed.places, findings, &[root])
        .into_iter()
        .filter_map(|group| app(group, &committed.places, &folders_of, state, &hidden))
        .collect();
    let places = folders_of
        .into_iter()
        .map(|(app, folders)| (app, folders.into_iter().map(|(path, _)| path).collect()))
        .collect();
    HomeParts { apps, folders: folders(state, root, &hidden), volume, places }
}

/// An app group of the map as a point's app, its data folders less what is hidden inside them (a data folder at or
/// below a hidden place adds nothing); `None` for any other group or an app with no byte left. A
/// data folder's bytes are those no counted owner keeps, as a hidden place's are: nothing is taken out twice.
fn app(
    group: MeaningGroup,
    attributed: &AppPlaces,
    folders_of: &HashMap<BundleId, Vec<(PathBuf, NodeId)>>,
    state: &dyn DiskState,
    hidden: &Hidden,
) -> Option<PointApp> {
    let MeaningGroup::App { app, categories, data, .. } = group else { return None };
    let kept = categories.iter().map(|share| share.sizes);
    let left = data.iter().map(|place| match state.path(place.node) {
        Some(path) if hidden.covers(&path) => Sizes::ZERO,
        Some(path) => minus(place.sizes, hidden.unclaimed_inside(&path)),
        None => place.sizes,
    });
    let sizes = kept.chain(left).fold(Sizes::ZERO, add);
    if sizes.allocated.bytes() == 0 {
        return None;
    }
    let folders = folders_of.get(&app.id).map_or(&[][..], Vec::as_slice);
    let data = Data::of(folders, state, hidden);
    let mut whole = point_size(data.sizes);
    whole.partial |= attributed.unlisted();
    Some(PointApp {
        id: app.id,
        name: plain(&app.name),
        installed: app.installed,
        size: point_size(sizes),
        data: whole,
        without: data.without,
        names: data.names,
    })
}

/// The top-level folders of the home node `root`, each less what is hidden inside it; an ignored folder, a folder
/// with no byte left and a top-level file have no entry.
fn folders(state: &dyn DiskState, root: NodeId, hidden: &Hidden) -> Vec<PointFolder> {
    let Some(page) = state.children(root, ChildOrder::ByName, 0, u32::MAX) else { return Vec::new() };
    page.nodes
        .into_iter()
        .filter(|child| child.kind == NodeKind::Folder)
        .filter_map(|child| {
            let path = state.path(child.id)?;
            if hidden.covers(&path) {
                return None;
            }
            let sizes = minus(child.sizes, hidden.inside(&path));
            (sizes.allocated.bytes() > 0).then(|| PointFolder {
                name: plain(&child.name),
                size: point_size(sizes),
                without: fingerprint(&hidden.reasons(&path)),
            })
        })
        .collect()
}

/// Where each app's data folders are in the home: the folders found for its id, each once; one inside another is left
/// out, its bytes are the outer one's. An app's bundle is none of them.
fn data_folders(state: &dyn DiskState, places: &AppPlaces, home: &Path) -> HashMap<BundleId, Vec<(PathBuf, NodeId)>> {
    let mut found: HashMap<BundleId, Vec<(PathBuf, NodeId)>> = HashMap::new();
    for (node, app) in places.folders() {
        if let Some(path) = state.path(node).filter(|path| path.starts_with(home)) {
            found.entry(app.id.clone()).or_default().push((path, node));
        }
    }
    for folders in found.values_mut() {
        // Sorted by components, a folder's descendants follow it: only the first of each run is kept.
        folders.sort_unstable_by(|(a, _), (b, _)| a.cmp(b));
        folders.dedup_by(|(path, _), (above, _)| path.starts_with(above));
    }
    found
}

/// An app's data folders, as a point keeps them.
struct Data {
    sizes: Sizes,
    without: Option<u32>,
    names: Option<u32>,
}

impl Data {
    /// The whole sizes of the data `folders`, less what is hidden inside them, the claims playing no part,
    /// with the numbers of what is ignored there and of the folders' names. A folder the ignore lists cover adds no
    /// byte.
    fn of(folders: &[(PathBuf, NodeId)], state: &dyn DiskState, hidden: &Hidden) -> Self {
        let (mut sizes, mut reasons, mut names) = (Sizes::ZERO, BTreeSet::new(), Vec::new());
        for (path, node) in folders {
            reasons.extend(hidden.reasons(path));
            let Some(node) = state.node(*node) else { continue };
            if matches!(node.kind, NodeKind::Folder | NodeKind::Collapsed) {
                names.push(node.name);
            }
            if !hidden.covers(path) {
                sizes = add(sizes, minus(node.sizes, hidden.inside(path)));
            }
        }
        Self { sizes, without: fingerprint(&reasons), names: data_names(names) }
    }
}
