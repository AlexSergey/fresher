//! The scan point: the totals of a scan over the whole scope, built from what the results hold at its end. Whatever
//! the ignore lists hide is in no entry and no total; only the volume's space still holds it. No text holds a path.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use fresher_core::{
    BundleId, ByteSize, CategoryId, CategoryText, Completeness, Finding, ModuleId, PointApp, PointCategory, PointEmpty,
    PointFolder, PointModule, PointOutcome, PointRest, PointSize, PointVolume, ScanOutcome, ScanPoint, Sizes, Subject,
    SystemFacts, SystemVersion, TOP_APPS, TOP_FOLDERS, Timestamp,
};

use crate::engine::Shared;
use crate::error::lock_anyway;
use crate::fingerprint::{access_reason, fingerprint, path_reason, unjudged_reason};
use crate::point_home::{HomeParts, home_parts};
use crate::registry::Registry;
use crate::results::Results;
use crate::seen::Seen;
use crate::session::ScanPlan;
use crate::settings::Ignored;
use crate::storage::roots::expand_home;

/// The point of a scan, and where the data folders of its apps are.
pub(crate) struct BuiltPoint {
    pub(crate) point: ScanPoint,
    /// In memory only: the point itself holds no path.
    pub(crate) places: HashMap<BundleId, Vec<PathBuf>>,
    /// The ignore lists the point was made under.
    pub(crate) ignored: Ignored,
}

/// The point of the scan of `plan` that just ended with `outcome`, read from the results before `ScanFinished`;
/// `None` when the scan did not get through (a `Stopped` scan kept no state), when its roots do not include the home
/// itself, or when no state was ever kept.
pub(crate) fn of_scan(
    shared: &Shared,
    plan: &ScanPlan,
    system: &SystemFacts,
    seen: &Seen,
    outcome: &ScanOutcome,
) -> Option<BuiltPoint> {
    let outcome = match outcome {
        ScanOutcome::Completed => PointOutcome::Completed,
        ScanOutcome::Partial => PointOutcome::Partial,
        ScanOutcome::Stopped | ScanOutcome::Failed { .. } => return None,
    };
    let home = shared.home()?;
    let roots = expand_home(&plan.roots, Some(&home));
    if !roots.contains(&home) {
        return None;
    }
    // A root beside the home is in no entry; the places a scan walks outside its roots are of the default scope.
    let beside: Vec<&PathBuf> = roots.iter().filter(|root| !root.starts_with(&home)).collect();
    let in_scope = |finding: &Finding| match finding.finding().subject() {
        Subject::Path(path) => path.starts_with(&home) || !beside.iter().any(|root| path.starts_with(root)),
        Subject::External { .. } => true,
    };
    let (categories, committed, findings, ignored) = {
        let results = lock_anyway(&shared.results);
        let categories = categories(&shared.registry, plan, outcome, &results, seen, &home, in_scope);
        (categories, results.committed()?, results.shown_of_apps(), results.ignored().clone())
    };
    let modules = modules(&shared.registry, plan, &ignored, &categories.listed);
    let mut parts = home_parts(&committed, &findings, &ignored, &home);
    let places = std::mem::take(&mut parts.places);
    let at = Timestamp::from_system_time(shared.ports.clock.now());
    let macos = system.system_version().map_err(|_| tracing::info!("the macOS version was not read")).ok();
    Some(BuiltPoint { point: assemble(at, outcome, macos, categories, modules, parts), places, ignored })
}

/// The point of the parts given: the largest apps and folders kept, the others summed in the rest.
pub(crate) fn assemble(
    at: Timestamp,
    outcome: PointOutcome,
    macos: Option<SystemVersion>,
    categories: Categories,
    modules: Vec<PointModule>,
    parts: HomeParts,
) -> ScanPoint {
    let HomeParts { apps, folders, volume, places: _ } = parts;
    let (apps, rest_of_apps) = top(apps, TOP_APPS, |app: &PointApp| app.size.bytes);
    let (folders, rest_of_folders) = top(folders, TOP_FOLDERS, |folder: &PointFolder| folder.size.bytes);
    ScanPoint {
        at,
        app_version: env!("CARGO_PKG_VERSION").to_owned(),
        macos,
        outcome,
        volume: volume.map(|space| PointVolume { used: space.used, free: space.free, capacity: space.capacity }),
        categories: categories.listed,
        empty: categories.empty,
        modules,
        apps,
        folders,
        rest: PointRest { apps: rest_of_apps, folders: rest_of_folders },
    }
}

/// The categories of a point: those with something in them, and those that were looked for in full and hold nothing.
#[derive(Debug, Default)]
pub(crate) struct Categories {
    listed: Vec<PointCategory>,
    empty: Vec<PointEmpty>,
}

