use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use fresher_core::{
    CategoryDescriptor, CategoryIcon, CategoryText, DETAIL_ARG, DangerLevel, DescriptorError, Dictionary,
    DictionaryError, Insight, LeftOutKind, Module, ModuleDescriptor, ModuleOutcome, Removal, STEP_ARGS, SettingKey,
    Text, TextKey, step_key,
};

use crate::ModuleRun;

/// The suffixes of a plural text: `<key>.one` and `<key>.other` stand for `<key>`.
const PLURAL_SUFFIXES: [&str; 2] = [".one", ".other"];

/// The arg of a step text that names the open app.
const STEP_SUBJECT: &str = "subject";

/// The last segment of the switch the settings schema adds for every module: `<module>.enabled`.
const ENABLED: &str = "enabled";

/// Whether a module's categories must be documented in the catalogue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Catalogue {
    /// Every category `<module>.<name>` has `<docs dir>/<module>-<name>.md` naming the same danger level.
    Required(PathBuf),
    /// A dev-only module (`demo`): no catalogue files.
    DevOnly,
}

/// One way a module breaks its contract.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ContractProblem {
    #[error("the descriptor is not valid: {0}")]
    Descriptor(DescriptorError),
    #[error("the dictionary is not valid: {0}")]
    Dictionary(DictionaryError),
    #[error("`{key}` has no text in the dictionary")]
    MissingText { key: String },
    #[error("category `{category}` names no icon")]
    NoIcon { category: String },
    #[error("category `{category}` has no catalogue file {}", .path.display())]
    MissingCatalogueFile { category: String, path: PathBuf },
    #[error("the catalogue file of `{category}` names the danger level {found:?}, the category has {expected:?}")]
    CatalogueDanger { category: String, expected: DangerLevel, found: Option<String> },
    #[error("`{key}` is in the dictionary but no descriptor key and no finding of the runs uses it")]
    UnusedText { key: String },
    #[error("the text of `{key}` names the placeholder `{arg}`, which a finding does not give")]
    MissingArg { key: String, arg: String },
    #[error("the removal of `{identity}` names a path no match reported, so the item can never be removed")]
    UnmatchedRemoval { identity: String },
    #[error("`{key}` is reported as a failure or a left-out reason but the descriptor does not declare it")]
    UndeclaredProblem { key: String },
    #[error("an item is left out in category `{category}`, which is not one of the module's own")]
    ForeignLeftOutCategory { category: String },
    #[error("the text of `{key}` names `{{detail}}`: a technical detail is shown only on request, never in a sentence")]
    DetailInSentence { key: String },
    #[error("the insight text `{key}` is not in the module's namespace")]
    ForeignInsightText { key: String },
    #[error("two insights of one run share the identity `{identity}`")]
    DuplicateInsight { identity: String },
    #[error("`{key}` has no text: a left-out reason that waits for a step titles its step")]
    MissingStep { key: String },
    #[error("the step text `{key}` names an arg other than `{{size}}` and `{{subject}}`")]
    StepArgs { key: String },
    #[error("the step text `{key}` names `{{subject}}`, but a left-out of its reason gives no subject")]
    StepWithoutSubject { key: String },
}

/// Every way `module` breaks the module contract: its descriptor validates; every category names an icon (not the
/// generic one, which only the core's own categories name) and has its six texts, every setting (`<module>.enabled`
/// included) its label and description and every declared problem and every choice (label and description) its text;
/// every left-out reason that waits for a step has its step text (`<reason>.step`), which names no arg but `{size}` and
/// `{subject}`; every key of its dictionary is in its namespace and no text names `{detail}`; with
/// [`Catalogue::Required`], every category has its catalogue file with the same danger level.
pub fn check_module_contract(module: &dyn Module, catalogue: &Catalogue) -> Vec<ContractProblem> {
    let descriptor = module.descriptor();
    let mut problems = Vec::new();
    let revalidated = ModuleDescriptor::new(
        descriptor.id(),
        descriptor.group(),
        descriptor.categories().to_vec(),
        descriptor.settings().to_vec(),
        descriptor.locales(),
    )
    .and_then(|revalidated| revalidated.with_problems(descriptor.problems().to_vec()))
    .and_then(|revalidated| revalidated.with_choices(descriptor.choices().to_vec()));
    if let Err(error) = revalidated {
        problems.push(ContractProblem::Descriptor(error));
    }
    let generic = descriptor.categories().iter().filter(|category| category.icon() == CategoryIcon::Generic);
    problems.extend(generic.map(|category| ContractProblem::NoIcon { category: category.id().as_str().into() }));
    match Dictionary::parse(descriptor.id().as_str(), descriptor.locales().en) {
        Ok(dictionary) => {
            let steps = step_keys(descriptor);
            let missing = descriptor_keys(descriptor).into_iter().filter(|key| texts_of(&dictionary, key).is_empty());
            problems.extend(missing.map(|key| {
                if steps.contains(&key) {
                    ContractProblem::MissingStep { key }
                } else {
                    ContractProblem::MissingText { key }
                }
            }));
            problems.extend(
                steps
                    .into_iter()
                    .filter(|key| !step_args_known(&dictionary, key))
                    .map(|key| ContractProblem::StepArgs { key }),
            );
            problems.extend(details_in_sentences(&dictionary));
        }
        Err(error) => problems.push(ContractProblem::Dictionary(error)),
    }
    if let Catalogue::Required(docs) = catalogue {
        problems.extend(descriptor.categories().iter().filter_map(|category| catalogue_problem(docs, category)));
    }
    problems
}

