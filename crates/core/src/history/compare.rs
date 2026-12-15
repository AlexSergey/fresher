//! Two scans of the history compared: the disk, the apps and folders, the categories, and what keeps the comparison
//! from saying more.

use super::view::{CategoryChange, ComparisonNote, DiskChange, PlaceChange, ScanComparison, ScanPair};
use super::{HistoryRules, ShownCategory};
use crate::growth::{GrownKind, GrowthRules, Moved, change};
use crate::past::PastPoint;
use crate::{ByteSize, PointOutcome};

/// The indexes of the two scans `pair` names, older first: each time names the last point with it. `None` when a time
/// is not in `past`, or both name the same point.
pub fn resolve(past: &[PastPoint], pair: ScanPair) -> Option<(usize, usize)> {
    let index = |at| past.iter().rposition(|point| point.at == at);
    let (from, to) = (index(pair.from)?, index(pair.to)?);
    match from.cmp(&to) {
        std::cmp::Ordering::Less => Some((from, to)),
        std::cmp::Ordering::Greater => Some((to, from)),
        std::cmp::Ordering::Equal => None,
    }
}

/// The comparison of `past[from]` and `past[to]` (`from < to`), the points between them breaking what they break.
/// `shown` says which categories may be shown; `folder_shown(name)` is false for a top-level folder hidden now;
/// `cleaned` is the caller's sum of the journal between the two.
#[expect(clippy::too_many_arguments, reason = "the step's signature: each argument is one thing the caller decides")]
pub fn comparison(
    past: &[PastPoint],
    from: usize,
    to: usize,
    rules: &HistoryRules,
    growth: &GrowthRules,
    shown: impl Fn(&str) -> Option<ShownCategory>,
    folder_shown: impl Fn(&str) -> bool,
    cleaned: ByteSize,
) -> Option<ScanComparison> {
    if from >= to {
        return None;
    }
    let (then, now) = (past.get(from)?, past.get(to)?);
    let between = past.get(from + 1..to)?;
    let changed = change(then, now, between, growth, |id| shown(id).is_none());
    let disk = disk(then, now, growth);

    let apps =
        changed.apps.into_iter().map(|app| PlaceChange { kind: GrownKind::App, name: app.name, moved: app.moved });
    let folders = changed.folders.into_iter().filter(|folder| folder_shown(&folder.name)).map(|folder| PlaceChange {
        kind: GrownKind::Folder,
        name: folder.name,
        moved: folder.moved,
    });
    let mut places: Vec<PlaceChange> = apps.chain(folders).collect();
    places.sort_by(|a, b| b.moved.by.cmp(&a.moved.by).then_with(|| a.name.cmp(&b.name)));
    let more_places = rest(&mut places, rules.listed);

    let mut categories: Vec<CategoryChange> = changed
        .categories
        .iter()
        .filter_map(|category| {
            let shown = shown(&category.id)?;
            Some(CategoryChange { category: shown.id, icon: shown.icon, moved: category.moved })
        })
        .collect();
    let more_categories = rest(&mut categories, rules.listed);

    let notes = [
        (then.is_older_form() || now.is_older_form(), ComparisonNote::OlderScan),
        (then.outcome == PointOutcome::Partial || now.outcome == PointOutcome::Partial, ComparisonNote::PartialScan),
        (disk.is_none(), ComparisonNote::OtherDisk),
    ];
    let macos = now.macos.filter(|version| then.macos.is_some_and(|before| before != *version));
    Some(ScanComparison {
        from: then.at,
        to: now.at,
        disk,
        places,
        more_places,
        categories,
        more_categories,
        cleaned,
        min: growth.min,
        macos: macos.map(|version| version.to_string()),
        notes: notes.into_iter().filter(|(applies, _)| *applies).map(|(_, note)| note).collect(),
    })
}

/// The used space of both scans, when both have a volume of the same capacity.
fn disk(then: &PastPoint, now: &PastPoint, growth: &GrowthRules) -> Option<DiskChange> {
    let (then, now) = then.volume.zip(now.volume)?;
    (then.capacity == now.capacity).then(|| DiskChange {
        from: then.used,
        to: now.used,
        moved: Moved::of(then.used, now.used, growth.min),
    })
}

/// Keeps the first `listed` lines and counts the rest.
fn rest<T>(lines: &mut Vec<T>, listed: usize) -> u32 {
    let more = lines.len().saturating_sub(listed);
    lines.truncate(listed);
    u32::try_from(more).unwrap_or(u32::MAX)
}

#[cfg(test)]
#[path = "compare_tests.rs"]
mod tests;
