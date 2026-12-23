//! Which installed apps the Apps list holds, which of them may be uninstalled, and what each row says.

use std::cmp::{Ordering, Reverse};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use fresher_core::growth::GrownSince;
use fresher_core::{
    AppId, AppOffer, AppSummary, AppsQuery, BundleFacts, ByteSize, Completeness, DiskState, FootprintKind, HighLevel,
    InstalledApp, InstalledBy, KeptReason, KnownFolder, KnownFolders, LastUse, NotOffered, OtherCopy, PartSizes,
    Protection, RunningApp, Sizes, StateId, SystemError, Text, Timestamp, compare_versions,
};

use super::footprint::{FootprintCx, Part, footprint, twin_of};
use crate::cleanup::InPart;
use crate::growth::KeptGrowth;
use crate::results::add;
use crate::storage::attribution::is_bundle_in;

/// An app is "not used" in its sentence once its last use is older than this.
const UNUSED_AFTER: u64 = 30 * DAY;
const DAY: u64 = 24 * 60 * 60;

/// The prefix of Apple's own bundle ids: never listed.
const APPLE: &str = "com.apple.";

/// Fresher's own bundle id, the `identifier` of the app's configuration (its development build's and its helpers'
/// start with it and a dot): never listed, whatever the cleaner's protection says.
pub const OWN: &str = "app.getfresher.fresher";

/// The kinds whose newest change tells a use of the app: it writes them while it runs.
const USED_BY: [FootprintKind; 4] =
    [FootprintKind::Caches, FootprintKind::SavedState, FootprintKind::Settings, FootprintKind::Support];

/// What a listing reads.
#[derive(Clone, Copy)]
pub(crate) struct Listing<'a> {
    pub(crate) state: &'a dyn DiskState,
    pub(crate) folders: &'a dyn KnownFolders,
    pub(crate) installed: &'a [InstalledApp],
    /// The cleaner's protection: an app whose bundle it refuses is not listed.
    pub(crate) protection: &'a Protection,
    /// The paths a cleanup removed since the state was kept: an app whose bundle went is not listed, a part that went
    /// is no part.
    pub(crate) gone: &'a [PathBuf],
    /// The paths a cleanup removed in part since the state was kept: what is left of a part there was not measured.
    pub(crate) in_part: &'a InPart,
    /// The bundles' facts, by the app's position in `installed`.
    pub(crate) facts: &'a [Option<Result<BundleFacts, SystemError>>],
    /// The apps running now; `None` when they could not be listed: then every app counts as open.
    pub(crate) running: Option<&'a [RunningApp]>,
    pub(crate) cx: FootprintCx<'a>,
    /// What grew since an earlier scan, when that could be told.
    pub(crate) growth: Option<&'a KeptGrowth>,
}

/// One app of the list, before it is told.
#[derive(Clone, Debug)]
pub(crate) struct Listed {
    /// Its position in the installed list: its `AppId`'s index.
    pub(crate) index: usize,
    pub(crate) offer: AppOffer,
    /// The bundle's sizes; unknown when it was not measured.
    pub(crate) bundle: Sizes,
    pub(crate) parts: Vec<Part>,
    pub(crate) last_used: Option<Timestamp>,
    pub(crate) installed_by: Option<InstalledBy>,
    /// How it compares with the copy macOS opens, when it is another copy of that app.
    pub(crate) other_copy: Option<OtherCopy>,
    /// The position of the copy macOS opens, when this is another copy of that app.
    pub(crate) carrier: Option<usize>,
    /// How many copies of the app are listed: 1 for an app listed once.
    pub(crate) copy_count: usize,
    /// The other copies' bundles, in the installed list's order, when this is the copy macOS opens and every other
    /// copy is offered now: they go with its `Everything`, and its row never counts them.
    pub(crate) copies: Vec<CopyBundle>,
    /// What was removed in part, with the allocated size it had before: its sizes here count nothing.
    pub(crate) cut: Vec<(PathBuf, ByteSize)>,
    /// How much its data grew; `None` for another copy: the row of the copy macOS opens tells it.
    pub(crate) grew: Option<GrownSince>,
}

