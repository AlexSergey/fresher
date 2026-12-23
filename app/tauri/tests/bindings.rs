//! The TypeScript types of the IPC, generated from the core's Rust types into `app/ui/src/ipc/bindings.generated.ts`.
//!
//! The file is the output of `ts-rs` as it is: one declaration per type, in the order of `declarations()`, each with
//! its doc comment. `Prettier` and `ESLint` skip `*.generated.ts`, so the test compares the file byte for byte, with no
//! formatter in between. `UPDATE_BINDINGS=1 cargo nextest run -p fresher-app --test bindings` rewrites it; the diff
//! is reviewed before commit, like a golden file.

// Helpers of an integration test are test code too; `cfg(test)` lets Clippy's in-test allowances apply to them.
#[cfg(test)]
mod support {
    use std::path::PathBuf;

    use fresher_core::growth::{CategoryGrowth, Direction, GrownItem, GrownKind, GrownSince, Growth, Moved};
    use fresher_core::history::{
        CategoryChange, CategorySeries, ComparisonNote, DiskChange, Finding as HistoryFinding, FindingSubject, History,
        HistoryProblem, HistoryScan, Link, Pattern, PlaceChange, ScanComparison, ScanPair, SeriesChange, SeriesValue,
    };
    use fresher_core::{Acceptance, AgreementView, OnboardingView};
    use fresher_core::{
        Access, AccessStatus, ActionKind, AppInfo, Availability, BlockedReason, Build, BuildFlags, ByteSize,
        Capability, CapabilityState, CategoryDescriptor, CategoryIcon, CategoryId, CategoryInfo, CategoryPick,
        CategoryTotal, ChildOrder, ChoiceInfo, CleanupDetail, CleanupId, CleanupItemRef, CleanupItemView,
        CleanupPlanView, CleanupReport, CleanupSelection, CleanupSummary, CleanupsPage, CleanupsQuery, CommandError,
        Completeness, Confirmation, Coverage, DangerLevel, Dictionary, Ended, EngineStatus, Event, Figure, Finding,
        FindingId, FindingKey, FindingOrder, FindingSet, FindingsPage, FindingsQuery, GuardedFolder, HiddenBy,
        HiddenModule, HighLevel, Hold, IdOf, IgnoreTarget, IgnoredCount, IgnoredEntry, Insight, InsightPart,
        InsightSection, ItemOutcome, ItemProgress, ItemReport, ItemStage, LastScan, LeftOut, LeftOutCount,
        LeftOutEntry, LeftOutKind, Locale, Method, ModuleGroup, ModuleId, ModuleInfo, ModuleOutcome, Need, NeedKind,
        NodeId, NodeInfo, NodeKind, NodePage, NotEntered, NotScanned, Operation, OutcomeCounts, Overview, OwnData,
        PlanGroup, PlanId, PlanItemView, PlanSummary, PutBackItem, PutBackOutcome, PutBackReport, PutBackRequest,
        RecordedOutcome, Refusal, Removability, Removal, ScanId, ScanKind, ScanOutcome, SettingDescriptor,
        SettingEffect, SettingGroup, SettingKey, SettingKind, SettingProblem, SettingUpdate, SettingValue,
        SettingsFile, SettingsView, ShownCommand, Simulated, Sizes, SkipCode, SkipReason, StateId, Subject,
        SuggestionSection, SuggestionTotal, SuggestionsTotal, Text, TextArg, TextKey, Timestamp, ToolCommand, ToolId,
        TrashLine, TrashState, TrashView, Unit, Unreadable, UnreadableCount, UnreadablePlace, UnremovableTotal,
        VolumeKind,
    };
    use fresher_core::{
        AppDetail, AppId, AppOffer, AppSummary, AppsQuery, AppsView, ChoiceView, FootprintItem, FootprintKind,
        KeptItem, KeptReason, NotOffered, PartSizes, UninstallChoice, UnusedFor,
    };
    use fresher_core::{
        AppRef, CategoryShare, Descent, MapPart, MapPhase, MapPlace, MeaningGroup, MountKind, PartKind, PlaceName,
        PlaceRow, PlaceShare, PlaceView, RemainderReason, StorageMap, SummaryKind, SummaryPart, VolumeMap,
    };
    use fresher_core::{CheckDifference, CheckFailure, FoldedPart, FullScanReason, JournalGap, ScanPhases, ScanStats};
    use fresher_core::{
        Chip, Diagnostics, FailureKind, PreviousExit, ProblemKind, RecentProblem, RecentProblems, ReportId,
        ReportPaths, ReportPreview, ReportSaved, SessionLogState,
    };
    use fresher_core::{
        FolderRow, FoldersPage, FoldersQuery, ItemKind, KindCount, LargestPage, LargestQuery, LargestRow,
        LargestScreen, LeftFor, Offer, OwnPlace, OwnRow, PlaceCount, Unchanged, Withheld,
    };
    use fresher_sandbox::{AppState, DemoOutcome, DemoPlay, DemoWindow, NameMatch, Role, Scenario, Step, Target, Wait};
    use ts_rs::{Config, TS};

