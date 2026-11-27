//! An app's footprint in a committed state: the children of each place of the table named after the app's bundle id
//! or a helper's, each kept (listed, never removed) when something else may need it or it is not known in full.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use fresher_core::{
    Access, BundleId, ChildOrder, Completeness, DiskState, FootprintKind, InstalledApp, KeptReason, KnownFolders,
    LaunchAgent, NodeId, NodeInfo, NodeKind, Sizes, TeamId, Timestamp, UninstallChoice, carrier,
};

use super::places::{NameShape, PLACES, Place};
use crate::storage::attribution::{ids, named_after};

/// The most children asked of a folder at once.
const PAGE: u32 = 500;

/// One file or folder of an app's footprint, outside its bundle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Part {
    pub(crate) kind: FootprintKind,
    pub(crate) node: NodeId,
    pub(crate) path: PathBuf,
    pub(crate) sizes: Sizes,
    pub(crate) modified: Option<Timestamp>,
    /// Why it is never removed; `None` when it goes with the choices its kind goes with.
    pub(crate) kept: Option<KeptReason>,
    /// Whether only the other copies of the app share it: it never goes with `KeepData`, and with `Everything` only
    /// from the copy macOS opens while every other copy goes too.
    pub(crate) copies_share: bool,
    /// Whether it is another copy's, named from the copy macOS opens (a launch agent whose program is inside that
    /// copy's bundle): it goes with that copy's bundle, and the row of the copy macOS opens never counts it.
    pub(crate) of_copy: bool,
}

impl Part {
    /// Whether it goes with `choice`.
    pub(crate) fn goes_with(&self, choice: UninstallChoice) -> bool {
        let shared = self.copies_share && choice == UninstallChoice::KeepData;
        self.kept.is_none() && self.kind.goes_with(choice) && !shared
    }
}

/// What the footprint is read with besides the state.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FootprintCx<'a> {
    /// The access to other apps' data: a container is kept unless it allows.
    pub(crate) other_apps_data: Access,
    /// The paths the user ignores.
    pub(crate) ignored: &'a [PathBuf],
    /// Whether the installed list holds every installed app; when it does not, another app may use any part, and
    /// every part is kept.
    pub(crate) complete: bool,
    /// The copies of each bundle id the list holds more than once.
    pub(crate) twins: &'a [Twin],
    /// The user's launch agents that name their program: one that runs from inside an app's bundle is that app's.
    pub(crate) launch_agents: &'a [LaunchAgent],
}

/// The listed copies of one bundle id, two or more, and the one macOS opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Twin {
    /// The copies' positions in the installed list, in its order.
    pub(crate) copies: Vec<usize>,
    /// The position of the copy macOS opens: the one that may take the data the copies share.
    pub(crate) carrier: usize,
    /// Whether every copy but the carrier is offered now; while one is not, the shared data stays on the carrier too.
    pub(crate) offered: bool,
}

/// The twins among `listed`, positions in `installed`: each bundle id listed at two paths or more, with its carrier
/// (`applications` is the system's apps folder), and whether every other copy is `offered` now.
pub(crate) fn twins(
    installed: &[InstalledApp],
    listed: &[usize],
    applications: &Path,
    offered: impl Fn(usize) -> bool,
) -> Vec<Twin> {
    let mut groups: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for &at in listed {
        if let Some(app) = installed.get(at) {
            groups.entry(app.bundle_id.folded()).or_default().push(at);
        }
    }
    groups
        .into_values()
        .filter(|copies| copies.len() > 1)
        .filter_map(|copies| {
            let apps: Vec<&InstalledApp> = copies.iter().filter_map(|&at| installed.get(at)).collect();
            let carrier = *copies.get(carrier(&apps, applications)?)?;
            let offered = copies.iter().filter(|&&at| at != carrier).all(|&at| offered(at));
            Some(Twin { copies, carrier, offered })
        })
        .collect()
}

/// The twin `app`, a position in the installed list, is a copy of; `None` for an app listed once.
pub(crate) fn twin_of(twins: &[Twin], app: usize) -> Option<&Twin> {
    twins.iter().find(|twin| twin.copies.contains(&app))
}

/// How a child names the app.
#[derive(Clone, Copy, Debug)]
enum Naming<'a> {
    /// By `id`, the longest id of the installed apps that names it.
    Id(&'a BundleId),
    /// A group container that starts with the app's own team id.
    OwnTeam,
    /// A launch agent whose program is inside the app's own bundle.
    Program,
    /// A launch agent whose program is inside another copy's bundle, named from the copy macOS opens: it goes with
    /// that copy's bundle, which the carrier's `Everything` takes only while every other copy is offered.
    CopyProgram,
}

