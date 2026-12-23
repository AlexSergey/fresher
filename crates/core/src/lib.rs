//! The shared core of Fresher: domain types, the module contract, ports, events, commands, errors and text keys.
//!
//! The core does no IO. The ports to the outside world (the clock, the Trash, external commands, open files, folders,
//! the known folders, the change journal, volumes, the scan cache, the disk state, the access probe, the system's
//! interface, the cleaner and the cleanup journal) are traits here, so every other crate can be tested with the fakes
//! of `fresher-testing`.

#![forbid(unsafe_code)]

mod access;
mod agreement;
mod app_info;
mod apps;
mod cachedir;
mod cancel;
mod category;
mod cleanup;
mod command;
mod coverage;
mod danger;
mod diagnostics;
mod dictionary;
mod disk_state;
mod error;
mod event;
mod finding;
mod flags;
mod folder;
mod group;
pub mod growth;
mod hash;
pub mod history;
mod ids;
mod inside;
mod insight;
mod interest;
mod journal;
mod known_folder;
mod largest;
mod left_out;
mod module;
mod onboarding;
mod past;
pub mod plist;
mod point;
mod ports;
mod removability;
mod removal;
mod scan_cache;
mod settings;
mod size;
mod stat_access;
mod storage;
mod store;
mod subject;
mod system;
mod text;
mod texts;
mod volume;
mod walk;