/// Fails the test with every problem [`check_module_contract`] finds.
pub fn assert_module_contract(module: &dyn Module, catalogue: &Catalogue) {
    let problems = check_module_contract(module, catalogue);
    assert!(problems.is_empty(), "module `{}` breaks its contract:{}", module.descriptor().id(), listed(&problems));
}

/// Every way the texts of `module` and the findings and insights of `runs` disagree: every key of the dictionary is a
/// descriptor key (a declared problem included) or appears in a finding (or a failure, or any text of an insight: its
/// title, summary, figure labels, part labels, details and effects, notes) of the runs and the titles of their
/// left-outs; every key a finding, a left-out's title or an insight uses has a text, and it gives every placeholder
/// that text names; an insight's key is in the module's namespace and two insights of one run never share an identity;
/// every failure and left-out reason of the runs is a declared problem, every left-out is in one of the module's
/// categories, and a left-out whose reason's step text names `{subject}` gives a subject. A plural text (`<key>.one`,
/// `<key>.other`) stands for `<key>`.
pub fn check_texts_used(module: &dyn Module, runs: &[ModuleRun]) -> Vec<ContractProblem> {
    let descriptor = module.descriptor();
    let dictionary = match Dictionary::parse(descriptor.id().as_str(), descriptor.locales().en) {
        Ok(dictionary) => dictionary,
        Err(error) => return vec![ContractProblem::Dictionary(error)],
    };
    let left_out_reasons: Vec<Text> =
        runs.iter().flat_map(|run| &run.left_out).map(|item| Text::new(item.reason.clone())).collect();
    let insight_texts: Vec<&Text> = runs.iter().flat_map(|run| &run.insights).flat_map(insight_texts).collect();
    let left_out_titles = runs.iter().flat_map(|run| &run.left_out).map(|item| &item.title);
    let texts: Vec<&Text> = runs
        .iter()
        .flat_map(run_texts)
        .chain(&left_out_reasons)
        .chain(left_out_titles)
        .chain(insight_texts.iter().copied())
        .collect();
    let mut used: BTreeSet<String> = descriptor_keys(descriptor).into_iter().collect();
    used.extend(texts.iter().map(|text| text.key().as_str().to_owned()));
    let mut problems: Vec<ContractProblem> = dictionary
        .keys()
        .map(TextKey::as_str)
        .filter(|key| !used.contains(*key) && !used.contains(singular(key)))
        .map(|key| ContractProblem::UnusedText { key: key.into() })
        .collect();
    let undeclared = runs
        .iter()
        .flat_map(problem_keys)
        .filter(|key| !descriptor.problems().contains(key))
        .map(|key| ContractProblem::UndeclaredProblem { key: key.as_str().into() });
    let foreign = runs
        .iter()
        .flat_map(|run| &run.left_out)
        .filter(|item| !descriptor.categories().iter().any(|category| category.id() == item.category))
        .map(|item| ContractProblem::ForeignLeftOutCategory { category: item.category.as_str().into() });
    let namespace = descriptor.id().as_str();
    let is_foreign = |text: &Text| text.key().namespace() != namespace;
    let foreign_texts = insight_texts
        .iter()
        .filter(|text| is_foreign(text))
        .map(|text| ContractProblem::ForeignInsightText { key: text.key().as_str().into() });
    let duplicates = runs.iter().flat_map(duplicate_insights);
    let without_subject = runs
        .iter()
        .flat_map(|run| &run.left_out)
        .filter(|item| item.subject.is_none() && descriptor.left_out_kind(&item.reason) == LeftOutKind::NeedsStep)
        .map(|item| step_key(&item.reason).as_str().to_owned())
        .filter(|key| names(&dictionary, key, STEP_SUBJECT))
        .map(|key| ContractProblem::StepWithoutSubject { key });
    let found = texts
        .into_iter()
        .filter(|text| !insight_texts.contains(text) || !is_foreign(text))
        .flat_map(|text| text_problems(&dictionary, text))
        .chain(undeclared)
        .chain(foreign)
        .chain(foreign_texts)
        .chain(duplicates)
        .chain(without_subject);
    for problem in found {
        if !problems.contains(&problem) {
            problems.push(problem);
        }
    }
    problems
}

/// The left-out reasons `module` declares (its problems named `<module>.left-out.<reason>`), split by their kind, each
/// part in the declared order: what a module test compares with the reasons it keeps for good, until time passes, until
/// the user does a step, because only an administrator can remove the item, or because the user locked it.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct LeftOutKinds {
    pub kept: Vec<String>,
    pub recent: Vec<String>,
    pub needs_step: Vec<String>,
    pub needs_administrator: Vec<String>,
    pub locked: Vec<String>,
}

/// The kinds of the left-out reasons of `module`.
pub fn left_out_kinds(module: &dyn Module) -> LeftOutKinds {
    let descriptor = module.descriptor();
    let prefix = format!("{}.left-out.", descriptor.id().as_str());
    let reasons = descriptor.problems().iter().filter_map(|key| Some((key, key.as_str().strip_prefix(&prefix)?)));
    let mut kinds = LeftOutKinds::default();
    for (key, name) in reasons {
        let part = match descriptor.left_out_kind(key) {
            LeftOutKind::Kept => &mut kinds.kept,
            LeftOutKind::Recent => &mut kinds.recent,
            LeftOutKind::NeedsStep => &mut kinds.needs_step,
            LeftOutKind::NeedsAdministrator => &mut kinds.needs_administrator,
            LeftOutKind::Locked => &mut kinds.locked,
        };
        part.push(name.to_owned());
    }
    kinds
}