/// Another copy's bundle, as the copy macOS opens takes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CopyBundle {
    /// Its position in the installed list.
    pub(crate) index: usize,
    pub(crate) path: PathBuf,
    pub(crate) sizes: Sizes,
}

/// Whether `app` is listed at all: not Apple's nor Fresher's own, not under the system's apps folder, directly in an
/// apps folder or one folder below, not refused by the cleaner's protection, and not at or below a path a cleanup
/// removed since the state was kept (`gone`: an app uninstalled leaves the list at once).
pub(crate) fn is_listed(
    app: &InstalledApp,
    folders: &dyn KnownFolders,
    protection: &Protection,
    gone: &[PathBuf],
) -> bool {
    let apple = app.bundle_id.folded().starts_with(APPLE);
    let own = std::iter::once(&app.bundle_id).chain(&app.helpers).any(|id| {
        let id = id.folded();
        id == OWN || id.strip_prefix(OWN).is_some_and(|rest| rest.starts_with('.'))
    });
    let system = folders.locate(KnownFolder::SystemApplications).is_some_and(|folder| app.path.starts_with(folder));
    let in_apps_folder = [KnownFolder::Applications, KnownFolder::UserApplications]
        .into_iter()
        .filter_map(|folder| folders.locate(folder))
        .any(|folder| is_bundle_in(&app.path, &folder));
    let went = gone.iter().any(|path| app.path.starts_with(path));
    !apple && !own && !system && in_apps_folder && !went && protection.check(&app.path).is_ok()
}

/// The listed apps of `listing`, in the installed list's order, each with its offer: the design's rows 2 to 8.
pub(crate) fn rows(listing: &Listing<'_>) -> Vec<Listed> {
    listing
        .installed
        .iter()
        .enumerate()
        .filter(|(_, app)| is_listed(app, listing.folders, listing.protection, listing.gone))
        .map(|(index, app)| row(listing, index, app))
        .collect()
}

/// The row of `app`, at `index` in the installed list: its footprint, its offer (rows 4 to 8) and its last use.
/// What a cleanup removed in part since the state was kept counts no size: the one known is from before.
pub(crate) fn row(listing: &Listing<'_>, index: usize, app: &InstalledApp) -> Listed {
    let mut parts = footprint(listing.state, listing.folders, listing.installed, index, &listing.cx);
    parts.retain(|part| !listing.gone.iter().any(|path| part.path.starts_with(path)));
    let mut cut = Vec::new();
    let mut left = |path: &Path, sizes: Sizes| {
        if !listing.in_part.holds_in_state(path) {
            return sizes;
        }
        cut.push((path.to_path_buf(), sizes.allocated));
        // What is left was not measured: too small, never too large; what never was measured stays unknown.
        Sizes { completeness: sizes.completeness.max(Completeness::Partial), ..Sizes::ZERO }
    };
    for part in &mut parts {
        part.sizes = left(&part.path, part.sizes);
    }
    let facts = facts_of(listing.facts, index);
    let bundle = left(&app.path, bundle_sizes(facts));
    let offer = offer(facts, listing.running, app);
    let used = parts.iter().filter(|part| USED_BY.contains(&part.kind)).filter_map(|part| part.modified);
    let last_used = facts.and_then(|facts| facts.last_used).into_iter().chain(used).max();
    let twin = twin_of(listing.cx.twins, index);
    let carrier = twin.map(|twin| twin.carrier).filter(|&carrier| carrier != index);
    let other_copy = carrier.and_then(|carrier| listing.installed.get(carrier)).map(|carrier| {
        match compare_versions(app.version.as_deref(), carrier.version.as_deref()) {
            Ordering::Less => OtherCopy::Older,
            Ordering::Equal | Ordering::Greater => OtherCopy::Other,
        }
    });
    let copies = twin_of(listing.cx.twins, index)
        .filter(|twin| twin.carrier == index && twin.offered)
        .map(|twin| {
            let others = twin.copies.iter().filter(|&&at| at != index);
            let mut copy = |at: usize| {
                let copy = listing.installed.get(at)?;
                Some(CopyBundle {
                    index: at,
                    path: copy.path.clone(),
                    sizes: left(&copy.path, bundle_sizes(facts_of(listing.facts, at))),
                })
            };
            others.filter_map(|&at| copy(at)).collect()
        })
        .unwrap_or_default();
    Listed {
        index,
        offer,
        bundle,
        parts,
        last_used,
        installed_by: facts.and_then(|facts| facts.installed_by.clone()),
        other_copy,
        carrier,
        copy_count: twin.map_or(1, |twin| twin.copies.len()),
        copies,
        cut,
        grew: listing.growth.filter(|_| carrier.is_none()).and_then(|growth| growth.of_app(&app.bundle_id)),
    }
}

