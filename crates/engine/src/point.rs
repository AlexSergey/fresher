//! The scan point: the totals of a scan over the whole scope, built from what the results hold at its end. Whatever
//! the ignore lists hide is in no entry and no total; only the volume's space still holds it. No text holds a path.

use std::cmp::Reverse;
use std::path::PathBuf;

use fresher_core::{
    ByteSize, CategoryText, Completeness, Finding, PointApp, PointCategory, PointFolder, PointModule, PointOutcome,
    PointRest, PointSize, PointVolume, ScanOutcome, ScanPoint, Sizes, Subject, TOP_APPS, TOP_FOLDERS, Timestamp,
};

use crate::engine::Shared;
use crate::error::lock_anyway;
use crate::point_home::{HomeParts, home_parts};
use crate::registry::Registry;
use crate::session::ScanPlan;
use crate::settings::Ignored;
use crate::storage::roots::expand_home;

/// The point of the scan of `plan` that just ended with `outcome`, read from the results before `ScanFinished`;
/// `None` when the scan did not get through (a `Stopped` scan kept no state), when its roots do not include the home
/// itself, or when no state was ever kept.
pub(crate) fn of_scan(shared: &Shared, plan: &ScanPlan, outcome: &ScanOutcome) -> Option<ScanPoint> {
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
    let (totals, committed, findings, ignored) = {
        let results = lock_anyway(&shared.results);
        let (totals, _) = results.totals_of(shared.registry.categories(), in_scope);
        (totals, results.committed()?, results.shown_of_apps(), results.ignored().clone())
    };
    let categories = categories(&shared.registry, totals);
    let modules = modules(&shared.registry, plan, &ignored, &categories);
    let parts = home_parts(&committed, &findings, &ignored, &home);
    let at = Timestamp::from_system_time(shared.ports.clock.now());
    Some(assemble(at, outcome, categories, modules, parts))
}

/// The point of the parts given: the largest apps and folders kept, the others summed in the rest.
pub(crate) fn assemble(
    at: Timestamp,
    outcome: PointOutcome,
    categories: Vec<PointCategory>,
    modules: Vec<PointModule>,
    parts: HomeParts,
) -> ScanPoint {
    let HomeParts { apps, folders, volume } = parts;
    let (apps, rest_of_apps) = top(apps, TOP_APPS, |app: &PointApp| app.size.bytes);
    let (folders, rest_of_folders) = top(folders, TOP_FOLDERS, |folder: &PointFolder| folder.size.bytes);
    ScanPoint {
        at,
        app_version: env!("CARGO_PKG_VERSION").to_owned(),
        outcome,
        volume: volume.map(|space| PointVolume { used: space.used, free: space.free, capacity: space.capacity }),
        categories,
        modules,
        apps,
        folders,
        rest: PointRest { apps: rest_of_apps, folders: rest_of_folders },
    }
}

/// Each category total, in the registry's order, labelled with the category's English name.
fn categories(registry: &Registry, totals: Vec<fresher_core::CategoryTotal>) -> Vec<PointCategory> {
    let dictionary = registry.dictionary();
    totals
        .into_iter()
        .filter_map(|total| {
            let descriptor = registry.categories().find(|descriptor| descriptor.id() == total.category)?;
            let name =
                dictionary.get(descriptor.text_key(CategoryText::Name).as_str()).unwrap_or(total.category.as_str());
            Some(PointCategory {
                id: total.category,
                revision: descriptor.revision(),
                name: plain(name),
                kind: descriptor.icon(),
                module: total.category.module(),
                size: point_size(total.sizes),
            })
        })
        .collect()
}

/// Every module the scan ran that the ignore lists do not hide, with the sum of its categories, zero too.
fn modules(registry: &Registry, plan: &ScanPlan, ignored: &Ignored, categories: &[PointCategory]) -> Vec<PointModule> {
    plan.modules
        .iter()
        .map(|planned| planned.module.descriptor())
        .filter(|descriptor| !ignored.hidden_modules.contains(&descriptor.id()))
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
