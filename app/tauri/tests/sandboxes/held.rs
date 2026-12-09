//! The held check of a case file: the findings the scan's modules hold back, counted per category, equal what the
//! cases' `[[case.held]]` expect, exactly, in both directions.

use std::collections::BTreeMap;

use fresher_core::Finding;
use fresher_sandbox::CaseFile;

use crate::harness::{Failure, failure};

/// Findings per category id.
type Counts = BTreeMap<String, u32>;

/// Fails when the file's expectations and the scan's held findings the app can remove (those of the held-back page,
/// which a user may tick) differ, naming every category that does. A held finding the app cannot remove is not
/// counted: it is listed as one the user alone can remove, like any other.
pub(crate) fn check_held(name: &str, file: &CaseFile, findings: &[Finding]) -> Result<(), Failure> {
    let expected: Counts = file.held().iter().map(|sum| (sum.category().as_str().to_owned(), sum.items())).collect();
    let mut reported = Counts::new();
    let held = |finding: &&Finding| finding.finding().hold().is_some() && finding.removability().is_removable();
    for finding in findings.iter().filter(held) {
        *reported.entry(finding.finding().category().as_str().to_owned()).or_default() += 1;
    }
    compare(&expected, &reported).map_err(|problem| failure(name, problem))
}

/// The categories whose counts differ, each on its own, sorted by category.
fn compare(expected: &Counts, reported: &Counts) -> Result<(), String> {
    let mut categories: Vec<&String> = expected.keys().chain(reported.keys()).collect();
    categories.sort();
    categories.dedup();
    let problems: Vec<String> = categories
        .into_iter()
        .filter_map(|category| match (expected.get(category), reported.get(category)) {
            (Some(want), Some(got)) if want == got => None,
            (Some(want), Some(got)) => Some(format!("`{category}` held back: expected {want} items, got {got}")),
            (Some(want), None) => Some(format!("`{category}` held back: expected {want} items, none")),
            (None, Some(got)) => Some(format!("`{category}` held back: {got} items, no case expects it")),
            (None, None) => None,
        })
        .collect();
    if problems.is_empty() { Ok(()) } else { Err(format!("held findings differ: {}", problems.join("; "))) }
}

#[cfg(test)]
mod tests {
    use super::Counts;

    fn counts(entries: &[(&str, u32)]) -> Counts {
        entries.iter().map(|(category, items)| (category.to_string(), *items)).collect()
    }

    mod negative {
        use super::super::compare;
        use super::counts;

        #[test]
        fn a_held_finding_no_case_expects_fails_naming_it() {
            let problem = compare(&counts(&[]), &counts(&[("demo.caches", 1)])).unwrap_err();

            assert!(problem.contains("`demo.caches` held back: 1 items, no case expects it"), "{problem}");
        }

        #[test]
        fn an_expected_held_finding_that_is_missing_fails_naming_it() {
            let problem = compare(&counts(&[("demo.caches", 2)]), &counts(&[])).unwrap_err();

            assert!(problem.contains("`demo.caches` held back: expected 2 items, none"), "{problem}");
        }

        #[test]
        fn a_count_that_differs_fails_with_both_numbers() {
            let problem = compare(&counts(&[("demo.caches", 2)]), &counts(&[("demo.caches", 3)])).unwrap_err();

            assert!(problem.contains("expected 2 items, got 3"), "{problem}");
        }
    }

    mod positive {
        use super::super::compare;
        use super::counts;

        #[test]
        fn no_expectation_and_no_held_finding_passes() {
            compare(&counts(&[]), &counts(&[])).unwrap();
        }

        #[test]
        fn equal_counts_pass() {
            let same = counts(&[("demo.caches", 1), ("trial.kept", 4)]);

            compare(&same, &same.clone()).unwrap();
        }
    }
}