/// The categories of the scan of `plan`, in the registry's order: each labelled with its English name, with what is
/// offered of it and everything seen of it, of the findings `counts` keeps. One that is neither listed nor empty is
/// unknown: so is one the ignore lists hid when the scan began, whose left-outs were not taken, even if it was restored
/// since. A partial scan may have missed a folder, so it proves no category empty.
fn categories(
    registry: &Registry,
    plan: &ScanPlan,
    outcome: PointOutcome,
    results: &Results,
    seen: &Seen,
    home: &Path,
    counts: impl Fn(&Finding) -> bool,
) -> Categories {
    let (totals, _) = results.totals_of(registry.categories(), &counts);
    let totals: BTreeMap<CategoryId, Sizes> = totals.into_iter().map(|total| (total.category, total.sizes)).collect();
    let wholes = results.wholes(seen, &counts);
    let mut left_out = without_reasons(results, seen, home);
    let ran: BTreeSet<ModuleId> = plan.modules.iter().map(|planned| planned.module.descriptor().id()).collect();
    let dictionary = registry.dictionary();
    let mut categories = Categories::default();
    for descriptor in registry.categories() {
        let (id, revision) = (descriptor.id(), descriptor.revision());
        if plan.ignored.hides_category(id) || results.hides_category(id) {
            continue;
        }
        let whole = point_size(wholes.get(&id).copied().unwrap_or(Sizes::ZERO));
        let without = left_out.remove(&id).and_then(|reasons| fingerprint(&reasons));
        let offered = totals.get(&id).copied().map(point_size);
        if offered.is_some() || whole.bytes.bytes() > 0 || whole.partial {
            let name = dictionary.get(descriptor.text_key(CategoryText::Name).as_str()).unwrap_or(id.as_str());
            let nothing = PointSize { bytes: ByteSize::new(0), partial: results.is_limited(id) };
            categories.listed.push(PointCategory {
                id,
                revision,
                name: plain(name),
                kind: descriptor.icon(),
                module: id.module(),
                size: offered.unwrap_or(nothing),
                whole,
                without,
            });
        } else if outcome == PointOutcome::Completed
            && ran.contains(&id.module())
            && !results.is_unavailable(id)
            && without.is_none()
        {
            // A limited category, or one not seen in full, is never here: its whole is partial.
            categories.empty.push(PointEmpty { id, revision });
        }
    }
    categories
}

/// What each category is without: a reason per ignored path that takes a finding or a left-out out of it, one per
/// item its module could not judge, and one per place passed over for lack of access that may hold something of it.
fn without_reasons(results: &Results, seen: &Seen, home: &Path) -> BTreeMap<CategoryId, BTreeSet<String>> {
    let mut reasons: BTreeMap<CategoryId, BTreeSet<String>> = BTreeMap::new();
    for ignored in &results.ignored().paths {
        let reason = path_reason(ignored, home);
        let found = results.findings().iter().filter_map(|finding| match finding.finding().subject() {
            Subject::Path(path) => Some((finding.finding().category(), path)),
            Subject::External { .. } => None,
        });
        let left_out = seen.left_out.iter().map(|item| (item.category, &item.path));
        for (category, _) in found.chain(left_out).filter(|(_, path)| path.starts_with(ignored)) {
            reasons.entry(category).or_default().insert(reason.clone());
        }
    }
    for (&category, items) in &seen.not_judged {
        reasons.entry(category).or_default().extend(items.iter().map(|item| unjudged_reason(item, home)));
    }
    for (&category, places) in &seen.passed_over {
        reasons.entry(category).or_default().extend(places.iter().map(|place| access_reason(place, home)));
    }
    reasons
}

/// Every module the scan ran that the ignore lists hid neither when it began nor now, with the sum of its categories,
/// zero too.
fn modules(registry: &Registry, plan: &ScanPlan, ignored: &Ignored, categories: &[PointCategory]) -> Vec<PointModule> {
    plan.modules
        .iter()
        .map(|planned| planned.module.descriptor())
        .filter(|descriptor| {
            let hides = |lists: &Ignored| lists.hidden_modules.contains(&descriptor.id());
            !hides(&plan.ignored) && !hides(ignored)
        })
        .map(|descriptor| {
            let id = descriptor.id();
            let label = format!("{id}.enabled.label");
            let name = registry.dictionary().get(&label).unwrap_or(id.as_str());
            let size = categories.iter().filter(|category| category.module == id).fold(
                PointSize { bytes: ByteSize::new(0), partial: false },
                |sum, category| PointSize {
                    bytes: ByteSize::new(sum.bytes.bytes().saturating_add(category.size.bytes.bytes())),
                    partial: sum.partial || category.size.partial,
                },
            );
            PointModule { id, name: plain(name), group: descriptor.group(), size }
        })
        .collect()
}

/// The `count` largest of `entries`, largest first (a tie keeps the given order), and the bytes of the others.
fn top<T>(mut entries: Vec<T>, count: usize, bytes: impl Fn(&T) -> ByteSize) -> (Vec<T>, ByteSize) {
    entries.sort_by_key(|entry| Reverse(bytes(entry)));
    let rest = entries.split_off(count.min(entries.len()));
    let rest = rest.iter().fold(0_u64, |sum, entry| sum.saturating_add(bytes(entry).bytes()));
    (entries, ByteSize::new(rest))
}

/// The allocated bytes of `sizes`, partial when they are not completely known.
pub(crate) fn point_size(sizes: Sizes) -> PointSize {
    PointSize { bytes: sizes.allocated, partial: sizes.completeness != Completeness::Complete }
}

/// `name` with every `/` made a `-`: a point's text never looks like a path.
pub(crate) fn plain(name: &str) -> String {
    name.replace('/', "-")
}