/// Fails the test with every problem [`check_texts_used`] finds.
pub fn assert_texts_used(module: &dyn Module, runs: &[ModuleRun]) {
    let problems = check_texts_used(module, runs);
    assert!(problems.is_empty(), "the texts of module `{}` are wrong:{}", module.descriptor().id(), listed(&problems));
}

/// Every finding of `runs` whose removal names a path that no match of its run reported, any part of an item of
/// several paths included. The engine takes an item's removability from the matches its removal names; without one
/// the item needs an administrator (fail closed), so the app could never remove it.
pub fn check_removals_matched(runs: &[ModuleRun]) -> Vec<ContractProblem> {
    let unmatched = runs.iter().flat_map(|run| {
        run.findings.iter().filter(|finding| match finding.removal() {
            Removal::MoveToTrash(path) | Removal::EmptyFolder(path) => !run.matched.contains(path),
            Removal::MoveTogether(parts) => parts.all().iter().any(|part| !run.matched.contains(part)),
            Removal::ToolCommand(_) => false,
        })
    });
    unmatched.map(|finding| ContractProblem::UnmatchedRemoval { identity: finding.key().identity().into() }).collect()
}

/// The keys of the step texts a descriptor implies: `<reason>.step` of every left-out reason (a declared problem named
/// `<module>.left-out.<reason>`) that waits for a step.
fn step_keys(descriptor: &ModuleDescriptor) -> Vec<String> {
    let prefix = format!("{}.left-out.", descriptor.id().as_str());
    descriptor
        .problems()
        .iter()
        .filter(|key| key.as_str().starts_with(&prefix))
        .filter(|key| descriptor.left_out_kind(key) == LeftOutKind::NeedsStep)
        .map(|key| step_key(key).as_str().to_owned())
        .collect()
}

/// Whether the text of `key`, in any form, names `arg`.
fn names(dictionary: &Dictionary, key: &str, arg: &str) -> bool {
    forms(key).any(|form| dictionary.placeholders(&form).is_some_and(|args| args.contains(arg)))
}

/// Whether the step text of `key`, in every form, names only the args the engine gives a step.
fn step_args_known(dictionary: &Dictionary, key: &str) -> bool {
    forms(key).all(|form| dictionary.placeholders(&form).unwrap_or_default().iter().all(|arg| STEP_ARGS.contains(arg)))
}

/// The keys a descriptor implies: the six texts of every category, the label and description of every setting,
/// the `<module>.enabled` switch the settings schema adds included, every declared problem and the step text of every
/// left-out reason that waits for a step.
fn descriptor_keys(descriptor: &ModuleDescriptor) -> Vec<String> {
    let categories = descriptor
        .categories()
        .iter()
        .flat_map(|category| CategoryText::ALL.map(|text| category.text_key(text).as_str().to_owned()));
    let enabled = SettingKey::new(format!("{}.{ENABLED}", descriptor.id())).ok();
    let settings = enabled.into_iter().chain(descriptor.settings().iter().map(|setting| setting.key().clone()));
    let settings = settings.flat_map(|key| [key.label_key(), key.description_key()].map(|key| key.as_str().to_owned()));
    let problems = descriptor.problems().iter().map(|key| key.as_str().to_owned());
    let choices = descriptor
        .choices()
        .iter()
        .flat_map(|choice| [choice.label_key(descriptor.id()), choice.description_key(descriptor.id())])
        .map(|key| key.as_str().to_owned());
    categories.chain(settings).chain(problems).chain(choices).chain(step_keys(descriptor)).collect()
}

/// Every text of `dictionary` whose template names the detail arg.
fn details_in_sentences(dictionary: &Dictionary) -> Vec<ContractProblem> {
    let named = |key: &&TextKey| dictionary.placeholders(key.as_str()).is_some_and(|args| args.contains(DETAIL_ARG));
    dictionary.keys().filter(named).map(|key| ContractProblem::DetailInSentence { key: key.as_str().into() }).collect()
}

/// `key` and its plural forms.
fn forms(key: &str) -> impl Iterator<Item = String> {
    std::iter::once(key.to_owned()).chain(PLURAL_SUFFIXES.map(|suffix| format!("{key}{suffix}")))
}

/// The texts of `key`: the text itself, or its plural forms.
fn texts_of<'d>(dictionary: &'d Dictionary, key: &str) -> Vec<&'d str> {
    forms(key).filter_map(|form| dictionary.get(&form)).collect()
}

/// `key` without a plural suffix.
fn singular(key: &str) -> &str {
    PLURAL_SUFFIXES.iter().find_map(|suffix| key.strip_suffix(suffix)).unwrap_or(key)
}

/// The texts a run shows: every finding's title and reason, and the reason of a failure.
fn run_texts(run: &ModuleRun) -> impl Iterator<Item = &Text> {
    run.findings.iter().flat_map(|finding| [finding.title(), finding.reason()]).chain(failure(run))
}

/// Every text an insight shows, in the order the UI shows it.
fn insight_texts(insight: &Insight) -> Vec<&Text> {
    let figures = insight.figures().iter().map(|figure| &figure.label);
    let parts = insight.parts().iter().flat_map(|part| [&part.label, &part.detail, &part.effect]);
    [insight.title(), insight.summary()]
        .into_iter()
        .chain(insight.place())
        .chain(figures)
        .chain(parts)
        .chain(insight.notes())
        .collect()
}

