//! What Suggestions shows, summed per section: the lines each section draws and their allocated sizes, from the
//! findings the app holds back or cannot remove, what the modules left out and described, and the scan's coverage.
//! Nothing here is in `found`.

use std::collections::BTreeMap;
use std::path::Path;

use fresher_core::{
    Access, ByteSize, Capability, Coverage, Finding, Insight, InsightSection, LeftOutCount, LeftOutKind, ModuleId,
    Removability, Sizes, Subject, SuggestionSection, SuggestionTotal, SuggestionsTotal,
};

use crate::results::{add, is_held};
use crate::settings::Ignored;

/// Every section of `sections` together: the lines and the sizes added, the weakest completeness winning.
pub(crate) fn together(sections: &[SuggestionTotal]) -> SuggestionsTotal {
    sections.iter().fold(SuggestionsTotal::ZERO, |sum, total| SuggestionsTotal {
        lines: sum.lines.saturating_add(total.lines),
        sizes: add(sum.sizes, total.sizes),
    })
}

/// What one module left out and described in the last scan, as its `ModuleFinished` published it: in memory only.
#[derive(Clone, Debug)]
pub(crate) struct Described {
    pub(crate) module: ModuleId,
    pub(crate) left_out: Vec<LeftOutCount>,
    pub(crate) insights: Vec<Insight>,
}

/// The sections of Suggestions with a line, in order. `shown` are the findings the user sees (neither ignored nor
/// withheld); `described` what each module left out and described, of which the ignore lists leave out what they hide;
/// `coverage` the scan's, when it is known.
pub(crate) fn totals<'a>(
    shown: impl Iterator<Item = &'a Finding>,
    described: &[Described],
    ignored: &Ignored,
    coverage: Option<&Coverage>,
) -> Vec<SuggestionTotal> {
    let mut sections = Sections::default();
    let mut about_paths: Vec<(&Path, &Finding, bool)> = Vec::new();
    for finding in shown {
        let removability = finding.removability();
        let held_back = removability.is_removable() && is_held(finding);
        if !removability.is_removable() {
            sections.add_only_you(removability, finding.finding().sizes());
        }
        match (finding.finding().subject(), held_back) {
            (Subject::Path(path), _) => about_paths.push((path, finding, held_back)),
            (Subject::External { .. }, true) => sections.add(SuggestionSection::HeldBack, 1, finding.finding().sizes()),
            (Subject::External { .. }, false) => {}
        }
    }
    sections.add_held(about_paths);
    for module in described.iter().filter(|module| !ignored.hidden_modules.contains(&module.module)) {
        for count in module.left_out.iter().filter(|count| !ignored.hides_category(count.category)) {
            match count.kind {
                LeftOutKind::Kept => {}
                LeftOutKind::Recent => sections.add(SuggestionSection::HeldBack, 1, count.sizes),
                LeftOutKind::NeedsStep => sections.add(SuggestionSection::Step, 1, count.sizes),
                LeftOutKind::NeedsAdministrator => sections.add_only_you(Removability::NeedsAdministrator, count.sizes),
                LeftOutKind::Locked => sections.add_only_you(Removability::Locked, count.sizes),
            }
        }
        for insight in &module.insights {
            let section = match insight.section() {
                InsightSection::Tool => SuggestionSection::Tool,
                InsightSection::Holder => SuggestionSection::Holder,
            };
            sections.add(section, 1, Sizes::complete(insight.size(), insight.size()));
        }
    }
    let steps = coverage.map_or(0, coverage_steps);
    sections.add(SuggestionSection::Step, u32::try_from(steps).unwrap_or(u32::MAX), Sizes::ZERO);
    sections.finish()
}