pub use access::{
    Access, AccessStatus, Availability, Capability, CapabilityState, CapabilityText, GuardedFolder, GuardedPlace, Need,
    NeedKind, VolumeKind,
};
pub use agreement::{AGREEMENT_LINES, AGREEMENT_VERSION, Acceptance, AgreementView};
pub use app_info::{AppInfo, Build, SandboxTrashAt, Simulated};
pub use apps::{
    AppDetail, AppId, AppOffer, AppSummary, AppsError, AppsQuery, AppsView, BundleFacts, ChoiceView, FootprintItem,
    FootprintKind, InstalledBy, KeptItem, KeptReason, LastUse, Manager, NotOffered, OtherCopy, PartSizes,
    UninstallChoice, UnusedFor, uninstall_categories, uninstall_category, uninstall_title,
};
pub use cachedir::{CACHEDIR_SIGNATURE, CACHEDIR_TAG, is_valid_cachedir_tag};
pub use cancel::CancelToken;
pub use category::{CategoryDescriptor, CategoryIcon, CategoryText};
pub use cleanup::{
    Act, Action, ActionKind, BeginRecord, BlockedReason, CategoryPick, Cleaner, CleanupContext, CleanupDetail,
    CleanupId, CleanupItemRef, CleanupItemView, CleanupJournal, CleanupPlan, CleanupPlanView, CleanupReport,
    CleanupSelection, CleanupSummary, CleanupsPage, CleanupsQuery, ConfirmError, Confirmation, ConfirmedMethod,
    ConfirmedPlan, Depth, EchoField, EndRecord, Ended, Failure, FailureKind, ItemDone, ItemIdentity, ItemOutcome,
    ItemProgress, ItemRecord, ItemReport, ItemStage, JournalError, JournalItem, JournalPage, JournalPart,
    JournalProblem, JournalState, LeftOut, MAX_PLAN_ITEMS, Method, OutcomeCounts, PLAN_LIFETIME, PartlyWay,
    PermanentConsent, PlanError, PlanGroup, PlanId, PlanItem, PlanItemView, PlanSummary, Protected, Protection,
    ProtectionError, PutBackItem, PutBackOutcome, PutBackRecord, PutBackReport, PutBackRequest, RecordedCleanup,
    RecordedOutcome, Rehearsal, SANDBOX_MARKER, SANDBOX_SIGNATURE, SkipCode, SkipReason, TrashLine, TrashState,
    TrashView, TrashedItem, VolumeSpace,
};
pub use command::{
    CategoryInfo, CategoryTotal, ChoiceInfo, EngineStatus, FindingOrder, FindingSet, FindingsPage, FindingsQuery,
    HiddenBy, HiddenModule, IgnoreTarget, IgnoredCount, IgnoredEntry, LastScan, Locale, ModuleInfo, Operation,
    Overview, OwnData, SettingUpdate, SettingsFile, SettingsView, SuggestionSection, SuggestionTotal, SuggestionsTotal,
    UnremovableTotal,
};
pub use coverage::{Coverage, NotEntered, UnreadableCount};
pub use danger::{DangerLevel, HighLevel};
pub use diagnostics::{
    Chip, Diagnostics, PreviousExit, ProblemKind, RecentProblem, RecentProblems, ReportId, ReportPaths, ReportPreview,
    ReportSaved, ScanPhases, ScanStats, SessionLogState, scan_stopped_text,
};
pub use dictionary::{Dictionary, DictionaryError};
pub use disk_state::{
    ChildOrder, DiskState, ItemRule, ItemVisit, LeftAlone, NodeId, NodeInfo, NodeKind, NodePage, NotScanned, StateId,
    UnreadablePlace,
};
pub use error::{CommandError, Refusal};
pub use event::{Event, ModuleOutcome, ScanKind, ScanOutcome};
pub use finding::{Finding, Hold, NewFinding};
pub use flags::{BuildFlags, LargestScreen};
pub use folder::{EntryAccess, FolderIdentity, FolderListing, FolderReader, RawEntry, ReadError};
pub use group::ModuleGroup;
pub use hash::{fingerprint, stable_hash};
pub use ids::{CategoryId, FindingId, FindingKey, IdError, ModuleId, ScanId, Timestamp, ToolId, is_kebab_case};
pub use inside::Inside;
pub use insight::{
    Figure, Insight, InsightError, InsightPart, InsightSection, MAX_FIGURES, MAX_INSIGHT_PARTS, MAX_NOTES,
    ShownCommand, SystemHolder,
};
pub use interest::{Claim, EntryKind, Interest, InterestError, InterestSet, MarkerCheck, Match, Pattern};
pub use journal::{ChangeJournal, Changes, JournalGap, JournalPosition};
pub use known_folder::{KnownFolder, KnownFolders, expand_home};
pub use largest::{
    FolderRow, FoldersPage, FoldersQuery, ItemKind, KindCount, LargestPage, LargestQuery, LargestRow, LeftFor,
    MAX_ITEMS, MAX_PAGE, OWN_FILE_ID, Offer, OwnPlace, OwnRow, PlaceCount, Unchanged, Withheld, archive_stem,
    is_app_bundle, is_package, kind_of, own_file, own_file_reason, own_file_title, own_project_reason,
};
pub use left_out::{LEFT_OUT_SHOWN, LeftOutCount, LeftOutEntry, LeftOutItem, LeftOutKind, STEP_ARGS, step_key};
pub use module::{
    DescriptorError, FindingSink, Locales, Module, ModuleChoice, ModuleContext, ModuleDescriptor, ModuleError,
};
pub use onboarding::OnboardingView;
pub use past::{PastApp, PastCategory, PastEmpty, PastFolder, PastPoint};
pub use point::{
    PointApp, PointCategory, PointEmpty, PointFolder, PointModule, PointOutcome, PointRest, PointSize, PointVolume,
    PointsError, ScanPoint, ScanPoints, TOP_APPS, TOP_FOLDERS, data_names,
};
pub use ports::{
    AccessProbe, AutoEmpty, Clock, CommandOutput, CommandRunError, CommandRunner, FinderSettings, Landed, OpenFiles,
    OpenFilesError, OpenSet, SystemUi, SystemUiError, Trash, TrashError, UserGroups,
};
pub use removability::{EntryFacts, Removability};
pub use removal::{MAX_PARTS, Parts, Removal, RemovalError, ToolCommand};
pub use scan_cache::{ScanCache, ScopeKey};
pub use settings::{
    AGREEMENT_ACCEPTED_AT, AGREEMENT_VERSION_KEY, DaySetting, IGNORE_CATEGORIES, IGNORE_GROUPS, IGNORE_MODULES,
    IGNORE_PATHS, IdOf, LARGEST_FOLDER_MIN_SIZE, LARGEST_MIN_SIZE, ModuleSettings, ONBOARDING_ANSWERED,
    ResolvedSettings, SCAN_ROOTS, STALE_PROJECTS_MODULE, STALE_PROJECTS_UNUSED_FOR, SUGGESTIONS_MIN_SIZE, SchemaError,
    SettingDescriptor, SettingEffect, SettingError, SettingGroup, SettingKey, SettingKind, SettingProblem,
    SettingValue, SettingsSchema, Unit, folder_min_size_of, min_size_of,
};
pub use size::{ByteSize, Completeness, Sizes};
pub use stat_access::{StatAccess, entry_facts};
pub use storage::{
    AppRef, CategoryShare, Descent, MapPart, MapPhase, MapPlace, MeaningGroup, PartKind, PlaceName, PlaceRow,
    PlaceShare, PlaceView, RemainderReason, StorageMap, StorageMapError, SummaryKind, SummaryPart, VolumeMap,
};
pub use store::{FormatVersion, SettingsStore, StoreError, StoredSettings, VersionPolicy};
pub use subject::Subject;
pub use system::is_bundle_id_shaped;
pub use system::{
    Accounts, AppIdError, Artifact, BundleId, InstallRecords, InstalledApp, InstalledApps, InstalledList, LastChange,
    LaunchAgent, PROPERTY_LIST_LIMIT, ProcessEntry, Project, ProjectFinder, ProjectKind, PropertyList, ReaderFiles,
    Receipt, RunningApp, RunningApps, RunningSet, SMALL_FILE_LIMIT, SmallFile, SmallFiles, SwapUsage, SystemError,
    SystemFacts, SystemPorts, SystemVersion, TeamId, WorkingFolder,
};
pub use system::{carrier, compare_versions};
pub use text::{DETAIL_ARG, Text, TextArg, TextKey, TextKeyError};
pub use texts::core_dictionary;
pub use volume::{DiskSpace, MountKind, Neighbour, NeighbourRole, VolumeFacts, VolumeId, Volumes};
pub use walk::PlaceSeen;
pub use walk::{
    CheckDifference, CheckFailure, ClaimedPath, DiskWalk, FoldedPart, FullScanReason, Place, Subtree, SubtreeQuery,
    Unreadable, WalkError, WalkMode, WalkProgress, WalkRequest, WalkSummary,
};