/// The parts of `installed[app]` in `state`, in the table's order, then by path. Nothing for an index past the list.
pub(crate) fn footprint(
    state: &dyn DiskState,
    system: &dyn KnownFolders,
    installed: &[InstalledApp],
    app: usize,
    cx: &FootprintCx<'_>,
) -> Vec<Part> {
    if app >= installed.len() {
        return Vec::new();
    }
    let ids = ids(installed);
    let mut parts = Vec::new();
    for place in PLACES {
        let Some(folder) = system.locate(place.folder) else { continue };
        let folder = place.under.iter().fold(folder, |path, name| path.join(name));
        let Some(node) = state.find(&folder) else { continue };
        let mut found: Vec<Part> = children(state, node)
            .into_iter()
            .filter_map(|child| {
                let naming = match runs_from(place, state, &child, installed, cx) {
                    Some(bundle) if bundle == installed.get(app)?.path => Naming::Program,
                    Some(bundle) if is_carrier_of(installed, app, bundle, cx) => Naming::CopyProgram,
                    Some(_) => return None,
                    None => naming(place, &child.name, installed, &ids, app)?,
                };
                let path = state.path(child.id)?;
                let kept = kept(place.kind, naming, &child, &path, installed, app, cx);
                Some(Part {
                    kind: place.kind,
                    node: child.id,
                    path,
                    sizes: child.sizes,
                    modified: child.modified,
                    kept,
                    copies_share: copies_share(naming, installed, app, cx),
                    of_copy: matches!(naming, Naming::CopyProgram),
                })
            })
            .collect();
        found.sort_by(|a, b| a.path.cmp(&b.path));
        parts.extend(found);
    }
    parts
}

/// Every child of `node`, page by page.
fn children(state: &dyn DiskState, node: NodeId) -> Vec<NodeInfo> {
    let mut all = Vec::new();
    loop {
        let offset = u32::try_from(all.len()).unwrap_or(u32::MAX);
        let Some(page) = state.children(node, ChildOrder::ByName, offset, PAGE) else { break };
        let done = page.nodes.is_empty() || offset.saturating_add(PAGE) >= page.total;
        all.extend(page.nodes);
        if done {
            break;
        }
    }
    all
}

/// The bundle of `installed` that the launch agent `node`, a child of `place`, runs its program from: the innermost
/// one whose path is a prefix of the program's. `None` for a child of another place, a file that is no launch agent
/// naming its program, or a program inside no installed app's bundle.
fn runs_from<'a>(
    place: &Place,
    state: &dyn DiskState,
    node: &NodeInfo,
    installed: &'a [InstalledApp],
    cx: &FootprintCx<'_>,
) -> Option<&'a Path> {
    if place.kind != FootprintKind::LaunchAgents || cx.launch_agents.is_empty() {
        return None;
    }
    let path = state.path(node.id)?;
    let agent = cx.launch_agents.iter().find(|agent| agent.plist == path)?;
    installed
        .iter()
        .map(|app| app.path.as_path())
        .filter(|bundle| agent.program != *bundle && agent.program.starts_with(bundle))
        .max_by_key(|bundle| bundle.components().count())
}

/// Whether `installed[app]` is the copy macOS opens of a twin one of whose other copies is the bundle at `bundle`.
fn is_carrier_of(installed: &[InstalledApp], app: usize, bundle: &Path, cx: &FootprintCx<'_>) -> bool {
    twin_of(cx.twins, app).is_some_and(|twin| {
        twin.carrier == app
            && twin.copies.iter().any(|&at| at != app && installed.get(at).is_some_and(|copy| copy.path == bundle))
    })
}

/// How `name`, a child of `place`, names `installed[app]`; `None` when it does not have the place's shape or names
/// another app or none.
fn naming<'a>(
    place: &Place,
    name: &str,
    installed: &'a [InstalledApp],
    ids: &HashMap<String, usize>,
    app: usize,
) -> Option<Naming<'a>> {
    let owner = installed.get(app)?;
    let exact = |stem: &str| by_id(installed, ids, app, stem).filter(|id| id.folded().eq_ignore_ascii_case(stem));
    match place.name {
        NameShape::Id => exact(name).map(Naming::Id),
        NameShape::IdWithSuffix(suffix) => exact(strip_suffix(name, suffix)?).map(Naming::Id),
        NameShape::IdDotted(suffix) => by_id(installed, ids, app, strip_suffix(name, suffix)?).map(Naming::Id),
        NameShape::IdThenHost(suffix) => {
            let (stem, host) = strip_suffix(name, suffix)?.rsplit_once('.')?;
            if !is_host_id(host) {
                return None;
            }
            exact(stem).map(Naming::Id)
        }
        NameShape::TeamPrefixed => {
            let (prefix, rest) = name.split_once('.')?;
            if rest.is_empty() {
                return None;
            }
            if owner.team_id.as_ref().is_some_and(|team| team.as_str() == prefix) {
                return Some(Naming::OwnTeam);
            }
            // Another prefix (`group.`, another team's) after which the app's id comes: shown, always kept.
            by_id(installed, ids, app, rest).map(Naming::Id)
        }
    }
}

