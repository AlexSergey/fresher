//! The timeline: one value per scan for the used space and for each category, each linked to the scan just before
//! only when the two may be compared.

use std::collections::BTreeSet;

use super::view::{CategorySeries, History, HistoryScan, Link, ScanPair, SeriesChange, SeriesValue};
use super::{HistoryRules, ShownCategory};
use crate::growth::GrowthRules;
use crate::growth::Moved;
use crate::growth::rules::comparable_category;
use crate::past::PastPoint;
use crate::{ByteSize, PointOutcome};

/// The timeline of `past` (oldest first, as the file orders them), with no finding: the engine adds them, from the
/// journal too.
pub fn timeline(
    past: &[PastPoint],
    rules: &HistoryRules,
    growth: &GrowthRules,
    shown: impl Fn(&str) -> Option<ShownCategory>,
) -> History {
    let scans = scans(past);
    let used = used(past, rules);
    let capacity = past.iter().rev().find_map(|point| point.volume).map(|volume| volume.capacity);
    let mut categories: Vec<CategorySeries> =
        ids(past).into_iter().filter_map(|id| series(past, id, shown(id)?, rules, growth)).collect();
    categories.sort_by(|a, b| b.latest.cmp(&a.latest).then_with(|| a.category.cmp(&b.category)));
    categories.truncate(rules.tiles);
    History { problem: None, scans, used, capacity, categories, pair: pair(past, growth), findings: Vec::new() }
}

/// One scan per point; macOS's version where it changed since the last known one.
fn scans(past: &[PastPoint]) -> Vec<HistoryScan> {
    let mut known = None;
    past.iter()
        .map(|point| {
            let macos = point.macos.filter(|version| known.is_some_and(|before| before != *version));
            known = point.macos.or(known);
            HistoryScan {
                at: point.at,
                partial: point.outcome == PointOutcome::Partial,
                macos: macos.map(|version| version.to_string()),
            }
        })
        .collect()
}

/// The used space of each scan, linked on a volume of the same capacity.
fn used(past: &[PastPoint], rules: &HistoryRules) -> Vec<SeriesValue> {
    let value = |point: &PastPoint| SeriesValue {
        bytes: point.volume.map(|volume| volume.used),
        partial: false,
        link: Link::None,
    };
    linked(past, rules, value, |before, point| {
        before.volume.zip(point.volume).is_some_and(|(before, now)| before.capacity == now.capacity)
    })
}

/// Every category id a point lists or has proven empty, each once.
fn ids(past: &[PastPoint]) -> BTreeSet<&str> {
    past.iter()
        .flat_map(|point| {
            let listed = point.categories.iter().map(|category| category.id.as_str());
            listed.chain(point.empty.iter().map(|empty| empty.id.as_str()))
        })
        .collect()
}

/// The tile of the category `id`; `None` when no value links to another.
fn series(
    past: &[PastPoint],
    id: &str,
    shown: ShownCategory,
    rules: &HistoryRules,
    growth: &GrowthRules,
) -> Option<CategorySeries> {
    let values = linked(
        past,
        rules,
        |point| category_value(point, id),
        |before, point| comparable_category(id, point, before, &[]).is_some(),
    );
    if values.iter().all(|value| value.link == Link::None) {
        return None;
    }
    let newest = values.iter().rposition(|value| value.bytes.is_some())?;
    let latest = values.get(newest)?.bytes?;
    Some(CategorySeries {
        category: shown.id,
        icon: shown.icon,
        danger: shown.danger,
        change: change(past, &values, newest, latest, growth),
        values,
        latest,
    })
}

/// What the category `id` takes at `point`: `whole` when listed, a complete zero when proven empty.
fn category_value(point: &PastPoint, id: &str) -> SeriesValue {
    let unknown = SeriesValue { bytes: None, partial: false, link: Link::None };
    if point.is_older_form() {
        return unknown;
    }
    if let Some(category) = point.categories.iter().find(|category| category.id == id) {
        return category.whole.map_or(unknown, |whole| SeriesValue {
            bytes: Some(whole.bytes),
            partial: whole.partial,
            link: Link::None,
        });
    }
    if point.empty.iter().any(|empty| empty.id == id) {
        return SeriesValue { bytes: Some(ByteSize::ZERO), partial: false, link: Link::None };
    }
    unknown
}

/// The values of `value` for each point, each linked to the one before when both are known in full, the point is
/// later than the one before, and `comparable` says the two may be compared.
fn linked(
    past: &[PastPoint],
    rules: &HistoryRules,
    value: impl Fn(&PastPoint) -> SeriesValue,
    comparable: impl Fn(&PastPoint, &PastPoint) -> bool,
) -> Vec<SeriesValue> {
    let mut values: Vec<SeriesValue> = Vec::with_capacity(past.len());
    for (index, point) in past.iter().enumerate() {
        let mut now = value(point);
        let before = index.checked_sub(1).and_then(|before| past.get(before).zip(values.get(before)));
        if let Some((before_point, before_value)) = before {
            let known = |value: &SeriesValue| value.bytes.is_some() && !value.partial;
            let after = point.at.secs().checked_sub(before_point.at.secs()).filter(|apart| *apart > 0);
            if let Some(apart) = after.filter(|_| known(&now) && known(before_value))
                && comparable(before_point, point)
            {
                now.link = if apart > rules.gap { Link::Gap } else { Link::Joined };
            }
        }
        values.push(now);
    }
    values
}

/// How the newest unbroken run, ending at `newest`, moved from its first value.
fn change(
    past: &[PastPoint],
    values: &[SeriesValue],
    newest: usize,
    latest: ByteSize,
    growth: &GrowthRules,
) -> Option<SeriesChange> {
    let unlinked = values.get(..=newest)?.iter().rposition(|value| value.link == Link::None)?;
    if unlinked == newest {
        return None;
    }
    let first = values.get(unlinked)?.bytes?;
    let moved = Moved::of(first, latest, growth.min)?;
    Some(SeriesChange { direction: moved.direction, by: moved.by, since: past.get(unlinked)?.at })
}

/// The newest scan and the scan Clean up compares it with, else the one just before it; a scan of the same second as
/// the newest is passed over, as a time names the last point with it.
fn pair(past: &[PastPoint], growth: &GrowthRules) -> Option<ScanPair> {
    let (to, earlier) = past.split_last()?;
    let from = match growth.reference(to.at, earlier) {
        Some((_, after)) => earlier.len().checked_sub(after.len() + 1)?,
        None => earlier.iter().rposition(|point| point.at != to.at)?,
    };
    Some(ScanPair { from: earlier.get(from)?.at, to: to.at })
}

#[cfg(test)]
#[path = "timeline_tests.rs"]
mod tests;
