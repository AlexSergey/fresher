//! What only the scan point needs of a running scan: each left-out with its path, since the ignore lists may change
//! before the point is made, and what could not be judged or was not entered. Gone with the scan, never written.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use fresher_core::{
    CategoryDescriptor, CategoryId, Interest, KnownFolder, LeftOutItem, Pattern, PlaceSeen, Sizes, SystemFacts,
};

use crate::session::ScanPlan;

/// What the modules of one scan told beside their findings.
#[derive(Debug, Default)]
pub(crate) struct Seen {
    pub(crate) left_out: Vec<SeenLeftOut>,
    /// The items of each category a module could not judge: in no finding and no left-out of it.
    pub(crate) not_judged: BTreeMap<CategoryId, BTreeSet<PathBuf>>,
    /// The categories of which the scan did not see everything, and cannot say what is missing.
    pub(crate) in_part: BTreeSet<CategoryId>,
    /// The places passed over for lack of access that may hold something of a category, of the modules that look
    /// in more than one place.
    pub(crate) passed_over: BTreeMap<CategoryId, BTreeSet<PathBuf>>,
}

impl Seen {
    /// Takes what the walk did not enter: `places` is what it saw, by the plan's order and each module's own
    /// interests; `avoid` are the places passed over for lack of access.
    pub(crate) fn not_entered(
        &mut self,
        plan: &ScanPlan,
        places: &[Vec<PlaceSeen>],
        avoid: &[PathBuf],
        system: &SystemFacts,
    ) {
        self.in_part.extend(unread_places(plan, places, avoid, system));
        self.passed_over.extend(passed_over(plan, places, avoid, system));
    }
}

/// One item a module left out.
#[derive(Debug)]
pub(crate) struct SeenLeftOut {
    pub(crate) category: CategoryId,
    pub(crate) path: PathBuf,
    pub(crate) sizes: Sizes,
}

impl SeenLeftOut {
    pub(crate) fn new(item: &LeftOutItem) -> Self {
        Self { category: item.category, path: item.path.clone(), sizes: item.sizes }
    }
}

/// Every category of the modules of `plan` with a place this scan should have read and did not: the place gives no
/// match, so its module cannot say itself that something was not judged. `places` is what the walk saw, by the plan's
/// order and each module's own interests; `avoid` are the places passed over for lack of access. A place not scanned
/// for another reason (no root holds it, another volume) is the same in every scan and silences nothing.
fn unread_places(
    plan: &ScanPlan,
    places: &[Vec<PlaceSeen>],
    avoid: &[PathBuf],
    system: &SystemFacts,
) -> BTreeSet<CategoryId> {
    let unread = |interest: &Interest, seen: PlaceSeen| match seen {
        PlaceSeen::Unread => true,
        PlaceSeen::NotScanned => is_avoided(interest, avoid, system),
        // A folded folder was read in full and holds no match, so nothing was missed there.
        PlaceSeen::Folded | PlaceSeen::Read | PlaceSeen::Absent | PlaceSeen::Unknown => false,
    };
    let modules = plan.modules.iter().map(|planned| &planned.module).zip(places);
    modules
        .filter(|(module, places)| {
            module.interests().iter().zip(places.iter()).any(|(interest, &seen)| unread(interest, seen))
        })
        .flat_map(|(module, _)| module.descriptor().categories())
        .map(CategoryDescriptor::id)
        .collect()
}

/// Whether the folder `interest` matches in is one of `avoid` or below one.
fn is_avoided(interest: &Interest, avoid: &[PathBuf], system: &SystemFacts) -> bool {
    let Pattern::Under(folder, under) = interest.pattern() else { return false };
    let Some(entry) = system.locate(*folder).map(|folder| folder.join(under)) else { return false };
    entry.parent().is_some_and(|place: &Path| avoid.iter().any(|avoided| place.starts_with(avoided)))
}

/// The places of `avoid` that may hold a match of a module's interests without one place, by each of its categories:
/// the module cannot tell what it missed there, and neither can the walk. A volume passed over gives none: what is
/// on a root beside the home is in no point.
fn passed_over(
    plan: &ScanPlan,
    places: &[Vec<PlaceSeen>],
    avoid: &[PathBuf],
    system: &SystemFacts,
) -> BTreeMap<CategoryId, BTreeSet<PathBuf>> {
    let home = system.locate(KnownFolder::Home);
    let beside =
        |path: &PathBuf| plan.roots.contains(path) && !home.as_ref().is_some_and(|home| path.starts_with(home));
    let avoid: Vec<&PathBuf> = avoid.iter().filter(|path| !beside(path)).collect();
    let mut passed_over: BTreeMap<CategoryId, BTreeSet<PathBuf>> = BTreeMap::new();
    for (planned, places) in plan.modules.iter().zip(places) {
        let placeless = planned.module.interests().iter().zip(places).filter(|(_, seen)| **seen == PlaceSeen::Unknown);
        let missed: BTreeSet<PathBuf> = placeless
            .flat_map(|(interest, _)| avoid.iter().filter(|avoided| may_match_in(interest, avoided, system)))
            .map(|&avoided| avoided.clone())
            .collect();
        if !missed.is_empty() {
            let categories = planned.module.descriptor().categories();
            passed_over.extend(categories.iter().map(|category| (category.id(), missed.clone())));
        }
    }
    passed_over
}

/// Whether `interest` may match in `avoided`: by name anywhere; by a path with a `*` on the way, when the part before
/// its first `*` lies in `avoided` or holds it.
fn may_match_in(interest: &Interest, avoided: &Path, system: &SystemFacts) -> bool {
    let Pattern::Under(folder, under) = interest.pattern() else { return true };
    let Some(mut fixed) = system.locate(*folder) else { return false };
    fixed.extend(under.split('/').take_while(|name| !name.contains('*')));
    fixed.starts_with(avoided) || avoided.starts_with(&fixed)
}
