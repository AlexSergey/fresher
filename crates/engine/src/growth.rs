//! The growth of the last scan: worked out once at its end, against an earlier scan of the history, and kept in memory
//! with its result. What a cleanup, a put back or the ignore lists touch is dropped until the next scan: a number that
//! may no longer be true is not told.

use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use fresher_core::growth::{self, CategoryGrowth, Grew, GrownItem, GrownKind, GrownSince, Growth, GrowthRules};
use fresher_core::{BundleId, ByteSize, CategoryDescriptor, CategoryId, Finding, Subject, Timestamp};

use crate::apps;
use crate::cleanup::{CleanedSums, cleaned_since, removal_parts};
use crate::engine::Shared;
use crate::error::lock_anyway;
use crate::point::BuiltPoint;
use crate::seen::Seen;
use crate::settings::Ignored;

/// The growth of the last scan, kept in memory with its result.
#[derive(Clone)]
pub(crate) struct KeptGrowth {
    grew: Grew,
    /// Where the data folders of each app that grew are.
    places: HashMap<BundleId, Vec<PathBuf>>,
    /// The apps that grew and have a row on Apps.
    rows: HashSet<BundleId>,
    home: PathBuf,
    /// What the scan left out of the categories that grew: their growth counts it too.
    left_out: Vec<(CategoryId, PathBuf)>,
    cleaned: CleanedSums,
    /// The ignore lists all of this was made under.
    ignored: Ignored,
}

/// Compares the point of the scan that just ended with the history, and sums what the user cleaned since the point it
/// was compared with; `None` without one. `seen` is what the same scan left out. Reads files: no lock may be held.
pub(crate) fn at_end(shared: &Shared, built: &BuiltPoint, seen: &Seen) -> Option<KeptGrowth> {
    let now = &built.point;
    let past = shared
        .ports
        .points
        .past()
        .inspect_err(|error| tracing::warn!(%error, "the earlier scans could not be read; no growth is told"))
        .ok()?;
    let rules = GrowthRules::DEFAULT;
    let (then, between) = rules.reference(now.at, &past)?;
    let by_status: BTreeSet<CategoryId> =
        shared.registry.categories().filter(|category| category.by_status()).map(CategoryDescriptor::id).collect();
    let mut grew = growth::compare(now, then, between, &rules, |category| by_status.contains(&category));
    // What later touches the app's data is known by its places: with none known, its growth could not be dropped.
    grew.apps.retain(|app| built.places.contains_key(&app.id));
    let places =
        grew.apps.iter().filter_map(|app| Some((app.id.clone(), built.places.get(&app.id)?.clone()))).collect();
    let committed = lock_anyway(&shared.results).committed()?;
    let rows = apps::with_a_row(shared, &committed, grew.apps.iter().map(|app| &app.id));
    let told = |category: CategoryId| grew.categories.iter().any(|(grown, _)| *grown == category);
    let left_out = seen.left_out.iter().filter(|item| told(item.category));
    let left_out = left_out.map(|item| (item.category, item.path.clone())).collect();
    let cleaned =
        shared.cleanup.as_ref().map(|ports| cleaned_since(ports, then.at, now.at, &built.ignored)).unwrap_or_default();
    let home = shared.home()?;
    Some(KeptGrowth { grew, places, rows, home, left_out, cleaned, ignored: built.ignored.clone() })
}

/// What the user cleaned since the scan the kept growth was compared with, read from the journal again; `None` without
/// a growth. Reads a file: the results' lock must not be held.
pub(crate) fn cleaned_again(shared: &Shared) -> Option<CleanedSums> {
    let ports = shared.cleanup.as_ref()?;
    let (since, ignored) = {
        let results = lock_anyway(&shared.results);
        (results.growth()?.since(), results.ignored().clone())
    };
    let now = Timestamp::from_system_time(shared.ports.clock.now());
    Some(cleaned_since(ports, since, now, &ignored))
}

impl KeptGrowth {
    /// When the earlier scan ended.
    pub(crate) const fn since(&self) -> Timestamp {
        self.grew.since
    }

    /// Keeps `cleaned`, read again, less the categories ignored while it was read.
    pub(crate) fn set_cleaned(&mut self, cleaned: CleanedSums) {
        self.cleaned = cleaned;
        self.cleaned.leave_out(&self.ignored);
    }

    /// Drops what is about `categories`, or whose place holds or lies in one of `paths`.
    pub(crate) fn forget(&mut self, paths: &[PathBuf], categories: &BTreeSet<CategoryId>) {
        self.drop_touched(&Touched::of(paths), categories);
    }

    /// Drops the growth of `apps`.
    pub(crate) fn forget_apps(&mut self, apps: &[BundleId]) {
        self.grew.apps.retain(|app| !apps.contains(&app.id));
    }

    /// The disk changed at `paths`: drops what is about `categories` or about one of `findings` at, above or below a
    /// path, and what [`Self::forget`] drops.
    pub(crate) fn touch(&mut self, paths: &[PathBuf], mut categories: BTreeSet<CategoryId>, findings: &[Finding]) {
        let touched = Touched::of(paths);
        categories.extend(findings.iter().filter(|finding| touched.meets_finding(finding)).map(category));
        self.drop_touched(&touched, &categories);
    }