/// The facts of the bundle at `index`, when they were read.
fn facts_of(facts: &[Option<Result<BundleFacts, SystemError>>], index: usize) -> Option<&BundleFacts> {
    facts.get(index).and_then(Option::as_ref).and_then(|facts| facts.as_ref().ok())
}

/// A bundle's sizes; unknown when it was not measured.
fn bundle_sizes(facts: Option<&BundleFacts>) -> Sizes {
    facts.map_or(Sizes { completeness: Completeness::Unknown, ..Sizes::ZERO }, |facts| facts.sizes)
}

/// Whether `app`, its bundle's facts `facts`, is offered with `running` running (`None`: every app counts as open).
fn offer(facts: Option<&BundleFacts>, running: Option<&[RunningApp]>, app: &InstalledApp) -> AppOffer {
    let open =
        running.is_none_or(|running| running.iter().any(|running| running.bundle_ids.iter().any(|id| app.owns(id))));
    match facts {
        None => AppOffer::not_offered(NotOffered::Unmeasured),
        Some(BundleFacts { installed_by: Some(installed), .. }) => AppOffer::installed_by(installed.manager()),
        Some(facts) => match NotOffered::of(facts.removability()) {
            Some(reason) => AppOffer::not_offered(reason),
            None if open => AppOffer::not_offered(NotOffered::Open),
            None => AppOffer::Offered,
        },
    }
}

/// Whether the app at `index` of `installed` is offered now, as its row says: what the twins' carrier is judged with
/// before any footprint is read.
pub(crate) fn is_offered(
    installed: &[InstalledApp],
    facts: &[Option<Result<BundleFacts, SystemError>>],
    running: Option<&[RunningApp]>,
    index: usize,
) -> bool {
    installed.get(index).is_some_and(|app| offer(facts_of(facts, index), running, app) == AppOffer::Offered)
}

