//! The growth check of a case file: what the overview says grew since the file's `[earlier]` scan is exactly what its
//! cases' `[[case.grew]]` expect, and a cleanup of a category takes its growth back and counts what was cleaned.

use std::collections::BTreeSet;

use fresher_core::growth::{GrownKind, Growth};
use fresher_core::{ByteSize, CleanupDetail, RecordedOutcome};
use fresher_engine::Engine;
use fresher_sandbox::{CaseFile, GrewKind};
use serde_json::{Value, json};

use crate::harness::{Failure, failure};

/// A grown thing: its kind, and an app's or a folder's name or a category's id.
type Named = (&'static str, String);

const fn kind_name(kind: GrewKind) -> &'static str {
    match kind {
        GrewKind::App => "app",
        GrewKind::Folder => "folder",
        GrewKind::Category => "category",
    }
}

fn growth_of(name: &str, engine: &Engine) -> Result<Option<Growth>, Failure> {
    Ok(engine.overview().map_err(|error| failure(name, format!("{error:?}")))?.growth)
}

/// What `growth` tells: its apps and folders, and the categories that grew.
fn told(growth: &Growth) -> BTreeSet<Named> {
    let largest = growth.largest.iter().map(|item| match item.kind {
        GrownKind::App => ("app", item.name.clone()),
        GrownKind::Folder => ("folder", item.name.clone()),
    });
    let grown = growth.categories.iter().filter(|category| category.by > ByteSize::ZERO);
    largest.chain(grown.map(|category| ("category", category.category.as_str().to_owned()))).collect()
}

/// After the scan, before the cleanup: every `[[case.grew]]` of `file` is told or is not, as it says, and nothing else
/// is: a file that expects none passes with no growth at all. The report's `growth`; `None` for a file without
/// `[earlier]`, whose overview must tell no growth.
pub(crate) fn check_growth(name: &str, file: &CaseFile, engine: &Engine) -> Result<Option<Value>, Failure> {
    let growth = growth_of(name, engine)?;
    if file.earlier().is_empty() {
        return match growth {
            None => Ok(None),
            Some(growth) => Err(failure(name, format!("a growth is told with no earlier scan: {growth:?}"))),
        };
    }
    let mut told = growth.as_ref().map(told).unwrap_or_default();
    for case in file.cases() {
        for grew in case.grew() {
            let named = (kind_name(grew.kind()), grew.name().to_owned());
            if told.remove(&named) != grew.shown() {
                let is = if grew.shown() { "is not told to have grown" } else { "is told to have grown" };
                return Err(failure(case.name(), format!("the {} {} {is}: {growth:?}", named.0, named.1)));
            }
        }
    }
    let more = growth.as_ref().map_or(0, |growth| growth.more);
    if more > 0 || !told.is_empty() {
        return Err(failure(name, format!("a growth no case expects: {told:?} and {more} more")));
    }
    Ok(Some(growth.as_ref().map_or(Value::Null, report)))
}

/// After the cleanup `detail` of a file with `[earlier]`: a category it cleaned something of tells no growth any more,
/// and its `cleaned` is the size of those items.
pub(crate) fn check_after(
    name: &str,
    file: &CaseFile,
    engine: &Engine,
    detail: Option<&CleanupDetail>,
) -> Result<(), Failure> {
    let (false, Some(detail)) = (file.earlier().is_empty(), detail) else { return Ok(()) };
    let growth = growth_of(name, engine)?.ok_or_else(|| failure(name, "the cleanup is not in the growth"))?;
    let went = |outcome: &RecordedOutcome| {
        matches!(outcome, RecordedOutcome::Moved | RecordedOutcome::Deleted | RecordedOutcome::Emptied { .. })
    };
    let cleaned: Vec<_> = detail.items.iter().filter(|item| went(&item.outcome)).collect();
    for category in cleaned.iter().map(|item| item.category.as_str()).collect::<BTreeSet<_>>() {
        let of_it = cleaned.iter().filter(|item| item.category == category);
        let size: u64 = of_it.map(|item| item.sizes.allocated.bytes()).sum();
        let told = growth.categories.iter().find(|told| told.category.as_str() == category);
        let told = told.map(|told| (told.by.bytes(), told.cleaned.bytes()));
        if told != Some((0, size)) {
            let problem =
                format!("after {size} bytes of `{category}` were cleaned, its growth and cleaned are {told:?}");
            return Err(failure(name, problem));
        }
    }
    Ok(())
}

fn report(growth: &Growth) -> Value {
    json!({
        "since": growth.since,
        "macos": growth.macos,
        "largest": growth.largest,
        "categories": growth.categories,
        "cleaned": growth.cleaned,
    })
}
