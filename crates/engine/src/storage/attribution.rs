//! The owners of the places of a committed state: each installed app's data folders, found by its bundle id under
//! the known folders of app data, its bundle when a root holds it, and the Trash. Worked out once at the commit, with the
//! scan's facts of the system; nothing is written anywhere.

use std::collections::{BTreeMap, HashMap};
use std::iter;
use std::path::Path;

use fresher_core::{
    AppRef, BundleId, ChildOrder, DiskState, InstalledApp, KnownFolder, LaunchAgent, NodeId, SystemFacts, carrier,
};

/// The known folders whose first-level children are named after the app they belong to.
const APP_DATA: [KnownFolder; 7] = [
    KnownFolder::AppCaches,
    KnownFolder::AppSupport,
    KnownFolder::Containers,
    KnownFolder::GroupContainers,
    KnownFolder::Preferences,
    KnownFolder::Logs,
    KnownFolder::SavedState,
];

/// The places of one state that belong to an installed app, and the Trash.
#[derive(Debug, Default)]
pub(crate) struct AppPlaces {
    /// The installed apps; `None` when they could not be listed: the map then names no app.
    apps: Option<Vec<AppRef>>,
    /// The installed apps `apps` was made from, as listed; `None` when they could not be listed.
    installed: Option<Vec<InstalledApp>>,
    /// Whether the listing read every apps folder and bundle: no installed app is missing from `installed`.
    complete: bool,
    /// The user's launch agents that name their program, read with the installed apps; none when they could not be
    /// listed.
    launch_agents: Vec<LaunchAgent>,
    /// Each installed app's id and its helpers', in lower case: the app's position in `apps`.
    ids: HashMap<String, usize>,
    /// The data folders found, each with its app's position in `apps`.
    folders: Vec<(NodeId, usize)>,
    /// The bundles found, the same way.
    bundles: Vec<(NodeId, usize)>,
    /// Whether a known folder of app data is there, or may be, and was not listed in full: a data folder of any app
    /// may be missing from `folders`.
    unlisted: bool,
    trash: Option<NodeId>,
}

impl AppPlaces {
    /// The places of `state` by the facts of the scan that committed it. The installed apps are listed here when no
    /// module asked for them; a listing that fails leaves the apps out (logged), never the rest.
    pub(crate) fn of(state: &dyn DiskState, system: &SystemFacts) -> Self {
        let trash = system.locate(KnownFolder::Trash).and_then(|path| state.find(&path));
        let installed = match system.installed_apps() {
            Ok(installed) => installed,
            Err(error) => {
                tracing::warn!(%error, "the storage map names no app: the installed apps could not be listed");
                return Self { trash, ..Self::default() };
            }
        };
        let complete = system.installed_apps_complete().is_ok();
        let launch_agents = system.launch_agents().to_vec();
        let mut ids = ids(installed);
        to_carriers(&mut ids, installed, system);
        let mut folders = Vec::new();
        let mut unlisted = false;
        for folder in APP_DATA {
            let Some(path) = system.locate(folder) else { continue };
            unlisted |= !is_listed(state, &path);
            let Some(node) = state.find(&path) else { continue };
            let Some(page) = state.children(node, ChildOrder::ByName, 0, u32::MAX) else { continue };
            for child in page.nodes {
                if let Some(app) = named_after(installed, &ids, &child.name) {
                    folders.push((child.id, app));
                }
            }
        }
        let bundles = installed
            .iter()
            .enumerate()
            .filter_map(|(position, app)| Some((state.find(&app.path)?, position)))
            .collect();
        let apps = installed
            .iter()
            .map(|app| AppRef { id: app.bundle_id.clone(), name: app.name.clone(), installed: true })
            .collect();
        Self {
            apps: Some(apps),
            installed: Some(installed.to_vec()),
            complete,
            launch_agents,
            ids,
            folders,
            bundles,
            unlisted,
            trash,
        }
    }
}

impl AppPlaces {
    /// The app `id` names: the installed app whose own id or helper's it is (its own name wins), else `name`, or the
    /// id itself when none is given, no longer installed. `None` when the installed apps could not be listed.
    pub(crate) fn app(&self, id: &BundleId, name: Option<&str>) -> Option<AppRef> {
        let apps = self.apps.as_ref()?;
        let installed = self.ids.get(id.folded()).and_then(|&position| apps.get(position));
        Some(installed.cloned().unwrap_or_else(|| AppRef {
            id: id.clone(),
            name: name.map_or_else(|| id.to_string(), str::to_owned),
            installed: false,
        }))
    }