/// The row of `listed`, an app of `state`, as the list shows it at `now`. Its sizes and parts are those `high` offers:
/// while High is withheld, no part of a High kind and none of its bytes. Another copy of an app counts none of the
/// data it shares with the copy macOS opens: that copy's row counts it. The copy macOS opens counts none of another
/// copy's own parts (its launch agent), as it counts none of its bundle: that copy's row counts them.
pub(crate) fn summary(
    listed: &Listed,
    app: &InstalledApp,
    state: StateId,
    now: Timestamp,
    high: HighLevel,
) -> AppSummary {
    let shown = listed
        .parts
        .iter()
        .filter(|part| high.offers(part.kind.danger()))
        .filter(|part| listed.other_copy.is_none() || part.kept != Some(KeptReason::SharedWithCopy))
        .filter(|part| !part.of_copy);
    let sizes = shown.clone().fold(listed.bundle, |total, part| add(total, part.sizes));
    let last_use = match listed.last_used {
        Some(since) if now.secs().saturating_sub(since.secs()) > UNUSED_AFTER => LastUse::Unused { since },
        Some(_) => LastUse::Used,
        None => LastUse::Unknown,
    };
    let parts = by_kind(
        std::iter::once((FootprintKind::Bundle, listed.bundle)).chain(shown.map(|part| (part.kind, part.sizes))),
    );
    AppSummary {
        app: AppId::new(state, u32::try_from(listed.index).unwrap_or(u32::MAX)),
        name: app.name.clone(),
        version: app.version.clone(),
        sizes,
        parts,
        last_used: listed.last_used,
        summary: copy_summary(listed.other_copy, app).unwrap_or_else(|| last_use.summary(&app.name, sizes.allocated)),
        offer: listed.offer.clone(),
        copy_of: listed.carrier.map(|carrier| AppId::new(state, u32::try_from(carrier).unwrap_or(u32::MAX))),
        badge: badge(listed),
        grew: listed.grew,
    }
}

/// The mark of an app listed more than once: another copy's says whether it may be an old version, the opened copy's
/// how many copies are listed; `None` for an app listed once.
fn badge(listed: &Listed) -> Option<Text> {
    match listed.other_copy {
        Some(other) => Some(other.badge()),
        None if listed.copy_count > 1 => {
            Some(OtherCopy::copies_badge(u64::try_from(listed.copy_count).unwrap_or(u64::MAX)))
        }
        None => None,
    }
}

/// The sizes of `parts` summed by kind, each kind where it first comes.
pub(super) fn by_kind(parts: impl Iterator<Item = (FootprintKind, Sizes)>) -> Vec<PartSizes> {
    let mut kinds: Vec<PartSizes> = Vec::new();
    for (kind, sizes) in parts {
        match kinds.iter_mut().find(|part| part.kind == kind) {
            Some(part) => part.sizes = add(part.sizes, sizes),
            None => kinds.push(PartSizes { kind, sizes }),
        }
    }
    kinds
}

/// The sentence of another copy of an app, naming its version, else its build; `None` for the copy macOS opens, an
/// app listed once, or a copy with neither.
fn copy_summary(other_copy: Option<OtherCopy>, app: &InstalledApp) -> Option<Text> {
    let version = app.version.as_deref().or(app.build.as_deref())?;
    Some(other_copy?.summary(&app.name, version))
}

/// The rows `query` keeps, largest first, then by name: with a filter, only the apps whose last use is known and at
/// least its days old. The copies of one app the query keeps stay together where the largest of them stands: the copy
/// macOS opens first, then the others, largest first.
pub(crate) fn filtered(mut rows: Vec<AppSummary>, query: AppsQuery, now: Timestamp) -> Vec<AppSummary> {
    if let Some(unused) = query.unused() {
        let age = unused.days().saturating_mul(DAY);
        rows.retain(|row| row.last_used.is_some_and(|last| now.secs().saturating_sub(last.secs()) >= age));
    }
    rows.sort_by(|a, b| {
        (Reverse(a.sizes.allocated), &a.name, a.app).cmp(&(Reverse(b.sizes.allocated), &b.name, b.app))
    });
    let group = |row: &AppSummary| row.copy_of.unwrap_or(row.app);
    let mut first: HashMap<AppId, usize> = HashMap::new();
    for (at, row) in rows.iter().enumerate() {
        first.entry(group(row)).or_insert(at);
    }
    let mut ranked: Vec<((usize, bool, usize), AppSummary)> = rows
        .into_iter()
        .enumerate()
        .map(|(at, row)| ((first.get(&group(&row)).copied().unwrap_or(at), row.copy_of.is_some(), at), row))
        .collect();
    ranked.sort_by_key(|(rank, _)| *rank);
    ranked.into_iter().map(|(_, row)| row).collect()
}

#[cfg(test)]
#[path = "list_tests.rs"]
mod tests;