/// The steps that would open what the scan did not see, one per capability as Suggestions draws them: the places not
/// entered, then the capabilities that unlock unreadable folders, each counted once. A tool's (it has no step of its
/// own) and one the scan recorded as not needed on this Mac are no step.
fn coverage_steps(coverage: &Coverage) -> usize {
    let mut seen: Vec<(Capability, Option<Access>)> =
        coverage.not_entered.iter().map(|not_entered| (not_entered.capability, Some(not_entered.access))).collect();
    for capability in coverage.unreadable.iter().filter_map(|count| count.unlocked_by) {
        if !seen.iter().any(|(known, _)| *known == capability) {
            seen.push((capability, None));
        }
    }
    seen.iter()
        .filter(|(capability, access)| {
            !matches!(capability, Capability::Tool(_)) && *access != Some(Access::NotApplicable)
        })
        .count()
}

/// The sums so far, per section, and the reasons of Only you with their sizes.
#[derive(Default)]
struct Sections {
    totals: BTreeMap<SuggestionSection, SuggestionTotal>,
    only_you: BTreeMap<Removability, Sizes>,
}

impl Sections {
    fn add(&mut self, section: SuggestionSection, lines: u32, sizes: Sizes) {
        let total = self.totals.entry(section).or_insert(SuggestionTotal { section, lines: 0, sizes: Sizes::ZERO });
        total.lines = total.lines.saturating_add(lines);
        total.sizes = add(total.sizes, sizes);
    }

    /// One more thing the app cannot remove for `removability`: each reason is one line, whatever adds to it.
    fn add_only_you(&mut self, removability: Removability, sizes: Sizes) {
        let total = self.only_you.entry(removability).or_insert(Sizes::ZERO);
        *total = add(*total, sizes);
    }

    /// Adds the held-back findings of `entries`, the shown findings about a path each with whether it is held back,
    /// each one line, without counting a byte twice: a held finding at or below another of them adds its line but not
    /// its size (what holds it already counts it, in "can be freed", Only you or Held back), and one that holds others
    /// adds its size less that of the outermost of them not held back (offered or not removable, counted there).
    fn add_held(&mut self, mut entries: Vec<(&Path, &Finding, bool)>) {
        // Paths order by their components, so what a path holds comes right after it.
        entries.sort_unstable_by(|a, b| a.0.cmp(b.0).then(a.1.id().cmp(&b.1.id())));
        // The outermost finding of the current subtree, the size it adds when it is held, and the outermost finding
        // not held back inside it.
        let mut top: Option<(&Path, Option<Sizes>)> = None;
        let mut inner: Option<&Path> = None;
        for (path, finding, held_back) in entries {
            if held_back {
                self.add(SuggestionSection::HeldBack, 1, Sizes::ZERO);
            }
            let sizes = finding.finding().sizes();
            let Some((_, adds)) = top.as_mut().filter(|(outer, _)| path.starts_with(outer)) else {
                self.flush(top.take());
                inner = None;
                top = Some((path, held_back.then_some(sizes)));
                continue;
            };
            if !held_back
                && let Some(adds) = adds
                && !inner.is_some_and(|inner| path.starts_with(inner))
            {
                *adds = less(*adds, sizes);
                inner = Some(path);
            }
        }
        self.flush(top);
    }

    /// Adds the size of `top` when it is held back, less what it holds that is counted elsewhere.
    fn flush(&mut self, top: Option<(&Path, Option<Sizes>)>) {
        if let Some((_, Some(sizes))) = top {
            self.add(SuggestionSection::HeldBack, 0, sizes);
        }
    }

    /// The sections with a line, in order; Only you has one line per reason.
    fn finish(mut self) -> Vec<SuggestionTotal> {
        for sizes in std::mem::take(&mut self.only_you).into_values() {
            self.add(SuggestionSection::OnlyYou, 1, sizes);
        }
        self.totals.into_values().filter(|total| total.lines > 0).collect()
    }
}

/// `total` less `part`, each figure at least zero; the weakest completeness wins.
fn less(total: Sizes, part: Sizes) -> Sizes {
    let minus = |a: ByteSize, b: ByteSize| ByteSize::new(a.bytes().saturating_sub(b.bytes()));
    Sizes {
        logical: minus(total.logical, part.logical),
        allocated: minus(total.allocated, part.allocated),
        reclaimable: minus(total.reclaimable, part.reclaimable),
        completeness: total.completeness.max(part.completeness),
    }
}