/// One problem per identity that two insights of `run` share.
fn duplicate_insights(run: &ModuleRun) -> Vec<ContractProblem> {
    let mut seen = BTreeSet::new();
    let mut reported = BTreeSet::new();
    let repeated = run.insights.iter().map(Insight::identity).filter(|identity| !seen.insert(*identity));
    repeated
        .filter(|identity| reported.insert(*identity))
        .map(|identity| ContractProblem::DuplicateInsight { identity: identity.into() })
        .collect()
}

/// The problem keys a run reports: its failure's reason and every left-out's reason.
fn problem_keys(run: &ModuleRun) -> impl Iterator<Item = &TextKey> {
    failure(run).map(Text::key).into_iter().chain(run.left_out.iter().map(|item| &item.reason))
}

/// The reason of the run's failure, if it failed.
const fn failure(run: &ModuleRun) -> Option<&Text> {
    match &run.outcome {
        ModuleOutcome::Failed { reason } => Some(reason),
        ModuleOutcome::Completed | ModuleOutcome::Cancelled | ModuleOutcome::Unavailable { .. } => None,
    }
}

/// A text with no entry in the dictionary, or without an arg its text names.
fn text_problems(dictionary: &Dictionary, text: &Text) -> Vec<ContractProblem> {
    let key = text.key().as_str();
    if texts_of(dictionary, key).is_empty() {
        return vec![ContractProblem::MissingText { key: key.into() }];
    }
    let mut named = BTreeSet::new();
    for form in forms(key) {
        named.extend(dictionary.placeholders(&form).unwrap_or_default().into_iter().map(str::to_owned));
    }
    named
        .into_iter()
        .filter(|arg| !text.args().contains_key(arg))
        .map(|arg| ContractProblem::MissingArg { key: key.into(), arg })
        .collect()
}

/// What is wrong with the catalogue file of `category` in `docs`, if anything.
fn catalogue_problem(docs: &std::path::Path, category: &CategoryDescriptor) -> Option<ContractProblem> {
    let id = category.id();
    let file_name = format!("{}.md", id.as_str().replacen('.', "-", 1));
    let path = docs.join(file_name);
    let Ok(text) = fs::read_to_string(&path) else {
        return Some(ContractProblem::MissingCatalogueFile { category: id.as_str().into(), path });
    };
    let found = text.lines().find_map(|line| {
        let (_, after) = line.split_once("**Danger level:**")?;
        after.split_whitespace().next().map(str::to_owned)
    });
    (found.as_deref() != Some(danger_name(category.danger()))).then(|| ContractProblem::CatalogueDanger {
        category: id.as_str().into(),
        expected: category.danger(),
        found,
    })
}

/// The danger level as the catalogue writes it.
const fn danger_name(danger: DangerLevel) -> &'static str {
    match danger {
        DangerLevel::Safe => "Safe",
        DangerLevel::Low => "Low",
        DangerLevel::Medium => "Medium",
        DangerLevel::High => "High",
    }
}

