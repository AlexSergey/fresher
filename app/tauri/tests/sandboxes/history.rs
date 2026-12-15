//! The history check of a case file with earlier scans: History's timeline has a scan for each of them and one for the
//! sandbox's, the used space linked as their volumes and dates allow, macOS marked where it changed, a tile for each
//! category a case expects to have changed; the comparison of the oldest scan and the sandbox's holds exactly what
//! the cases' `[[case.changed]]` say, each in its direction; and History's findings hold what their `[[case.found]]`
//! say, each with its pattern.

use fresher_core::growth::{Direction, GrownKind};
use fresher_core::history::{Finding, FindingSubject, History, HistoryRules, Link, Pattern, ScanComparison, ScanPair};
use fresher_core::{SystemVersion, Timestamp};
use fresher_engine::Engine;
use fresher_sandbox::{
    Case, CaseFile, ChangedDirection, ChangedExpectation, Earlier, FoundExpectation, FoundPattern, GrewKind,
};
use serde_json::{Value, json};

use crate::harness::{Failure, failure};

/// After the scan: the timeline and the comparison of the oldest scan and the sandbox's. The report's `history`, only
/// for a file with several earlier scans; `None` for one with none, which is not checked.
pub(crate) fn check_history(name: &str, file: &CaseFile, engine: &Engine) -> Result<Option<Value>, Failure> {
    let earlier = file.earlier();
    if earlier.is_empty() {
        return Ok(None);
    }
    let history = engine.history();
    if history.problem.is_some() || history.scans.len() != earlier.len() + 1 {
        return Err(failure(name, format!("the history is not the earlier scans and the scan: {history:?}")));
    }
    check_links(name, earlier, &history)?;
    check_marks(name, file, &history)?;
    let (Some(oldest), Some(newest)) = (history.scans.first(), history.scans.last()) else {
        return Err(failure(name, "the history has no scan"));
    };
    let comparison = engine
        .compare_scans(ScanPair { from: oldest.at, to: newest.at })
        .ok_or_else(|| failure(name, "the oldest scan and the scan are not compared"))?;
    for case in file.cases() {
        for changed in case.changed() {
            check_changed(case, changed, &history, &comparison)?;
        }
        for found in case.found() {
            check_found(case, found, &history)?;
        }
    }
    let default = history.pair.and_then(|pair| engine.compare_scans(pair));
    Ok((earlier.len() > 1).then(|| report(&history, &comparison, default.as_ref())))
}

/// The used space of each scan is linked to the one before when both have a volume: dashed further apart than the
/// timeline's gap, solid otherwise. The sandbox's own scan always has one.
fn check_links(name: &str, earlier: &[Earlier], history: &History) -> Result<(), Failure> {
    let measured: Vec<bool> = earlier.iter().map(|scan| scan.used_less().is_some()).chain([true]).collect();
    for (index, value) in history.used.iter().enumerate().skip(1) {
        let apart = history.scans[index].at.secs().saturating_sub(history.scans[index - 1].at.secs());
        let expected = match (measured[index - 1] && measured[index], apart > HistoryRules::DEFAULT.gap) {
            (false, _) => Link::None,
            (true, true) => Link::Gap,
            (true, false) => Link::Joined,
        };
        if value.link != expected {
            let problem = format!("the used space of scan {index} is linked {:?}, not {expected:?}", value.link);
            return Err(failure(name, problem));
        }
    }
    Ok(())
}

/// macOS is marked at each scan whose version differs from the last one known before it; the sandbox's own scan runs
/// the version its cases state, and is not checked when none does.
fn check_marks(name: &str, file: &CaseFile, history: &History) -> Result<(), Failure> {
    let now = file.cases().iter().find_map(Case::macos);
    let versions: Vec<Option<SystemVersion>> = file.earlier().iter().map(Earlier::macos).chain([now]).collect();
    let mut known = None;
    for (index, (version, scan)) in versions.iter().zip(&history.scans).enumerate() {
        let expected = version.filter(|version| known.is_some_and(|before| before != *version));
        known = version.or(known);
        let unstated = index + 1 == versions.len() && now.is_none();
        if !unstated && scan.macos != expected.map(|version| version.to_string()) {
            return Err(failure(name, format!("scan {index} is marked {:?}, not {expected:?}", scan.macos)));
        }
    }
    Ok(())
}