    /// One exported type: its TypeScript name, its declaration and the names of the types it refers to.
    pub(crate) struct Declaration {
        pub(crate) name: String,
        pub(crate) text: String,
        pub(crate) dependencies: Vec<String>,
    }

    fn declaration<T: TS + 'static>(config: &Config) -> Declaration {
        let text = format!("{}export {}", T::docs().unwrap_or_default(), T::decl(config));
        let dependencies = T::dependencies(config).into_iter().map(|dependency| dependency.ts_name).collect();
        Declaration { name: T::name(config), text, dependencies }
    }

    /// Every type the IPC carries: the events, the commands' inputs and outputs, the refusal, and all they contain; the
    /// disk state's and the cleanups' types too, before a command returns them.
    pub(crate) fn declarations() -> Vec<Declaration> {
        let config = Config::new();
        let mut declarations = vec![
            declaration::<AppInfo>(&config),
            declaration::<BuildFlags>(&config),
            declaration::<LargestScreen>(&config),
            declaration::<Build>(&config),
            declaration::<Simulated>(&config),
            declaration::<Event>(&config),
            declaration::<Refusal>(&config),
            declaration::<CommandError>(&config),
            declaration::<Overview>(&config),
            declaration::<EngineStatus>(&config),
            declaration::<Operation>(&config),
            declaration::<LastScan>(&config),
            declaration::<IgnoredCount>(&config),
            declaration::<HiddenModule>(&config),
            declaration::<HiddenBy>(&config),
            declaration::<IgnoreTarget>(&config),
            declaration::<IgnoredEntry>(&config),
            declaration::<OwnData>(&config),
            declaration::<Coverage>(&config),
            declaration::<NotEntered>(&config),
            declaration::<UnreadableCount>(&config),
            declaration::<CategoryTotal>(&config),
            declaration::<ModuleGroup>(&config),
            declaration::<ModuleInfo>(&config),
            declaration::<CategoryInfo>(&config),
            declaration::<ChoiceInfo>(&config),
            declaration::<Availability>(&config),
            declaration::<FindingsQuery>(&config),
            declaration::<FindingOrder>(&config),
            declaration::<FindingsPage>(&config),
            declaration::<Finding>(&config),
            declaration::<FindingId>(&config),
            declaration::<FindingKey>(&config),
            declaration::<Subject>(&config),
            declaration::<Removal>(&config),
            declaration::<ToolCommand>(&config),
            declaration::<ToolId>(&config),
            declaration::<CategoryDescriptor>(&config),
            declaration::<CategoryIcon>(&config),
            declaration::<CategoryId>(&config),
            declaration::<ModuleId>(&config),
            declaration::<ScanId>(&config),
        ];
        declarations.extend(module_declarations(&config));
        declarations.extend([
            declaration::<ScanOutcome>(&config),
            declaration::<ScanKind>(&config),
            declaration::<DangerLevel>(&config),
            declaration::<HighLevel>(&config),
            declaration::<Sizes>(&config),
            declaration::<ByteSize>(&config),
            declaration::<Completeness>(&config),
            declaration::<Timestamp>(&config),
            declaration::<SettingsView>(&config),
            declaration::<SettingsFile>(&config),
            declaration::<SettingDescriptor>(&config),
            declaration::<SettingKey>(&config),
            declaration::<SettingKind>(&config),
            declaration::<IdOf>(&config),
            declaration::<SettingGroup>(&config),
            declaration::<SettingEffect>(&config),
            declaration::<Unit>(&config),
            declaration::<SettingValue>(&config),
            declaration::<SettingProblem>(&config),
            declaration::<SettingUpdate>(&config),
            declaration::<AgreementView>(&config),
            declaration::<Acceptance>(&config),
            declaration::<OnboardingView>(&config),
            declaration::<Locale>(&config),
            declaration::<Dictionary>(&config),
            declaration::<Text>(&config),
            declaration::<TextKey>(&config),
            declaration::<TextArg>(&config),
            declaration::<AccessStatus>(&config),
            declaration::<CapabilityState>(&config),
            declaration::<Capability>(&config),
            declaration::<GuardedFolder>(&config),
            declaration::<VolumeKind>(&config),
            declaration::<Access>(&config),
            declaration::<Need>(&config),
            declaration::<NeedKind>(&config),
            declaration::<NodeInfo>(&config),
            declaration::<NodeId>(&config),
            declaration::<StateId>(&config),
            declaration::<NodeKind>(&config),
            declaration::<NotScanned>(&config),
            declaration::<Unreadable>(&config),
            declaration::<ChildOrder>(&config),
            declaration::<NodePage>(&config),
            declaration::<UnreadablePlace>(&config),
        ]);
        declarations.extend(storage_declarations(&config));
        declarations.extend(largest_declarations(&config));
        declarations.extend(cleanup_declarations(&config));
        declarations.extend(apps_declarations(&config).into_iter().chain(growth_declarations(&config)));
        declarations.extend(demo_declarations(&config));
        declarations.extend(unremovable_declarations(&config).into_iter().chain(diagnostics_declarations(&config)));
        declarations
    }

    /// What the app cannot remove, summed per removability in the overview, and what it holds back: each a page of
    /// its own; what Suggestions shows, summed per section; and the last scan's numbers: what it read, its phase
    /// timings and why a rescan read every folder.
    fn unremovable_declarations(config: &Config) -> Vec<Declaration> {
        vec![
            declaration::<Removability>(config),
            declaration::<UnremovableTotal>(config),
            declaration::<FindingSet>(config),
            declaration::<Hold>(config),
            declaration::<SuggestionSection>(config),
            declaration::<SuggestionTotal>(config),
            declaration::<SuggestionsTotal>(config),
            declaration::<ScanStats>(config),
            declaration::<ScanPhases>(config),
            declaration::<FullScanReason>(config),
            declaration::<CheckFailure>(config),
            declaration::<CheckDifference>(config),
            declaration::<FoldedPart>(config),
            declaration::<JournalGap>(config),
        ]
    }

    /// The Advanced page: the diagnostics, the recent problems and the report.
    fn diagnostics_declarations(config: &Config) -> Vec<Declaration> {
        vec![
            declaration::<Diagnostics>(config),
            declaration::<RecentProblems>(config),
            declaration::<RecentProblem>(config),
            declaration::<ProblemKind>(config),
            declaration::<FailureKind>(config),
            declaration::<Chip>(config),
            declaration::<PreviousExit>(config),
            declaration::<SessionLogState>(config),
            declaration::<ReportPaths>(config),
            declaration::<ReportId>(config),
            declaration::<ReportPreview>(config),
            declaration::<ReportSaved>(config),
        ]
    }

    /// What a module tells at its end: its outcome, its left-outs and its insights.
    fn module_declarations(config: &Config) -> Vec<Declaration> {
        vec![
            declaration::<ModuleOutcome>(config),
            declaration::<LeftOutCount>(config),
            declaration::<LeftOutEntry>(config),
            declaration::<LeftOutKind>(config),
            declaration::<Insight>(config),
            declaration::<Figure>(config),
            declaration::<InsightPart>(config),
            declaration::<InsightSection>(config),
            declaration::<ShownCommand>(config),
        ]
    }

    /// The types of the storage map's commands.
    fn storage_declarations(config: &Config) -> Vec<Declaration> {
        vec![
            declaration::<StorageMap>(config),
            declaration::<MapPhase>(config),
            declaration::<VolumeMap>(config),
            declaration::<MapPlace>(config),
            declaration::<MountKind>(config),
            declaration::<MapPart>(config),
            declaration::<PartKind>(config),
            declaration::<RemainderReason>(config),
            declaration::<SummaryPart>(config),
            declaration::<SummaryKind>(config),
            declaration::<MeaningGroup>(config),
            declaration::<AppRef>(config),
            declaration::<CategoryShare>(config),
            declaration::<PlaceShare>(config),
            declaration::<PlaceName>(config),
            declaration::<PlaceView>(config),
            declaration::<PlaceRow>(config),
            declaration::<Descent>(config),
        ]
    }

    /// The types of the Largest screen's commands.
    fn largest_declarations(config: &Config) -> Vec<Declaration> {
        vec![
            declaration::<LargestQuery>(config),
            declaration::<Unchanged>(config),
            declaration::<LargestPage>(config),
            declaration::<LargestRow>(config),
            declaration::<ItemKind>(config),
            declaration::<Offer>(config),
            declaration::<Withheld>(config),
            declaration::<KindCount>(config),
            declaration::<PlaceCount>(config),
            declaration::<OwnPlace>(config),
            declaration::<OwnRow>(config),
            declaration::<FoldersQuery>(config),
            declaration::<FoldersPage>(config),
            declaration::<FolderRow>(config),
            declaration::<LeftFor>(config),
        ]
    }

    /// The types of the cleanup commands and events.
    fn cleanup_declarations(config: &Config) -> Vec<Declaration> {
        vec![
            declaration::<CleanupSelection>(config),
            declaration::<CategoryPick>(config),
            declaration::<CleanupPlanView>(config),
            declaration::<PlanId>(config),
            declaration::<PlanSummary>(config),
            declaration::<PlanGroup>(config),
            declaration::<ActionKind>(config),
            declaration::<PlanItemView>(config),
            declaration::<LeftOut>(config),
            declaration::<SkipReason>(config),
            declaration::<Confirmation>(config),
            declaration::<Method>(config),
            declaration::<CleanupId>(config),
            declaration::<ItemReport>(config),
            declaration::<ItemOutcome>(config),
            declaration::<ItemProgress>(config),
            declaration::<ItemStage>(config),
            declaration::<CleanupReport>(config),
            declaration::<Ended>(config),
            declaration::<OutcomeCounts>(config),
            declaration::<BlockedReason>(config),
            declaration::<CleanupsQuery>(config),
            declaration::<CleanupsPage>(config),
            declaration::<TrashView>(config),
            declaration::<TrashLine>(config),
            declaration::<CleanupSummary>(config),
            declaration::<CleanupDetail>(config),
            declaration::<CleanupItemView>(config),
            declaration::<RecordedOutcome>(config),
            declaration::<SkipCode>(config),
            declaration::<TrashState>(config),
            declaration::<PutBackRequest>(config),
            declaration::<CleanupItemRef>(config),
            declaration::<PutBackReport>(config),
            declaration::<PutBackItem>(config),
            declaration::<PutBackOutcome>(config),
        ]
    }

    /// The types of the Apps screen's commands and an app's page.
    fn apps_declarations(config: &Config) -> Vec<Declaration> {
        vec![
            declaration::<AppsQuery>(config),
            declaration::<UnusedFor>(config),
            declaration::<AppsView>(config),
            declaration::<AppSummary>(config),
            declaration::<AppId>(config),
            declaration::<AppOffer>(config),
            declaration::<NotOffered>(config),
            declaration::<PartSizes>(config),
            declaration::<FootprintKind>(config),
            declaration::<AppDetail>(config),
            declaration::<FootprintItem>(config),
            declaration::<KeptItem>(config),
            declaration::<KeptReason>(config),
            declaration::<ChoiceView>(config),
            declaration::<UninstallChoice>(config),
        ]
    }

    /// What grew since an earlier scan, in the overview and on an app's row; then the History tab's types.
    fn growth_declarations(config: &Config) -> Vec<Declaration> {
        vec![
            declaration::<Growth>(config),
            declaration::<GrownItem>(config),
            declaration::<GrownKind>(config),
            declaration::<CategoryGrowth>(config),
            declaration::<GrownSince>(config),
        ]
        .into_iter()
        .chain(history_declarations(config))
        .collect()
    }

    /// The History tab's timeline, its findings and two scans compared.
    fn history_declarations(config: &Config) -> Vec<Declaration> {
        vec![
            declaration::<History>(config),
            declaration::<HistoryFinding>(config),
            declaration::<FindingSubject>(config),
            declaration::<Pattern>(config),
            declaration::<HistoryProblem>(config),
            declaration::<HistoryScan>(config),
            declaration::<SeriesValue>(config),
            declaration::<Link>(config),
            declaration::<CategorySeries>(config),
            declaration::<SeriesChange>(config),
            declaration::<Direction>(config),
            declaration::<Moved>(config),
            declaration::<ScanPair>(config),
            declaration::<ScanComparison>(config),
            declaration::<DiskChange>(config),
            declaration::<PlaceChange>(config),
            declaration::<CategoryChange>(config),
            declaration::<ComparisonNote>(config),
        ]
    }

    /// The types of the debug-only demo commands, from the sandbox crate (`app/tauri/src/demo.rs`).
    fn demo_declarations(config: &Config) -> Vec<Declaration> {
        vec![
            declaration::<DemoPlay>(config),
            declaration::<Scenario>(config),
            declaration::<DemoWindow>(config),
            declaration::<Step>(config),
            declaration::<Target>(config),
            declaration::<Role>(config),
            declaration::<NameMatch>(config),
            declaration::<Wait>(config),
            declaration::<AppState>(config),
            declaration::<DemoOutcome>(config),
        ]
    }

    /// The whole file: the header, then every declaration, separated by a blank line.
    pub(crate) fn render(declarations: &[Declaration]) -> String {
        let header = "// Generated by `app/tauri/tests/bindings.rs` from the core's Rust types; do not edit.\n\
                      // `UPDATE_BINDINGS=1 cargo nextest run -p fresher-app --test bindings` rewrites it.\n";
        let body: Vec<&str> = declarations.iter().map(|declaration| declaration.text.as_str()).collect();
        format!("{header}\n{}\n", body.join("\n\n"))
    }

    pub(crate) fn bindings_file() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ui/src/ipc/bindings.generated.ts")
    }
}

