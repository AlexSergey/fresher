//! The line check of a case file: a `[[case.left-out]]` or `[[case.held]]` that states its `line` is in view, folded,
//! small or hidden on the Suggestions screen as it says, at the threshold the engine used (docs/plans/064-lighter-suggestions/
//! 00-design.md, "The fold"); and the sums of Suggestions for the report of such a file.

use std::path::{Path, PathBuf};

use fresher_core::{ByteSize, Finding, LeftOutCount, LeftOutKind, Sizes, Subject, SuggestionSection};
use fresher_engine::Engine;
use fresher_sandbox::{Case, CaseFile, SuggestionLine};
use serde_json::{Value, json};

use crate::harness::{Failure, failure};

/// The most lines of a section in view for their size.
const IN_VIEW: usize = 5;

/// A line of a section that folds: what it is about, the size it is judged by and how the screen shows it.
#[derive(Debug)]
struct Line {
    section: SuggestionSection,
    category: String,
    paths: Vec<PathBuf>,
    sizes: Sizes,
}

/// Fails when a case states a line that Suggestions shows another way, naming the case. The sums the overview gives
/// Suggestions, for the report; `None` when no case states a line, so the other files keep their reports.
pub(crate) fn check_lines(
    name: &str,
    file: &CaseFile,
    engine: &Engine,
    sandbox: &Path,
    left_out: &[LeftOutCount],
    findings: &[Finding],
) -> Result<Option<Value>, Failure> {
    let states = |case: &Case| {
        case.left_out().iter().any(|one| one.line().is_some()) || case.held().iter().any(|one| one.line().is_some())
    };
    if !file.cases().iter().any(states) {
        return Ok(None);
    }
    let overview = engine.overview().map_err(|error| failure(name, format!("the overview: {error:?}")))?;
    let lines = lines_of(left_out, findings);
    let shown = shown(&lines, overview.suggestions_min_size);
    for case in file.cases() {
        let expected = case
            .left_out()
            .iter()
            .map(|one| (one.category(), one.line(), 1))
            .chain(case.held().iter().map(|one| (one.category(), one.line(), one.items())));
        for (category, want, at_least) in expected {
            let Some(want) = want else { continue };
            let got: Vec<SuggestionLine> = lines
                .iter()
                .zip(&shown)
                .filter(|(line, _)| line.category == category.as_str() && is_of(line, case, sandbox))
                .map(|(_, shown)| *shown)
                .collect();
            if got.len() < at_least as usize || got.iter().any(|one| *one != want) {
                let problem = format!("`{}` on Suggestions: expected {want:?}, got {got:?}", category.as_str());
                return Err(failure(case.name(), problem));
            }
        }
    }
    Ok(Some(json!({
        "minSize": overview.suggestions_min_size,
        "sections": overview.suggestions,
        "total": overview.suggestions_total,
    })))
}

/// The lines of "Needs a step from you" and "Held back for now": the counts the modules left out for a step or by time,
/// and the held findings the app can remove.
fn lines_of(left_out: &[LeftOutCount], findings: &[Finding]) -> Vec<Line> {
    let counts = left_out.iter().filter_map(|count| {
        let section = match count.kind {
            LeftOutKind::NeedsStep => SuggestionSection::Step,
            LeftOutKind::Recent => SuggestionSection::HeldBack,
            LeftOutKind::Kept | LeftOutKind::NeedsAdministrator | LeftOutKind::Locked => return None,
        };
        let paths = count.shown.iter().map(|entry| entry.path.clone()).collect();
        Some(Line { section, category: count.category.as_str().to_owned(), paths, sizes: count.sizes })
    });
    let held = findings
        .iter()
        .filter(|finding| finding.finding().hold().is_some() && finding.removability().is_removable())
        .map(|finding| Line {
            section: SuggestionSection::HeldBack,
            category: finding.finding().category().as_str().to_owned(),
            paths: match finding.finding().subject() {
                Subject::Path(path) => vec![path.clone()],
                Subject::External { .. } => Vec::new(),
            },
            sizes: finding.finding().sizes(),
        });
    counts.chain(held).collect()
}

/// How the screen shows each of `lines` when it opens: in view are the five largest of each section from `min_size` on
/// the disk, the others of that size folded, the smaller ones not listed, and what takes nothing is hidden.
fn shown(lines: &[Line], min_size: ByteSize) -> Vec<SuggestionLine> {
    lines
        .iter()
        .map(|line| {
            let larger = lines
                .iter()
                .filter(|other| other.section == line.section && other.sizes.allocated > line.sizes.allocated)
                .count();
            if line.sizes.takes_nothing() {
                SuggestionLine::Hidden
            } else if line.sizes.allocated < min_size {
                SuggestionLine::Small
            } else if larger < IN_VIEW {
                SuggestionLine::InView
            } else {
                SuggestionLine::Folded
            }
        })
        .collect()
}

/// Whether `line` is about a path `case` writes, or a folder above or below one.
fn is_of(line: &Line, case: &Case, sandbox: &Path) -> bool {
    case.tree().files().any(|file| {
        let file = sandbox.join(file);
        line.paths.iter().any(|path| file.starts_with(path) || path.starts_with(&file))
    })
}

#[cfg(test)]
mod tests {
    use fresher_core::{ByteSize, Sizes, SuggestionSection};

    use super::Line;

    const MIN: ByteSize = ByteSize::new(10);

    fn line(section: SuggestionSection, allocated: u64) -> Line {
        let size = ByteSize::new(allocated);
        Line { section, category: "trial.caches".into(), paths: Vec::new(), sizes: Sizes::complete(size, size) }
    }

    mod negative {
        use fresher_core::SuggestionSection::HeldBack;
        use fresher_sandbox::SuggestionLine::{Folded, Hidden, InView, Small};

        use super::super::shown;
        use super::{MIN, line};

        #[test]
        fn a_line_that_takes_nothing_is_hidden() {
            assert_eq!(shown(&[line(HeldBack, 0)], MIN), [Hidden]);
        }

        #[test]
        fn a_line_under_the_threshold_is_small() {
            assert_eq!(shown(&[line(HeldBack, 9), line(HeldBack, 10)], MIN), [Small, InView]);
        }

        #[test]
        fn the_sixth_large_line_is_folded() {
            let lines = [11, 12, 13, 14, 15, 16].map(|size| line(HeldBack, size));

            assert_eq!(shown(&lines, MIN), [Folded, InView, InView, InView, InView, InView]);
        }
    }

    mod positive {
        use fresher_core::SuggestionSection::{HeldBack, Step};
        use fresher_sandbox::SuggestionLine::InView;

        use super::super::shown;
        use super::{MIN, line};

        #[test]
        fn each_section_has_its_own_five_places() {
            let mut lines: Vec<_> = [12, 13, 14, 15, 16].map(|size| line(HeldBack, size)).into();
            lines.push(line(Step, 11));

            assert_eq!(shown(&lines, MIN), [InView; 6]);
        }
    }
}