/// A shown change is in the comparison in its direction, with a tile for a category; one not shown is in no list.
fn check_changed(
    case: &Case,
    changed: &ChangedExpectation,
    history: &History,
    comparison: &ScanComparison,
) -> Result<(), Failure> {
    let name = changed.name();
    let direction = match changed.kind() {
        GrewKind::App | GrewKind::Folder => {
            let kind = if changed.kind() == GrewKind::App { GrownKind::App } else { GrownKind::Folder };
            let place = comparison.places.iter().find(|place| place.kind == kind && place.name == name);
            place.map(|place| place.moved.direction)
        }
        GrewKind::Category => {
            let tile = history.categories.iter().any(|series| series.category.as_str() == name);
            if changed.shown() && !tile {
                return Err(failure(case.name(), format!("the category {name} has no tile: {history:?}")));
            }
            let line = comparison.categories.iter().find(|line| line.category.as_str() == name);
            line.map(|line| line.moved.direction)
        }
    };
    let expected = match changed.direction() {
        ChangedDirection::Grew => Direction::Grew,
        ChangedDirection::Shrank => Direction::Shrank,
    };
    match (changed.shown(), direction) {
        (true, Some(direction)) if direction == expected => Ok(()),
        (false, None) => Ok(()),
        (shown, found) => {
            let problem =
                format!("{name} is compared as {found:?}, expected {expected:?} shown {shown}: {comparison:?}");
            Err(failure(case.name(), problem))
        }
    }
}

/// A shown finding is in History's findings with its subject (a category by id, an app or a folder by name) and its
/// pattern; one not shown is in no finding of that subject and pattern.
fn check_found(case: &Case, found: &FoundExpectation, history: &History) -> Result<(), Failure> {
    let name = found.name();
    let listed = history.findings.iter().any(|finding| {
        let subject = match (&finding.subject, found.kind()) {
            (FindingSubject::Category { category, .. }, GrewKind::Category) => category.as_str() == name,
            (FindingSubject::App { name: app }, GrewKind::App) => app == name,
            (FindingSubject::Folder { name: folder }, GrewKind::Folder) => folder == name,
            _ => false,
        };
        let pattern = match (&finding.pattern, found.pattern()) {
            (Pattern::KeepsGrowing, FoundPattern::KeepsGrowing)
            | (Pattern::CameBack { .. }, FoundPattern::CameBack) => true,
            (Pattern::KeepsGrowing, FoundPattern::CameBack)
            | (Pattern::CameBack { .. }, FoundPattern::KeepsGrowing) => false,
        };
        subject && pattern
    });
    if listed == found.shown() {
        return Ok(());
    }
    let problem = format!(
        "{name} is found {listed} as {:?}, expected {}: {:?}",
        found.pattern(),
        found.shown(),
        history.findings
    );
    Err(failure(case.name(), problem))
}

/// A finding as the report keeps it: its subject, pattern and measure; never a byte of the volume.
fn finding_report(finding: &Finding) -> Value {
    json!({
        "subject": finding.subject,
        "pattern": finding.pattern,
        "by": finding.by,
        "since": finding.since.secs(),
        "scans": finding.scans,
        "perDay": finding.per_day,
    })
}

/// The scans, their links and marks, the tiles, the findings, the comparison and the notes of the one History starts
/// with; no byte of the volume, which is the machine's.
fn report(history: &History, comparison: &ScanComparison, default: Option<&ScanComparison>) -> Value {
    let at = |time: Timestamp| time.secs();
    json!({
        "scans": history.scans.len(),
        "partial": history.scans.iter().map(|scan| scan.partial).collect::<Vec<_>>(),
        "used": history.used.iter().map(|value| value.link).collect::<Vec<_>>(),
        "marks": history.scans.iter().map(|scan| scan.macos.clone()).collect::<Vec<_>>(),
        "tiles": history.categories.iter().map(|series| json!({
            "category": series.category,
            "change": series.change,
        })).collect::<Vec<_>>(),
        "pair": history.pair.map(|pair| json!({ "from": at(pair.from), "to": at(pair.to) })),
        "pairNotes": default.map(|comparison| &comparison.notes),
        "findings": history.findings.iter().map(finding_report).collect::<Vec<_>>(),
        "compared": {
            "from": at(comparison.from),
            "to": at(comparison.to),
            "places": comparison.places,
            "categories": comparison.categories.iter().map(|line| json!({
                "category": line.category,
                "moved": line.moved,
            })).collect::<Vec<_>>(),
            "cleaned": comparison.cleaned,
            "macos": comparison.macos,
            "notes": comparison.notes,
        },
    })
}