    /// The data folders and bundles found, each with the installed app it belongs to.
    pub(crate) fn data(&self) -> impl Iterator<Item = (NodeId, &AppRef)> + '_ {
        self.named(self.folders.iter().chain(&self.bundles))
    }

    /// The data folders found, each with the installed app it belongs to; no bundle.
    pub(crate) fn folders(&self) -> impl Iterator<Item = (NodeId, &AppRef)> + '_ {
        self.named(self.folders.iter())
    }

    /// Whether a data folder of any app may be missing: a known folder of app data was not listed in full.
    pub(crate) const fn unlisted(&self) -> bool {
        self.unlisted
    }

    fn named<'a>(
        &'a self,
        places: impl Iterator<Item = &'a (NodeId, usize)> + 'a,
    ) -> impl Iterator<Item = (NodeId, &'a AppRef)> + 'a {
        let apps = self.apps.as_deref().unwrap_or_default();
        places.filter_map(|&(node, position)| Some((node, apps.get(position)?)))
    }

    /// The node of the user's Trash; `None` when no root holds it.
    pub(crate) fn trash(&self) -> Option<NodeId> {
        self.trash
    }

    /// The installed apps of the state, as listed; `None` when they could not be listed.
    pub(crate) fn installed(&self) -> Option<&[InstalledApp]> {
        self.installed.as_deref()
    }

    /// Whether the installed apps were listed in full: every apps folder and bundle read.
    pub(crate) const fn installed_complete(&self) -> bool {
        self.complete
    }

    /// The user's launch agents that name their program, as the scan read them; none when the installed apps could
    /// not be listed.
    pub(crate) fn launch_agents(&self) -> &[LaunchAgent] {
        &self.launch_agents
    }
}

/// Whether `state` tells all that is in the folder `path`: it was listed in full, or the nearest folder above it was
/// and does not hold it.
fn is_listed(state: &dyn DiskState, path: &Path) -> bool {
    path.ancestors().find_map(|at| state.find(at)).is_none_or(|node| state.listed_in_full(node))
}

/// Points each id of an app installed twice or more, in or one folder below an apps folder, to the copy macOS opens
/// among those copies, so the data they share is named after it.
fn to_carriers(ids: &mut HashMap<String, usize>, installed: &[InstalledApp], system: &SystemFacts) {
    let folders: Vec<_> = [KnownFolder::Applications, KnownFolder::UserApplications]
        .into_iter()
        .filter_map(|folder| system.locate(folder))
        .collect();
    let mut copies: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (position, app) in installed.iter().enumerate() {
        if folders.iter().any(|folder| is_bundle_in(&app.path, folder)) {
            copies.entry(app.bundle_id.folded()).or_default().push(position);
        }
    }
    let applications = system.locate(KnownFolder::Applications).unwrap_or_default();
    for copies in copies.into_values().filter(|copies| copies.len() > 1) {
        let apps: Vec<&InstalledApp> = copies.iter().filter_map(|&position| installed.get(position)).collect();
        let Some(&carrier) = carrier(&apps, &applications).and_then(|at| copies.get(at)) else { continue };
        let Some(app) = installed.get(carrier) else { continue };
        for id in iter::once(&app.bundle_id).chain(&app.helpers) {
            if let Some(position) = ids.get_mut(id.folded()).filter(|position| copies.contains(position)) {
                *position = carrier;
            }
        }
    }
}

/// `<folder>/<name>.app` or `<folder>/<sub>/<name>.app`, `<sub>` not itself a bundle.
pub(crate) fn is_bundle_in(path: &Path, folder: &Path) -> bool {
    let is_bundle = |path: &Path| path.extension().is_some_and(|extension| extension == "app");
    let Some(parent) = path.parent() else { return false };
    is_bundle(path) && (parent == folder || (parent.parent() == Some(folder) && !is_bundle(parent)))
}

/// Every id of `installed`, the app's own and its helpers', in lower case, with the app's position; an id two apps
/// share stays with the first.
pub(crate) fn ids(installed: &[InstalledApp]) -> HashMap<String, usize> {
    let mut ids = HashMap::new();
    for (position, app) in installed.iter().enumerate() {
        for id in iter::once(&app.bundle_id).chain(&app.helpers) {
            ids.entry(id.folded().to_owned()).or_insert(position);
        }
    }
    ids
}

/// The installed app `name` is named after (`BundleId::names`): the longest of the ids that name it, so a helper's
/// own folder goes to the helper's app.
pub(crate) fn named_after(installed: &[InstalledApp], ids: &HashMap<String, usize>, name: &str) -> Option<usize> {
    let lower = name.to_ascii_lowercase();
    let ends = lower.match_indices('.').map(|(at, _)| at).chain(iter::once(lower.len()));
    let mut ends: Vec<usize> = ends.collect();
    ends.reverse();
    ends.into_iter().find_map(|end| {
        let position = *ids.get(lower.get(..end)?)?;
        let app = installed.get(position)?;
        iter::once(&app.bundle_id).chain(&app.helpers).any(|id| id.names(name)).then_some(position)
    })
}

#[cfg(test)]
#[path = "attribution_tests.rs"]
mod tests;
