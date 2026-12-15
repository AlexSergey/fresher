//! What keeps growing and what came back after a cleanup, read from the scans: a subject of the newest scan, measured
//! only over scans that may be compared. A missed finding is far better than a wrong one.

use std::collections::BTreeSet;

use super::view::{Finding, FindingSubject, Pattern};
use super::{HistoryRules, ShownCategory};
use crate::growth::rules::{comparable_app, comparable_category, comparable_folder};
use crate::growth::{Direction, Moved};
use crate::past::PastPoint;
use crate::{ByteSize, Timestamp};

/// What one cleanup removed, by category: the engine's sum of the items that went and were not put back, less what
/// is hidden now. Never a path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PastCleanup {
    /// When the cleanup began.
    pub at: Timestamp,
    /// Each category's id and the bytes removed of it; a category at most once.
    pub categories: Vec<(String, ByteSize)>,
    /// Each category's id and when an item of it was last put back, whether or not it is ignored now; a category at
    /// most once.
    pub put_back: Vec<(String, Timestamp)>,
}

/// What keeps growing and what came back after a cleanup, read from `past` (oldest first, as the file orders them)
/// and `cleanups` (oldest first). `shown` as for the timeline; `folder_shown(name)` is false for a top-level folder
/// hidden now. At most `rules.findings`, the largest growth first.
pub fn findings(
    past: &[PastPoint],
    cleanups: &[PastCleanup],
    rules: &HistoryRules,
    shown: impl Fn(&str) -> Option<ShownCategory>,
    folder_shown: impl Fn(&str) -> bool,
) -> Vec<Finding> {
    let Some(n) = past.len().checked_sub(1).filter(|n| *n > 0) else {
        return Vec::new();
    };
    let Some(newest) = past.get(n) else {
        return Vec::new();
    };
    let ids: BTreeSet<&str> = newest
        .categories
        .iter()
        .map(|category| category.id.as_str())
        .chain(newest.empty.iter().map(|empty| empty.id.as_str()))
        .collect();
    let categories = ids.into_iter().filter_map(|id| {
        let shown = shown(id)?;
        let subject = FindingSubject::Category { category: shown.id, icon: shown.icon, danger: shown.danger };
        came_back(past, n, id, cleanups, rules)
            .or_else(|| keeps_growing(past, n, rules, |to, from| category_step(id, to, from)))
            .map(|measure| measure.finding(subject))
    });
    let apps = newest.apps.iter().filter_map(|app| {
        let measure = keeps_growing(past, n, rules, |to, from| {
            let (now, then) = comparable_app(&app.id, to, from, &[])?;
            Some((now.data?.bytes, then.data?.bytes))
        })?;
        Some(measure.finding(FindingSubject::App { name: app.name.clone() }))
    });
    let folders = newest.folders.iter().filter(|folder| folder_shown(&folder.name)).filter_map(|folder| {
        let measure = keeps_growing(past, n, rules, |to, from| {
            let (now, then) = comparable_folder(&folder.name, to, from, &[])?;
            Some((now.size.bytes, then.size.bytes))
        })?;
        Some(measure.finding(FindingSubject::Folder { name: folder.name.clone() }))
    });
    let mut found: Vec<Finding> = categories.chain(apps).chain(folders).collect();
    found.sort_by(|a, b| b.by.cmp(&a.by).then_with(|| order(&a.subject).cmp(&order(&b.subject))));
    found.truncate(rules.findings);
    found
}

/// What a finding measured, before its subject is known.
struct Measure {
    pattern: Pattern,
    by: ByteSize,
    since: Timestamp,
    scans: u32,
    per_day: ByteSize,
}

impl Measure {
    /// The measure from `past[from]` to `past[n]`, when it grew by at least the rules' `least` over at least their
    /// `span`.
    fn of(
        past: &[PastPoint],
        from: usize,
        n: usize,
        values: (ByteSize, ByteSize),
        rules: &HistoryRules,
    ) -> Option<Self> {
        let (first, newest) = (past.get(from)?.at, past.get(n)?.at);
        let elapsed =
            newest.secs().checked_sub(first.secs()).filter(|elapsed| *elapsed > 0 && *elapsed >= rules.span)?;
        let moved = Moved::of(values.0, values.1, rules.least).filter(|moved| moved.direction == Direction::Grew)?;
        let per_day = u128::from(moved.by.bytes()) * 86_400 / u128::from(elapsed);
        Some(Self {
            pattern: Pattern::KeepsGrowing,
            by: moved.by,
            since: first,
            scans: u32::try_from(n - from + 1).unwrap_or(u32::MAX),
            per_day: ByteSize::new(u64::try_from(per_day).unwrap_or(u64::MAX)),
        })
    }