/// The problems, one per line.
fn listed(problems: &[ContractProblem]) -> String {
    problems.iter().fold(String::new(), |mut out, problem| {
        let _ = write!(out, "\n  - {problem}");
        out
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use fresher_core::{
        ByteSize, CategoryDescriptor, DangerLevel, Figure, Insight, InsightPart, NewFinding, Parts, Removal, Subject,
        Text, TextKey,
    };

    use crate::run_module::sample::{CacheModule, TREE, en_with};
    use crate::{FixtureTree, ModuleRun, Ports, run_module};

    /// The catalogue file of `sample.caches` with `danger` on its danger line.
    fn catalogue_file(danger: &str) -> String {
        format!("# Caches\n\n**Danger level:** {danger} · **Rule:** `caches` · **Since:** 0.1.0\n")
    }

    /// A docs folder holding `sample-caches.md` with `content`, or nothing.
    fn docs(content: Option<&str>) -> FixtureTree {
        let tree = FixtureTree::from_toml_str("[[dir]]\npath = \"categories\"\n").unwrap();
        if let Some(content) = content {
            std::fs::write(tree.root().join("categories/sample-caches.md"), content).unwrap();
        }
        tree
    }

    fn runs(module: &CacheModule) -> Vec<ModuleRun> {
        let tree = FixtureTree::from_toml_str(TREE).unwrap();
        vec![run_module(module, &tree, &Ports::at(0)).unwrap()]
    }

    /// The run's first finding, removed together with `others`.
    fn together_with(run: &ModuleRun, others: Vec<PathBuf>) -> NewFinding {
        let first = &run.findings[0];
        let category = CategoryDescriptor::new(first.category(), first.danger());
        let Subject::Path(path) = first.subject().clone() else { unreachable!("a path finding") };
        let parts = Parts::new([vec![path.clone()], others].concat()).unwrap();
        NewFinding::new(
            &category,
            "together",
            Subject::Path(path),
            first.sizes(),
            first.title().clone(),
            first.reason().clone(),
            Removal::MoveTogether(parts),
        )
    }

    /// An insight called `identity` whose title is `title`; its summary and note are `sample.insight.summary` and
    /// `sample.insight.note`.
    fn insight_titled(identity: &str, title: &str) -> Insight {
        let text = |key: &str| Text::new(TextKey::new(key).unwrap());
        let (summary, note) = (text("sample.insight.summary"), text("sample.insight.note"));
        Insight::new(identity, text(title), summary, vec![], vec![], vec![note]).unwrap()
    }

    /// `en_with` the sample insight's summary, note and title texts, with `summary` as the summary's template.
    fn en_with_insight(summary: &str) -> &'static str {
        let en = format!(
            r#""sample.insight.title": "Title", "sample.insight.summary": "{summary}", "sample.insight.note": "Note""#
        );
        en_with(String::leak(en))
    }

    /// An insight using every kind of text: a title, a summary, a figure, a part and a note.
    fn full_insight() -> Insight {
        let text = |key: &str| Text::new(TextKey::new(key).unwrap());
        let figure = Figure { label: text("sample.insight.figure"), size: ByteSize::new(1) };
        let part = InsightPart {
            label: text("sample.insight.part.label"),
            size: ByteSize::new(1),
            detail: text("sample.insight.part.detail"),
            effect: text("sample.insight.part.effect"),
            danger: DangerLevel::Low,
            command: None,
        };
        let (title, summary, note) =
            (text("sample.insight.title"), text("sample.insight.summary"), text("sample.insight.note"));
        Insight::new("full", title, summary, vec![figure], vec![part], vec![note]).unwrap()
    }

    mod negative {
        use fresher_core::{
            DangerLevel, DescriptorError, DictionaryError, SettingDescriptor, SettingKey, SettingKind, SettingValue,
        };

        use super::{catalogue_file, docs, en_with_insight, insight_titled, runs, together_with};
        use crate::run_module::sample::{CacheModule, en_with};
        use crate::{Catalogue, ContractProblem, check_module_contract, check_removals_matched, check_texts_used};

        #[test]
        fn a_together_removal_with_an_unmatched_part_is_flagged() {
            let module = CacheModule::new();
            let mut run = runs(&module).remove(0);
            let together = together_with(&run, vec!["/nowhere/layer".into()]);
            run.findings = vec![together];

            let problems = check_removals_matched(&[run]);

            assert!(matches!(problems.as_slice(), [ContractProblem::UnmatchedRemoval { .. }]), "{problems:?}");
        }

        #[test]
        fn a_path_removal_without_a_match_is_flagged() {
            let module = CacheModule::new();
            let mut run = runs(&module).remove(0);
            run.matched.clear();

            let problems = check_removals_matched(&[run]);

            assert_eq!(problems.len(), 2);
            assert!(problems.iter().all(|problem| matches!(problem, ContractProblem::UnmatchedRemoval { .. })));
            assert!(problems[0].to_string().contains("can never be removed"), "{}", problems[0]);
        }

        #[test]
        fn the_contract_fails_for_a_category_without_its_text() {
            let en = r#"{
                "sample.caches.name": "Caches", "sample.caches.line": "Kept files", "sample.caches.what": "Files.",
                "sample.caches.made-by": "Apps."
            }"#;

            let problems = check_module_contract(&CacheModule::with_dictionary(en), &Catalogue::DevOnly);

            assert_eq!(
                problems,
                [
                    ContractProblem::MissingText { key: "sample.caches.if-removed".into() },
                    ContractProblem::MissingText { key: "sample.caches.comes-back".into() },
                    ContractProblem::MissingText { key: "sample.enabled.label".into() },
                    ContractProblem::MissingText { key: "sample.enabled.description".into() },
                ]
            );
        }

        #[test]
        fn a_module_category_without_an_icon_fails_the_contract() {
            let problems = check_module_contract(&CacheModule::new().without_icon(), &Catalogue::DevOnly);

            assert_eq!(problems, [ContractProblem::NoIcon { category: "sample.caches".into() }]);
            assert_eq!(problems[0].to_string(), "category `sample.caches` names no icon");
        }

        #[test]
        fn a_category_without_its_line_fails_the_contract() {
            let en = crate::run_module::sample::EN.replace(r#""sample.caches.line": "Kept files","#, "");

            let problems = check_module_contract(&CacheModule::with_dictionary(String::leak(en)), &Catalogue::DevOnly);

            assert_eq!(problems, [ContractProblem::MissingText { key: "sample.caches.line".into() }]);
        }

        #[test]
        fn the_contract_fails_without_the_texts_of_the_enabled_switch() {
            let en = r#"{
                "sample.caches.name": "Caches", "sample.caches.line": "Kept files", "sample.caches.what": "Files.",
                "sample.caches.made-by": "Apps.", "sample.caches.if-removed": "Rebuilt.",
                "sample.caches.comes-back": "Yes.",
                "sample.enabled.label": "Sample"
            }"#;

            let problems = check_module_contract(&CacheModule::with_dictionary(en), &Catalogue::DevOnly);

            assert_eq!(problems, [ContractProblem::MissingText { key: "sample.enabled.description".into() }]);
        }

        #[test]
        fn the_contract_fails_for_a_setting_without_its_label() {
            let key = SettingKey::new("sample.deep").unwrap();
            let setting = SettingDescriptor::new(key, SettingKind::Switch, SettingValue::Switch(false)).unwrap();
            let module = CacheModule::with_settings(crate::run_module::sample::EN, vec![setting]);

            let problems = check_module_contract(&module, &Catalogue::DevOnly);

            assert_eq!(
                problems,
                [
                    ContractProblem::MissingText { key: "sample.deep.label".into() },
                    ContractProblem::MissingText { key: "sample.deep.description".into() },
                ]
            );
        }

        #[test]
        fn the_contract_fails_for_a_key_outside_the_namespace() {
            let en = r#"{ "docker.images.name": "Images" }"#;

            let problems = check_module_contract(&CacheModule::with_dictionary(en), &Catalogue::DevOnly);

            let outside = DictionaryError::OutsideNamespace { key: "docker.images.name".into() };
            assert_eq!(problems, [ContractProblem::Dictionary(outside.clone())]);
            assert_eq!(
                check_texts_used(&CacheModule::with_dictionary(en), &[]),
                [ContractProblem::Dictionary(outside)]
            );
        }

        #[test]
        fn the_contract_fails_for_a_category_without_its_catalogue_file() {
            let docs = docs(None);
            let catalogue = Catalogue::Required(docs.root().join("categories"));

            let problems = check_module_contract(&CacheModule::new(), &catalogue);

            let path = docs.root().join("categories/sample-caches.md");
            assert_eq!(problems, [ContractProblem::MissingCatalogueFile { category: "sample.caches".into(), path }]);
        }

        #[test]
        fn the_contract_fails_when_the_catalogue_names_another_danger_level() {
            for (content, found) in [(catalogue_file("Medium"), Some("Medium")), ("# Caches\n".into(), None)] {
                let docs = docs(Some(&content));
                let catalogue = Catalogue::Required(docs.root().join("categories"));

                let problems = check_module_contract(&CacheModule::new(), &catalogue);

                let expected = ContractProblem::CatalogueDanger {
                    category: "sample.caches".into(),
                    expected: DangerLevel::Low,
                    found: found.map(String::from),
                };
                assert_eq!(problems, [expected]);
            }
        }

        #[test]
        fn an_insight_text_without_a_dictionary_entry_is_missing() {
            let module = CacheModule::new().describing(vec![insight_titled("one", "sample.insight.title")]);

            let problems = check_texts_used(&module, &runs(&module));

            let missing = |key: &str| ContractProblem::MissingText { key: key.into() };
            assert_eq!(
                problems,
                [missing("sample.insight.title"), missing("sample.insight.summary"), missing("sample.insight.note")]
            );
        }

        #[test]
        fn an_insight_text_of_another_namespace_is_foreign() {
            let module = CacheModule::with_dictionary(en_with_insight("Summary"))
                .describing(vec![insight_titled("one", "other.insight.title")]);

            let problems = check_texts_used(&module, &runs(&module));

            let unused = ContractProblem::UnusedText { key: "sample.insight.title".into() };
            let foreign = ContractProblem::ForeignInsightText { key: "other.insight.title".into() };
            assert_eq!(problems, [unused, foreign]);
            assert!(problems[1].to_string().contains("not in the module's namespace"), "{}", problems[1]);
        }

        #[test]
        fn an_insight_text_missing_a_placeholder_is_reported() {
            let module = CacheModule::with_dictionary(en_with_insight("{size} described"))
                .describing(vec![insight_titled("one", "sample.insight.title")]);

            let problems = check_texts_used(&module, &runs(&module));

            let arg = ContractProblem::MissingArg { key: "sample.insight.summary".into(), arg: "size".into() };
            assert_eq!(problems, [arg]);
        }

        #[test]
        fn two_insights_with_one_identity_are_a_problem() {
            let (one, again) =
                (insight_titled("one", "sample.insight.title"), insight_titled("one", "sample.insight.title"));
            let module =
                CacheModule::with_dictionary(en_with_insight("Summary")).describing(vec![one, again.clone(), again]);

            let problems = check_texts_used(&module, &runs(&module));

            assert_eq!(problems, [ContractProblem::DuplicateInsight { identity: "one".into() }]);
            assert!(problems[0].to_string().contains("share the identity `one`"), "{}", problems[0]);
        }

        #[test]
        fn an_unused_key_fails() {
            let en = r#"{
                "sample.caches.name": "Caches", "sample.caches.line": "Kept files", "sample.caches.what": "Files.",
                "sample.caches.made-by": "Apps.", "sample.caches.if-removed": "Rebuilt.",
                "sample.caches.comes-back": "Yes.",
                "sample.item.title": "{name}", "sample.item.reason": "Named Caches.", "sample.item.old": "Unused."
            }"#;
            let module = CacheModule::with_dictionary(en);

            let problems = check_texts_used(&module, &runs(&module));

            assert_eq!(problems, [ContractProblem::UnusedText { key: "sample.item.old".into() }]);
        }

        #[test]
        fn a_missing_placeholder_arg_fails() {
            let en = r#"{
                "sample.caches.name": "Caches", "sample.caches.line": "Kept files", "sample.caches.what": "Files.",
                "sample.caches.made-by": "Apps.", "sample.caches.if-removed": "Rebuilt.",
                "sample.caches.comes-back": "Yes.",
                "sample.item.title": "{name}", "sample.item.reason": "Named Caches, {size}."
            }"#;
            let module = CacheModule::with_dictionary(en);

            let problems = check_texts_used(&module, &runs(&module));

            assert_eq!(
                problems,
                [ContractProblem::MissingArg { key: "sample.item.reason".into(), arg: "size".into() }]
            );
        }

        #[test]
        fn a_finding_key_without_a_text_fails() {
            let module = CacheModule::failing().declaring(&["sample.error.broken"]);

            let problems = check_texts_used(&module, &runs(&module));

            assert_eq!(problems, [ContractProblem::MissingText { key: "sample.error.broken".into() }]);
        }

        #[test]
        fn an_undeclared_failure_breaks_the_contract() {
            let en = en_with(r#""sample.error.broken": "The sample broke. Scan again.""#);
            let module = CacheModule::with_dictionary(en).that_fails();

            let problems = check_texts_used(&module, &runs(&module));

            assert_eq!(problems, [ContractProblem::UndeclaredProblem { key: "sample.error.broken".into() }]);
        }

        #[test]
        fn an_undeclared_left_out_breaks_the_contract() {
            let en = en_with(r#""sample.left-out.open": "The app is open. Quit it, then scan again.""#);
            let module = CacheModule::with_dictionary(en).leaving_out("sample.left-out.open");

            let problems = check_texts_used(&module, &runs(&module));

            assert_eq!(problems, [ContractProblem::UndeclaredProblem { key: "sample.left-out.open".into() }]);
        }

        #[test]
        fn a_left_out_in_a_category_not_the_modules_breaks_the_contract() {
            let en = en_with(r#""sample.left-out.open": "The app is open. Quit it, then scan again.""#);
            let foreign = fresher_core::CategoryId::new(fresher_core::ModuleId::new("other").unwrap(), "other.caches");
            let module = CacheModule::with_dictionary(en)
                .declaring(&["sample.left-out.open"])
                .leaving_out("sample.left-out.open")
                .in_category(foreign.unwrap());

            let problems = check_texts_used(&module, &runs(&module));

            assert_eq!(problems, [ContractProblem::ForeignLeftOutCategory { category: "other.caches".into() }]);
        }

        #[test]
        fn a_declared_problem_without_a_text_breaks_the_contract() {
            let module = CacheModule::new().declaring(&["sample.left-out.open"]);

            let problems = check_module_contract(&module, &Catalogue::DevOnly);

            assert_eq!(
                problems,
                [
                    ContractProblem::MissingText { key: "sample.left-out.open".into() },
                    ContractProblem::MissingStep { key: "sample.left-out.open.step".into() },
                ]
            );
        }

        #[test]
        fn a_reason_waiting_for_a_step_without_its_step_text_breaks_the_contract() {
            let en = en_with(r#""sample.left-out.open": "The app is open. Quit it, then scan again.""#);
            let module = CacheModule::with_dictionary(en).declaring(&["sample.left-out.open"]);

            let problems = check_module_contract(&module, &Catalogue::DevOnly);

            assert_eq!(problems, [ContractProblem::MissingStep { key: "sample.left-out.open.step".into() }]);
            assert!(problems[0].to_string().contains("titles its step"), "{}", problems[0]);
        }

        #[test]
        fn a_step_text_naming_another_arg_breaks_the_contract() {
            let en = en_with(
                r#""sample.left-out.open": "The app is open. Quit it, then scan again.",
                "sample.left-out.open.step": "Quit {name} to free {size}""#,
            );
            let module = CacheModule::with_dictionary(en).declaring(&["sample.left-out.open"]);

            let problems = check_module_contract(&module, &Catalogue::DevOnly);

            assert_eq!(problems, [ContractProblem::StepArgs { key: "sample.left-out.open.step".into() }]);
        }

        #[test]
        fn a_step_text_naming_the_subject_of_a_left_out_without_one_breaks_the_contract() {
            let en = en_with(
                r#""sample.left-out.open": "The app is open. Quit it, then scan again.",
                "sample.left-out.open.step": "Quit {subject} to free {size}""#,
            );
            let module = CacheModule::with_dictionary(en)
                .declaring(&["sample.left-out.open"])
                .leaving_out("sample.left-out.open");

            let problems = check_texts_used(&module, &runs(&module));

            assert_eq!(problems, [ContractProblem::StepWithoutSubject { key: "sample.left-out.open.step".into() }]);
        }

        #[test]
        fn a_template_naming_the_detail_breaks_the_contract() {
            let en = en_with(r#""sample.error.broken": "The sample broke: {detail}""#);
            let module = CacheModule::with_dictionary(en).declaring(&["sample.error.broken"]);

            let problems = check_module_contract(&module, &Catalogue::DevOnly);

            assert_eq!(problems, [ContractProblem::DetailInSentence { key: "sample.error.broken".into() }]);
            assert!(problems[0].to_string().contains("{detail}"), "{}", problems[0]);
        }

        #[test]
        fn problems_read_plainly() {
            let problem =
                ContractProblem::Descriptor(DescriptorError::DuplicateCategory { id: "sample.caches".into() });

            assert_eq!(problem.to_string(), "the descriptor is not valid: category `sample.caches` is listed twice");
        }

        #[test]
        fn the_contract_fails_for_a_choice_without_its_label() {
            let en = en_with(r#""sample.choice.keep.description": "Keeps the caches.""#);
            let module = CacheModule::with_dictionary(en).choosing("keep");

            let problems = check_module_contract(&module, &Catalogue::DevOnly);

            assert_eq!(problems, [ContractProblem::MissingText { key: "sample.choice.keep.label".into() }]);
        }
    }

    mod positive {
        use super::together_with;
        use super::{catalogue_file, docs, full_insight, runs};
        use crate::run_module::sample::{CacheModule, en_with};
        use crate::{
            Catalogue, assert_module_contract, assert_texts_used, check_module_contract, check_removals_matched,
            check_texts_used, left_out_kinds,
        };

        #[test]
        fn a_together_removal_of_matched_parts_is_not_flagged() {
            let module = CacheModule::new();
            let mut run = runs(&module).remove(0);
            let first = run.findings[0].subject().clone();
            let others: Vec<_> = run
                .matched
                .iter()
                .filter(|path| first != fresher_core::Subject::Path((*path).clone()))
                .cloned()
                .collect();
            assert!(!others.is_empty(), "the sample tree matches more than one path");
            let together = together_with(&run, others);
            run.findings = vec![together];

            assert_eq!(check_removals_matched(&[run]), []);
        }

        #[test]
        fn an_insight_s_texts_count_as_used() {
            let en = en_with(
                r#""sample.insight.title": "T", "sample.insight.summary": "S", "sample.insight.note": "N",
                "sample.insight.figure": "F", "sample.insight.part.label": "L",
                "sample.insight.part.detail": "D", "sample.insight.part.effect.one": "one",
                "sample.insight.part.effect.other": "many""#,
            );
            let module = CacheModule::with_dictionary(en).describing(vec![full_insight()]);

            assert_eq!(check_texts_used(&module, &runs(&module)), []);
        }

        #[test]
        fn a_complete_module_keeps_its_contract() {
            let docs = docs(Some(&catalogue_file("Low")));
            let module = CacheModule::new();

            assert_module_contract(&module, &Catalogue::Required(docs.root().join("categories")));
            assert_module_contract(&module, &Catalogue::DevOnly);
            assert_texts_used(&module, &runs(&module));
            assert_eq!(check_removals_matched(&runs(&module)), []);
        }

        #[test]
        fn a_module_with_icons_and_lines_passes() {
            let module = CacheModule::new();

            assert_eq!(module.descriptor_icon(), fresher_core::CategoryIcon::Cache);
            assert_eq!(check_module_contract(&module, &Catalogue::DevOnly), []);
        }

        #[test]
        fn a_choice_text_no_run_uses_is_not_unused() {
            let en =
                en_with(r#""sample.choice.keep.label": "Keep", "sample.choice.keep.description": "Keeps the caches.""#);
            let module = CacheModule::with_dictionary(en).choosing("keep");

            assert_module_contract(&module, &Catalogue::DevOnly);
            assert_eq!(check_texts_used(&module, &runs(&module)), []);
        }

        #[test]
        fn a_declared_failure_text_no_run_hits_is_not_unused() {
            let en = en_with(r#""sample.error.broken": "The sample broke. Scan again.""#);
            let module = CacheModule::with_dictionary(en).declaring(&["sample.error.broken"]);

            assert_module_contract(&module, &Catalogue::DevOnly);
            assert_eq!(check_texts_used(&module, &runs(&module)), []);
        }

        #[test]
        fn a_declared_left_out_is_used() {
            let en = en_with(
                r#""sample.left-out.open": "The app is open. Quit it, then scan again.",
                "sample.left-out.open.step": "Quit the app to free {size}""#,
            );
            let module = CacheModule::with_dictionary(en).declaring(&["sample.left-out.open"]);
            let module = module.leaving_out("sample.left-out.open");

            assert_module_contract(&module, &Catalogue::DevOnly);
            assert_eq!(check_texts_used(&module, &runs(&module)), []);
        }

        #[test]
        fn a_step_text_naming_the_subject_passes_when_the_left_out_gives_one() {
            let en = en_with(
                r#""sample.left-out.open": "The app is open. Quit it, then scan again.",
                "sample.left-out.open.step": "Quit {subject} to free {size}""#,
            );
            let module = CacheModule::with_dictionary(en)
                .declaring(&["sample.left-out.open"])
                .leaving_out("sample.left-out.open")
                .about("Xcode");

            assert_module_contract(&module, &Catalogue::DevOnly);
            assert_eq!(check_texts_used(&module, &runs(&module)), []);
        }

        #[test]
        fn a_reason_kept_for_good_needs_no_step_text() {
            let en = en_with(r#""sample.left-out.current": "This is the version you use.""#);
            let module = CacheModule::with_dictionary(en)
                .declaring(&["sample.left-out.current"])
                .keeping(&["sample.left-out.current"]);

            assert_module_contract(&module, &Catalogue::DevOnly);
        }

        #[test]
        fn left_out_reasons_are_split_by_kind_and_failures_left_aside() {
            let module = CacheModule::with_dictionary(en_with(r#""sample.left-out.open": "Open.""#))
                .declaring(&["sample.error.failed", "sample.left-out.open", "sample.left-out.current"])
                .keeping(&["sample.left-out.current"]);

            assert_eq!(
                left_out_kinds(&module),
                crate::LeftOutKinds {
                    kept: vec!["current".into()],
                    needs_step: vec!["open".into()],
                    ..crate::LeftOutKinds::default()
                }
            );
        }

        #[test]
        fn a_plural_text_stands_for_its_key() {
            let en = r#"{
                "sample.caches.name": "Caches", "sample.caches.line": "Kept files", "sample.caches.what": "Files.",
                "sample.caches.made-by": "Apps.", "sample.caches.if-removed": "Rebuilt.",
                "sample.caches.comes-back": "Yes.",
                "sample.item.title.one": "{name}", "sample.item.title.other": "{name}s", "sample.item.reason": "Caches."
            }"#;
            let module = CacheModule::with_dictionary(en);

            assert_eq!(check_texts_used(&module, &runs(&module)), []);
        }
    }
}