/// The longest id of the installed apps that names `stem`, when it is one of `installed[app]`'s own or its helpers'.
fn by_id<'a>(
    installed: &'a [InstalledApp],
    ids: &HashMap<String, usize>,
    app: usize,
    stem: &str,
) -> Option<&'a BundleId> {
    let first = installed.get(named_after(installed, ids, stem)?)?;
    let id = std::iter::once(&first.bundle_id)
        .chain(&first.helpers)
        .filter(|id| id.names(stem))
        .max_by_key(|id| id.folded().len())?;
    installed.get(app)?.owns(id).then_some(id)
}

/// Whether `host` is a Mac's host id: a UUID, `8-4-4-4-12` hex digits, or the 12 hex digits of the older form.
fn is_host_id(host: &str) -> bool {
    let groups: Vec<&str> = host.split('-').collect();
    let lengths: Vec<usize> = groups.iter().map(|group| group.len()).collect();
    let hex = groups.iter().all(|group| group.bytes().all(|byte| byte.is_ascii_hexdigit()));
    hex && (lengths == [8, 4, 4, 4, 12] || lengths == [12])
}

/// `name` without `suffix` (case ignored), when something is left.
fn strip_suffix<'a>(name: &'a str, suffix: &str) -> Option<&'a str> {
    let at = name.len().checked_sub(suffix.len()).filter(|&at| at > 0)?;
    let (stem, tail) = (name.get(..at)?, name.get(at..)?);
    tail.eq_ignore_ascii_case(suffix).then_some(stem)
}

/// Whether a part `naming` the app is one the other listed copies of `installed[app]` share: named by an id one of
/// them owns, or an own-team group container of the same team.
fn copies_share(naming: Naming<'_>, installed: &[InstalledApp], app: usize, cx: &FootprintCx<'_>) -> bool {
    let Some(owner) = installed.get(app) else { return false };
    let Some(twin) = twin_of(cx.twins, app) else { return false };
    let mut copies = installed
        .iter()
        .enumerate()
        .filter(|&(at, other)| at != app && other.path != owner.path && twin.copies.contains(&at));
    match (naming, &owner.team_id) {
        (Naming::Id(id), _) => copies.any(|(_, other)| other.owns(id)),
        (Naming::OwnTeam, Some(team)) => copies.any(|(_, other)| same_team(other.team_id.as_ref(), team)),
        (Naming::OwnTeam, None) | (Naming::Program, _) => false,
        (Naming::CopyProgram, _) => true,
    }
}

/// Why the part `node` at `path` stays, in the order the reasons are told.
fn kept(
    kind: FootprintKind,
    naming: Naming<'_>,
    node: &NodeInfo,
    path: &Path,
    installed: &[InstalledApp],
    app: usize,
    cx: &FootprintCx<'_>,
) -> Option<KeptReason> {
    let owner = installed.get(app)?;
    let twin = twin_of(cx.twins, app);
    let is_copy = move |at: usize| twin.is_some_and(|twin| twin.copies.contains(&at));
    // Another app: an installed one that is not a listed copy of this one.
    let strangers = || {
        installed.iter().enumerate().filter(move |&(at, other)| at != app && other.path != owner.path && !is_copy(at))
    };
    // A helper's id outside the app's own (a framework's updater) may name other apps' files too.
    let foreign = |id: &BundleId| *id != owner.bundle_id && !owner.bundle_id.names(id.as_str());
    let shared = !cx.complete
        || match naming {
            Naming::Id(id) => foreign(id) || strangers().any(|(_, other)| other.owns(id)),
            Naming::OwnTeam | Naming::Program | Naming::CopyProgram => false,
        };
    let team_shared = kind == FootprintKind::GroupContainer
        && match (naming, &owner.team_id) {
            (Naming::OwnTeam, Some(team)) => strangers().any(|(_, other)| same_team(other.team_id.as_ref(), team)),
            _ => true,
        };
    // The carrier takes the shared data only when every other copy goes with it.
    let with_copy =
        copies_share(naming, installed, app, cx) && !twin.is_some_and(|twin| twin.carrier == app && twin.offered);
    let guarded = matches!(kind, FootprintKind::Container | FootprintKind::GroupContainer);
    let reasons = [
        (shared, KeptReason::Shared),
        (team_shared, KeptReason::TeamShared),
        (node.kind == NodeKind::Link, KeptReason::Link),
        (guarded && !cx.other_apps_data.allows(), KeptReason::NeedsPermission),
        (node.not_scanned.is_some() || node.sizes.completeness != Completeness::Complete, KeptReason::NotScanned),
        (cx.ignored.iter().any(|ignored| ignored.starts_with(path) || path.starts_with(ignored)), KeptReason::Ignored),
        (with_copy, KeptReason::SharedWithCopy),
    ];
    reasons.into_iter().find_map(|(holds, reason)| holds.then_some(reason))
}

fn same_team(other: Option<&TeamId>, team: &TeamId) -> bool {
    other == Some(team)
}

#[cfg(test)]
#[path = "footprint_tests.rs"]
mod tests;