    fn finding(self, subject: FindingSubject) -> Finding {
        Finding {
            subject,
            pattern: self.pattern,
            by: self.by,
            since: self.since,
            scans: self.scans,
            per_day: self.per_day,
        }
    }
}

/// The newest run ending at `past[n]` whose every step grew, when it is long enough: `step(to, from)` gives the two
/// values when the subject may be compared between the two points.
fn keeps_growing(
    past: &[PastPoint],
    n: usize,
    rules: &HistoryRules,
    step: impl Fn(&PastPoint, &PastPoint) -> Option<(ByteSize, ByteSize)>,
) -> Option<Measure> {
    let mut first = n;
    let mut values = None;
    while let Some(before) = first.checked_sub(1) {
        let (Some(from), Some(to)) = (past.get(before), past.get(first)) else { break };
        let grew = step(to, from).filter(|(now, then)| to.at > from.at && now > then);
        let Some((now, then)) = grew else { break };
        values = Some((then, values.map_or(now, |(_, newest)| newest)));
        first = before;
    }
    if n - first + 1 < rules.run {
        return None;
    }
    Measure::of(past, first, n, values?, rules)
}

/// The category `id`'s `whole` at `to` and `from`, when the two may be compared; never across a point of an older
/// version, whose empty categories are not proven empty in full.
fn category_step(id: &str, to: &PastPoint, from: &PastPoint) -> Option<(ByteSize, ByteSize)> {
    if to.is_older_form() || from.is_older_form() {
        return None;
    }
    let (now, then) = comparable_category(id, to, from, &[])?;
    Some((now.whole?.bytes, then.whole?.bytes))
}

/// The category `id` grown again since the first scan after its newest cleanup, with what that cleanup and those just
/// before it removed of it. Silent when no scan is kept from before those cleanups, or when an item of the category
/// was put back since the scan before them: what came back may be the user's own.
fn came_back(
    past: &[PastPoint],
    n: usize,
    id: &str,
    cleanups: &[PastCleanup],
    rules: &HistoryRules,
) -> Option<Measure> {
    let removed = |cleanup: &PastCleanup| {
        cleanup.categories.iter().find(|(category, _)| category == id).map(|(_, bytes)| (cleanup.at, *bytes))
    };
    let newest = cleanups.iter().filter_map(removed).map(|(at, _)| at).max()?;
    let b = past.iter().position(|point| point.at > newest).filter(|b| *b < n)?;
    let after = past.get(b.checked_sub(1)?)?.at;
    let put_back =
        cleanups.iter().flat_map(|cleanup| &cleanup.put_back).any(|(category, at)| category == id && *at > after);
    if put_back {
        return None;
    }
    let base = past.get(b)?;
    let window = cleanups.iter().filter_map(removed).filter(|(at, _)| *at > after && *at < base.at);
    let (cleaned, cleaned_at) =
        window.fold((ByteSize::ZERO, None), |(sum, newest): (ByteSize, Option<Timestamp>), (at, bytes)| {
            (ByteSize::new(sum.bytes().saturating_add(bytes.bytes())), newest.max(Some(at)))
        });
    let cleaned_at = cleaned_at.filter(|_| cleaned >= rules.least)?;

    let points = past.get(b..=n)?;
    let later = points.windows(2).all(|pair| matches!(pair, [before, point] if point.at > before.at));
    if !later || points.iter().any(PastPoint::is_older_form) {
        return None;
    }
    let (now, then) = comparable_category(id, past.get(n)?, base, past.get(b + 1..n)?)?;
    let measure = Measure::of(past, b, n, (then.whole?.bytes, now.whole?.bytes), rules)?;
    Some(Measure { pattern: Pattern::CameBack { cleaned, cleaned_at }, ..measure })
}

/// The order of subjects of the same growth: by their key, then categories, apps, folders.
fn order(subject: &FindingSubject) -> (&str, u8) {
    match subject {
        FindingSubject::Category { category, .. } => (category.as_str(), 0),
        FindingSubject::App { name } => (name, 1),
        FindingSubject::Folder { name } => (name, 2),
    }
}

#[cfg(test)]
#[path = "findings_tests.rs"]
mod tests;