mod negative {
    use std::collections::BTreeSet;

    use crate::support::declarations;

    #[test]
    fn no_type_refers_to_a_type_left_out_of_the_file() {
        let declarations = declarations();
        let declared: BTreeSet<&str> = declarations.iter().map(|declaration| declaration.name.as_str()).collect();

        for declaration in &declarations {
            for dependency in &declaration.dependencies {
                assert!(declared.contains(dependency.as_str()), "{} refers to {dependency}", declaration.name);
            }
        }
        assert_eq!(declared.len(), declarations.len(), "a type is declared twice");
    }

    #[test]
    fn no_field_is_in_snake_case() {
        for declaration in declarations() {
            let code = declaration.text.lines().filter(|line| !line.trim_start().starts_with(['/', '*']));
            let snake: Vec<&str> =
                code.flat_map(str::split_whitespace).filter(|word| word.ends_with(':') && word.contains('_')).collect();
            assert!(snake.is_empty(), "{} has snake_case fields: {snake:?}", declaration.name);
        }
    }

    #[test]
    fn no_number_becomes_a_bigint() {
        for declaration in declarations() {
            assert!(!declaration.text.contains("bigint"), "{}", declaration.text);
        }
    }
}

mod positive {
    use crate::support::{bindings_file, declarations, render};

    #[test]
    fn the_bindings_file_is_up_to_date() {
        let actual = render(&declarations());
        let file = bindings_file();

        if std::env::var_os("UPDATE_BINDINGS").is_some() {
            std::fs::write(&file, actual).unwrap();
            return;
        }

        let expected = std::fs::read_to_string(&file).unwrap();
        assert!(actual == expected, "{} is stale: run with UPDATE_BINDINGS=1 and review the diff", file.display());
    }
}