    /// The ignore lists are `ignored` now: drops what is about the `findings` they hide and the lists before did not,
    /// about a path they add, and about every category they hide. What they restore does not come back.
    pub(crate) fn follow(&mut self, ignored: &Ignored, findings: &[Finding]) {
        if self.ignored == *ignored {
            return;
        }
        let mut paths: Vec<PathBuf> =
            ignored.paths.iter().filter(|path| !self.ignored.paths.contains(path)).cloned().collect();
        let added = Touched::of(&paths);
        let mut categories: BTreeSet<CategoryId> = findings
            .iter()
            .filter(|finding| added.meets_finding(finding))
            .map(category)
            .chain(self.grew.categories.iter().map(|&(id, _)| id).filter(|&id| ignored.hides_category(id)))
            .collect();
        for finding in findings.iter().filter(|finding| ignored.hides(finding) && !self.ignored.hides(finding)) {
            categories.insert(category(finding));
            paths.extend(path(finding).map(Path::to_path_buf));
        }
        self.forget(&paths, &categories);
        self.cleaned.leave_out(ignored);
        self.ignored.clone_from(ignored);
    }

    /// What the interface gets, the categories in `order`; `None` when nothing grew and nothing was cleaned.
    pub(crate) fn view(&self, order: impl Iterator<Item = CategoryId>) -> Option<Growth> {
        let apps = self.grew.apps.iter().map(|app| GrownItem {
            kind: GrownKind::App,
            name: app.name.clone(),
            by: app.by,
            listed: self.rows.contains(&app.id),
        });
        let folders = self.grew.folders.iter().map(|folder| GrownItem {
            kind: GrownKind::Folder,
            name: folder.name.clone(),
            by: folder.by,
            listed: false,
        });
        let mut grown: Vec<GrownItem> = apps.chain(folders).collect();
        grown.sort_by(|a, b| (Reverse(a.by), &a.name).cmp(&(Reverse(b.by), &b.name)));
        let rest = grown.split_off(GrowthRules::DEFAULT.listed.min(grown.len()));
        let categories: Vec<CategoryGrowth> = order
            .map(|category| {
                let by = self.grew.categories.iter().find(|(id, _)| *id == category).map(|&(_, by)| by);
                let cleaned = self.cleaned.categories.get(category.as_str()).copied();
                CategoryGrowth { category, by: by.unwrap_or_default(), cleaned: cleaned.unwrap_or_default() }
            })
            .filter(|category| category.by != ByteSize::ZERO || category.cleaned != ByteSize::ZERO)
            .collect();
        if grown.is_empty() && categories.is_empty() && self.cleaned.total == ByteSize::ZERO {
            return None;
        }
        Some(Growth {
            since: self.grew.since,
            macos: self.grew.macos.map(|version| version.to_string()),
            largest: grown,
            more: u32::try_from(rest.len()).unwrap_or(u32::MAX),
            categories,
            cleaned: self.cleaned.total,
        })
    }

    /// How much the data of the app `id` grew.
    pub(crate) fn of_app(&self, id: &BundleId) -> Option<GrownSince> {
        let app = self.grew.apps.iter().find(|app| app.id == *id)?;
        Some(GrownSince { by: app.by, since: self.grew.since })
    }

    fn drop_touched(&mut self, touched: &Touched<'_>, categories: &BTreeSet<CategoryId>) {
        let Self { grew, places, home, left_out, .. } = self;
        grew.apps.retain(|app| {
            places.get(&app.id).is_some_and(|folders| !folders.iter().any(|folder| touched.meets(folder)))
        });
        grew.folders.retain(|folder| !touched.meets(&home.join(&folder.name)));
        let partly: BTreeSet<CategoryId> =
            left_out.iter().filter(|(_, path)| touched.meets(path)).map(|&(category, _)| category).collect();
        grew.categories.retain(|(id, _)| !categories.contains(id) && !partly.contains(id));
    }
}

/// Some paths, asked about many others: whether one of them holds, is or lies in another path.
struct Touched<'a> {
    at: HashSet<&'a Path>,
    /// The paths and every folder above them.
    above: HashSet<&'a Path>,
}

impl<'a> Touched<'a> {
    fn of(paths: &'a [PathBuf]) -> Self {
        let at = paths.iter().map(PathBuf::as_path).collect();
        Self { at, above: paths.iter().flat_map(|path| path.ancestors()).collect() }
    }

    fn meets(&self, path: &Path) -> bool {
        self.above.contains(path) || path.ancestors().any(|above| self.at.contains(above))
    }

    fn meets_finding(&self, finding: &Finding) -> bool {
        let parts = removal_parts(finding.finding().removal()).iter().map(PathBuf::as_path);
        path(finding).into_iter().chain(parts).any(|path| self.meets(path))
    }
}

fn category(finding: &Finding) -> CategoryId {
    finding.finding().category()
}

fn path(finding: &Finding) -> Option<&Path> {
    match finding.finding().subject() {
        Subject::Path(path) => Some(path),
        Subject::External { .. } => None,
    }
}

#[cfg(test)]
#[path = "growth_tests.rs"]
mod tests;
