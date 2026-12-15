use std::path::PathBuf;

use fresher_core::{DangerLevel, IdError};
use fresher_testing::FixtureError;

use crate::MapPartName;

/// Why a case file was refused; every error about one case names it.
#[derive(Debug, thiserror::Error)]
pub enum CaseError {
    /// The file is not TOML of the case format (an unknown key at the top or in `[case.expect]` included).
    #[error("the case file is not valid: {source}")]
    Parse { source: Box<toml::de::Error> },
    /// The `module` is not a valid module id.
    #[error("the module `{module}` of the case file is not a module id: {source}")]
    Module { module: String, source: IdError },
    /// Two cases have one name.
    #[error("case \"{case}\": another case has the same name")]
    DuplicateName { case: String },
    /// A `[[case.process]]` with an empty name.
    #[error("case \"{case}\": a process needs a `name`, not an empty one")]
    ProcessWithoutName { case: String },
    /// A negative case follows a positive one.
    #[error("case \"{case}\": a negative case comes after a positive one; negatives go first")]
    PositiveBeforeNegative { case: String },
    /// A positive case has no `[case.expect]`, no `[case.uninstall]` with a `choice` and no `[case.largest]` that lists a
    /// folder.
    #[error(
        "case \"{case}\": a positive case needs `[case.expect]`, a `[case.uninstall]` with a `choice` or a \
         `[case.largest]` with `shown = \"listed\"`"
    )]
    PositiveWithoutExpect { case: String },
    /// A negative case has a `[case.expect]`.
    #[error("case \"{case}\": a negative case expects nothing; remove its `[case.expect]`")]
    NegativeWithExpect { case: String },
    /// A `reason` without `after-cleanup = "skipped"`, or `skipped` without a `reason`.
    #[error("case \"{case}\": `reason` is given with `after-cleanup = \"skipped\"`, and only with it")]
    SkipReason { case: String },
    /// The case's files are not of the tree vocabulary (an unknown key included).
    #[error("case \"{case}\": the files are not valid: {source}")]
    Files { case: String, source: Box<toml::de::Error> },
    /// The case's files break a check of the tree: a path twice, an age, the fill cap.
    #[error("case \"{case}\": {source}")]
    Tree { case: String, source: FixtureError },
    /// A path, marker or hard link target that is not relative, plain and inside the sandbox.
    #[error("case \"{case}\": the path {path} must be relative, plain and inside the sandbox")]
    PathOutsideSandbox { case: String, path: PathBuf },
    /// An app is not in `Applications/`, `System/Applications/` or `home/Applications/`, or one folder below one.
    #[error(
        "case \"{case}\": the app {path} must be in Applications/, System/Applications/ or home/Applications/, \
         or one folder below one"
    )]
    AppOutsideAppsFolders { case: String, path: PathBuf },
    /// The case writes something other than an app into the fake home's apps folder.
    #[error("case \"{case}\": {path} is in home/Applications/, which holds apps only; declare it as a `[[case.app]]`")]
    NotAnAppInHomeApps { case: String, path: PathBuf },
    /// A `[[case.running]]` without a bundle id: nothing could tell it is open.
    #[error("case \"{case}\": the running app \"{name}\" needs at least one bundle id in `bundle-ids`")]
    RunningWithoutBundleId { case: String, name: String },
    /// A `[[case.running]]` bundle id the app would not read.
    #[error("case \"{case}\": `{id}` of a running app is not a bundle id")]
    RunningBundleId { case: String, id: String },
    /// A `[[case.elsewhere]]` whose name is empty or not one plain file name.
    #[error(
        "case \"{case}\": the app Spotlight finds elsewhere needs a `name` that is one plain file name, not {name:?}"
    )]
    ElsewhereName { case: String, name: String },
    /// A `[[case.elsewhere]]` bundle id the app would not read.
    #[error("case \"{case}\": `{id}` of an app Spotlight finds elsewhere is not a bundle id")]
    ElsewhereBundleId { case: String, id: String },
    /// An `access` key that is no guarded folder and not other apps' data.
    #[error(
        "case \"{case}\": `access` names `{key}`: only the guarded folders desktop, documents and downloads, and \
         other-apps-data"
    )]
    AccessKey { case: String, key: String },
    /// A `macos` that is no version (`15.4`).
    #[error("case \"{case}\": `macos` is {value:?}, not a macOS version such as \"15.4\"")]
    MacosVersion { case: String, value: String },
    /// A `[[case.receipt]]` whose package is not one plain file name ending in `.pkg`.
    #[error("case \"{case}\": a receipt's `package` must be one plain file name ending in .pkg, not {package:?}")]
    ReceiptPackage { case: String, package: String },
    /// A `[[case.receipt]]` whose `installed` is not an age.
    #[error("case \"{case}\": the receipt of {package} has `installed` {installed:?}, which is not an age")]
    ReceiptInstalled { case: String, package: String, installed: String },
    /// A `[[case.account]]` whose name is empty, starts with `.` or `_`, or holds a `/`.
    #[error("case \"{case}\": an account's `name` must be one plain name, not {name:?}")]
    AccountName { case: String, name: String },
    /// A `[[case.tool]]` program that is absolute or has a component that is not a plain name.
    #[error(
        "case \"{case}\": the tool's program {program:?} must be relative to the sandbox, every component a plain name"
    )]
    ToolProgram { case: String, program: String },
    /// A `[[case.tool]]` argument with a NUL.
    #[error("case \"{case}\": an argument of the tool {program} holds a NUL")]
    ToolArgument { case: String, program: String },
    /// A `[[case.tool]]` output over 64 KiB.
    #[error("case \"{case}\": the output of the tool {program} is over 64 KiB")]
    ToolOutput { case: String, program: String },
    /// A `[[case.insight]]` identity that is not a kebab-case name.
    #[error("case \"{case}\": the insight `{identity}` is not named in kebab case")]
    InsightIdentity { case: String, identity: String },
    /// A `[[case.insight]]` with more parts carrying a command than parts.
    #[error("case \"{case}\": the insight `{identity}` has {commands} commands for {parts} parts")]
    InsightCommands { case: String, identity: String, commands: u32, parts: u32 },
    /// Two `[[case.insight]]` of one file expect one identity.
    #[error("case \"{case}\": the insight `{identity}` is also expected by case \"{other}\"")]
    InsightTwice { case: String, other: String, identity: String },
    /// Two cases write one path.
    #[error("case \"{case}\": the path {path} is also written by case \"{other}\"")]
    PathWrittenTwice { case: String, other: String, path: PathBuf },
    /// A positive's `item` is not one of its case's paths or their folders.
    #[error("case \"{case}\": the item {item} is not one of the case's paths or their folders")]
    ItemNotInCase { case: String, item: PathBuf },
    /// The `category` is not a category id `<module>.<name>`.
    #[error("case \"{case}\": `{category}` is not a category id: {source}")]
    CategoryId { case: String, category: String, source: IdError },
    /// The `category` is not among the module's categories.
    #[error("case \"{case}\": the category `{category}` is not in the module's descriptor")]
    UnknownCategory { case: String, category: String },
    /// A `[[case.left-out]]` reason that is not a text key.
    #[error("case \"{case}\": `{reason}` is not a text key")]
    LeftOutReason { case: String, reason: String },
    /// A `[[case.left-out]]` with `items = 0`: it expects nothing.
    #[error("case \"{case}\": a left-out of `{category}` needs `items` of at least 1")]
    LeftOutWithoutItems { case: String, category: String },
    /// A `[[case.held]]` with `items = 0`: it expects nothing.
    #[error("case \"{case}\": a held finding of `{category}` needs `items` of at least 1")]
    HeldWithoutItems { case: String, category: String },
    /// A `[[case.left-out]]` reason that is not one of the problems its category's module declares.
    #[error("case \"{case}\": `{reason}` is not a problem the module of `{category}` declares")]
    UndeclaredReason { case: String, category: String, reason: String },
    /// The expected danger is below the category's level.
    #[error("case \"{case}\": the danger {danger:?} is below the category's {floor:?}")]
    DangerBelowCategory { case: String, danger: DangerLevel, floor: DangerLevel },
    /// `[case.map]` names `explained` on a negative case, or `your-folders` on a positive one.
    #[error(
        "case \"{case}\": a negative case's files are in `your-folders`, a positive's are `explained`, not {part:?}"
    )]
    MapOnTheWrongKind { case: String, part: MapPartName },
    /// `[case.map]` has no `at` and the case's first file is at the sandbox's root, which has no folder to show.
    #[error(
        "case \"{case}\": the case's first file is at the sandbox's root; give `[case.map]` an `at`, a folder of the case"
    )]
    MapWithoutFolder { case: String },
    /// `[case.map]`'s `at` is not one of the case's paths or their folders.
    #[error("case \"{case}\": the map's `at` {at} is not one of the case's paths or their folders")]
    MapAtOutsideTheCase { case: String, at: PathBuf },
    /// A `[settings]` key that is not `<module>.<name>` in kebab case.
    #[error("the setting `{key}` is not a key `<module>.<name>` in kebab case")]
    SettingKey { key: String },
    /// `[case.largest]`'s `shown` is none of the six.
    #[error(
        "case \"{case}\": `[case.largest]` shows {shown:?}; `shown` is offered, absent, withheld, not-seen, listed \
         or unlisted"
    )]
    LargestShown { case: String, shown: String },
    /// `[case.largest]` has a `withheld` without `shown = "withheld"`, or `shown = "withheld"` without one.
    #[error("case \"{case}\": `[case.largest]` gives `withheld` with `shown = \"withheld\"`, and only with it")]
    LargestWithheld { case: String },
    /// `[case.largest]`'s `withheld` is no reason a row is withheld for.
    #[error("case \"{case}\": `{reason}` in `[case.largest]` is not a reason a row is withheld for")]
    LargestWithheldReason { case: String, reason: String },
    /// `[case.largest]` has a `kind` or an `unpacked` without `shown = "offered"`.
    #[error("case \"{case}\": `[case.largest]` gives `{field}` with `shown = \"offered\"` only")]
    LargestOfferedOnly { case: String, field: &'static str },
    /// `[case.largest]` has a `project` without `shown = "listed"`.
    #[error("case \"{case}\": `[case.largest]` gives `project` with `shown = \"listed\"` only")]
    LargestProject { case: String },
    /// `[case.largest]` with `shown = "listed"` or `"unlisted"` has an `at` that is a file of the case.
    #[error("case \"{case}\": `[case.largest]` lists or unlists a folder, but the `at` {at} is a file of the case")]
    LargestAtIsAFile { case: String, at: PathBuf },
    /// `[case.largest]`'s `kind` is no kind of a row.
    #[error("case \"{case}\": `{kind}` in `[case.largest]` is not a kind of a row")]
    LargestKind { case: String, kind: String },
    /// `[case.largest]`'s `unpacked` is not one plain file name.
    #[error("case \"{case}\": `unpacked` in `[case.largest]` must be one plain folder name, not {name:?}")]
    LargestUnpacked { case: String, name: String },
    /// `[case.largest]` has no `at` where one is required (withheld, not-seen) or the case writes no file to default to.
    #[error("case \"{case}\": `[case.largest]` needs an `at`, one of the case's paths or their folders")]
    LargestWithoutAt { case: String },
    /// `[case.largest]`'s `at` is not a plain path among the case's paths or their folders.
    #[error("case \"{case}\": the largest `at` {at} is not one of the case's paths or their folders")]
    LargestAtOutsideTheCase { case: String, at: PathBuf },
    /// `[case.uninstall]` names an app no `[[case.app]]` of the case declares.
    #[error("case \"{case}\": `[case.uninstall]` names {app}, which no `[[case.app]]` of the case declares")]
    UninstallUnknownApp { case: String, app: PathBuf },
    /// `[case.uninstall]` has more or fewer than one of its forms, or a field of another form.
    #[error(
        "case \"{case}\": `[case.uninstall]` has exactly one of `listed = false`, `offered = false` with a `reason`, \
         or a `choice` with `trashed`, `kept` and another choice `refused`; a listed app may state `size` and `summary`"
    )]
    UninstallForms { case: String },
    /// `[case.uninstall]`'s `reason` is no reason an app is not offered for.
    #[error("case \"{case}\": `{reason}` in `[case.uninstall]` is not a reason an app is not offered for")]
    UninstallReason { case: String, reason: String },
    /// `[case.uninstall]`'s `choice` is neither `keep-data` nor `everything`.
    #[error("case \"{case}\": the uninstall's `choice` is `keep-data` or `everything`, not {choice:?}")]
    UninstallChoice { case: String, choice: String },
    /// A `choice` without `trashed`, or with a `trashed` whose first path is not the app's bundle.
    #[error("case \"{case}\": an uninstall's `choice` needs `trashed`, the app's bundle first")]
    UninstallTrashed { case: String },
    /// `[case.uninstall]`'s `summary` is neither `older-copy` nor `other-copy`.
    #[error("case \"{case}\": the uninstall's `summary` is `older-copy` or `other-copy`, not {summary:?}")]
    UninstallSummary { case: String, summary: String },
    /// A path of `trashed` or `kept` the case does not write.
    #[error("case \"{case}\": the uninstall's path {path} is not one of the case's paths or their folders")]
    UninstallPathNotInCase { case: String, path: PathBuf },
    /// A path given twice in `trashed` and `kept`.
    #[error("case \"{case}\": the uninstall's path {path} is given twice; a path is trashed or kept")]
    UninstallPathTwice { case: String, path: PathBuf },
    /// Another case writes at or below the bundle a positive case uninstalls: the bundle would not be its own item.
    #[error("case \"{case}\": the uninstalled bundle is its own item, but case \"{other}\" writes {path} in it")]
    UninstallBundleShared { case: String, other: String, path: PathBuf },
    /// A `choice` on a negative case, or `listed = false` / `offered = false` on a positive one.
    #[error(
        "case \"{case}\": a negative case's uninstall is `listed = false` or `offered = false`, a positive's a `choice`"
    )]
    UninstallOnTheWrongKind { case: String },
    /// A `core.own-file` expectation in a case without `[case.largest]`: nothing would pick the file.
    #[error("case \"{case}\": `core.own-file` is picked on the Largest screen; add a `[case.largest]`")]
    OwnFileWithoutLargest { case: String },
    /// A `[settings]` value that is not a bool, an integer or a string (a list of strings for an ignore list).
    #[error(
        "the setting `{key}` must be a bool, an integer or a string (a list of strings for a `core.ignore.*` list)"
    )]
    SettingValue { key: String },
    /// A `[[case.file]]` or `[[case.dir]]` states `changed` without an `age`: its change is its age's, unless stated
    /// later than it.
    #[error("case \"{case}\": `{path}` states `changed` without an `age`")]
    ChangedWithoutAge { case: String, path: PathBuf },
    /// A `[[case.file]]` or `[[case.dir]]` states `changed` older than its `age`: a change is never before the
    /// modification.
    #[error("case \"{case}\": `{path}` states `changed` older than its `age`")]
    ChangedOlderThanAge { case: String, path: PathBuf },
    /// A `[settings]` key of the agreement: a sandbox starts with the agreement asked, so a cleanup in it shows the sheet
    /// as a new user's first cleanup does. Only a demo world's `agreement = "accepted"` writes the acceptance.
    #[error(
        "the setting `{key}` is the agreement's: a sandbox starts with it asked (a demo world may say `agreement`)"
    )]
    AgreementSetting { key: String },
    /// A `[settings]` key of the first-run answer: a sandbox opens as a first run, so the first-run screen is shown as a
    /// new user's first open shows it. Only a demo world's `onboarding = "answered"` writes the answer.
    #[error(
        "the setting `{key}` is the first-run answer: a sandbox starts as a first run (a demo world may say `onboarding`)"
    )]
    FirstRunSetting { key: String },
    /// The `age` of `[earlier]` is no age, or not before the sandbox's moment.
    #[error("`[earlier]`: the age {age:?} is not one before the sandbox's moment, such as \"8d\"")]
    EarlierAge { age: String },
    /// Two earlier scans of one age: the history would hold two scans of one moment.
    #[error("`[[earlier]]`: two scans have the age {age:?}; each needs its own")]
    EarlierAgeTwice { age: String },
    /// An earlier scan's `used_less` is more than the sandbox's volume uses: the disk cannot have held less than nothing.
    #[error("`[earlier]`: `used_less = {used_less}` is more than the sandbox's volume uses")]
    EarlierUsedLess { used_less: u64 },
    /// The `macos` of `[earlier]` is no version.
    #[error("`[earlier]`: {value:?} is not a macOS version, such as \"27.1\"")]
    EarlierMacos { value: String },
    /// An `[[earlier.app]]` whose id the core refuses.
    #[error("`[[earlier.app]]`: {id:?} is not a bundle id")]
    EarlierApp { id: String },
    /// A folder of the earlier scan, or of one of its apps, that is not one plain name.
    #[error("`[earlier]`: the folder {name:?} is not one plain name")]
    EarlierFolder { name: String },
    /// An `[[earlier.category]]` whose id the core refuses.
    #[error("`[[earlier.category]]`: the category {category:?} is refused: {source}")]
    EarlierCategory { category: String, source: IdError },
    /// An `[[earlier.category]]` no module has, or has with another revision: it would never be compared.
    #[error("`[[earlier.category]]`: no module has the category `{category}` with the revision {revision}")]
    EarlierUnknownCategory { category: String, revision: u32 },
    /// A `[[case.grew]]` whose name is no folder's plain name, no category id or empty.
    #[error("case \"{case}\": `grew` names {name:?}, which is not what its kind says")]
    GrewName { case: String, name: String },
    /// A `[[case.grew]]` in a file without `[earlier]`: nothing grew since no scan.
    #[error("case \"{case}\": `grew` needs the file's `[earlier]`")]
    GrewWithoutEarlier { case: String },
    /// A `[[case.changed]]` whose name is no folder's plain name, no category id or empty.
    #[error("case \"{case}\": `changed` names {name:?}, which is not what its kind says")]
    ChangedName { case: String, name: String },
    /// A `[[case.changed]]` in a file without earlier scans: there is nothing to compare with.
    #[error("case \"{case}\": `changed` needs the file's `[[earlier]]`")]
    ChangedWithoutEarlier { case: String },
    /// A `[[case.found]]` whose name is no folder's plain name, no category id or empty.
    #[error("case \"{case}\": `found` names {name:?}, which is not what its kind says")]
    FoundName { case: String, name: String },
    /// A `[[case.found]]` in a file without earlier scans: a history of one scan shows no finding.
    #[error("case \"{case}\": `found` needs the file's `[[earlier]]`")]
    FoundWithoutEarlier { case: String },
    /// The `age` of a `[[cleaned]]` is no age, or not before the sandbox's moment.
    #[error("`[[cleaned]]`: the age {age:?} is not one before the sandbox's moment, such as \"20d\"")]
    CleanedAge { age: String },
    /// Two `[[cleaned]]` of one age: the journal would hold two cleanups begun at one moment.
    #[error("`[[cleaned]]`: two cleanups have the age {age:?}; each needs its own")]
    CleanedAgeTwice { age: String },
    /// A `[[cleaned]]` whose category id the core refuses.
    #[error("`[[cleaned]]`: the category {category:?} is refused: {source}")]
    CleanedCategory { category: String, source: IdError },
    /// A `[[cleaned]]` whose category no module has, or has at another danger than the one its journal item takes.
    #[error("`[[cleaned]]`: no module has the category `{category}` at the danger low its journal item takes")]
    CleanedUnknownCategory { category: String },
    /// A `[[cleaned]]` in a file without earlier scans: nothing could come back after it.
    #[error("`[[cleaned]]` needs the file's `[[earlier]]`")]
    CleanedWithoutEarlier,
    /// Two case files set one setting to different values: a sandbox has one value.
    #[error("the setting `{key}` is set to different values by two case files; a sandbox has one")]
    SettingTwice { key: String },
    /// A demo world names a `module`: it shows every module at once.
    #[error("the case file `{feature}` is a demo world: it shows every module, so it names no `module`")]
    DemoWithModule { feature: String },
    /// A negative or positive case in a demo world, whose cases are scenery only.
    #[error("case \"{case}\": a demo world has scenery cases only; give it `kind = \"scenery\"`")]
    CheckedCaseInDemo { case: String },
    /// A scenery case in a case file without a `[demo]` header.
    #[error("case \"{case}\": a scenery case belongs to a demo world; its case file needs a `[demo]` header")]
    SceneryOutsideDemo { case: String },
    /// A scenery case with `[case.expect]`, `[case.map]`, `[case.uninstall]`, `[[case.left-out]]`, `[[case.held]]`,
    /// `[[case.insight]]`, `[[case.grew]]` or `[[case.changed]]`: nothing it shows is checked.
    #[error(
        "case \"{case}\": a scenery case is not checked; remove its `expect`, `map`, `uninstall`, `left-out`, \
         `held`, `insight`, `grew` and `changed`"
    )]
    SceneryWithExpectation { case: String },
    /// The `[demo]` header breaks a check; the reason names the field.
    #[error("the `[demo]` header of `{feature}` is not valid: {reason}")]
    Demo { feature: String, reason: String },
    /// The cases together break a check of the tree, such as the fill cap of a sandbox.
    #[error("the cases do not make one sandbox: {source}")]
    Sandbox { source: FixtureError },
}

/// Why a sandbox could not be opened or generated; the generator removes nothing whatever the error.
#[derive(Debug, thiserror::Error)]
pub enum SandboxError {
    /// The folder holds no valid marker of the user.
    #[error("{folder} holds no valid sandbox marker")]
    NoMarker { folder: PathBuf },
    /// The folder is not empty and holds no valid marker: it is not a sandbox, so nothing is written into it.
    #[error("{folder} is not empty and holds no valid sandbox marker; choose an empty folder or a sandbox")]
    NotASandbox { folder: PathBuf },
    /// The real Mac's protection refuses the folder: the home itself, a protected place or an ancestor of one.
    #[error("{folder} is a protected place of this Mac; a sandbox goes below it, never into it")]
    Protected { folder: PathBuf },
    /// The path is a link or passes through one.
    #[error("{path} is a link or passes through one")]
    ThroughLink { path: PathBuf },
    /// The path is not a folder.
    #[error("{path} is not a folder")]
    NotAFolder { path: PathBuf },
    /// The part of the path that does not exist yet holds `.` or `..`.
    #[error("{path} has `.` or `..` below the folders that exist; give a plain path")]
    NotPlain { path: PathBuf },
    /// A file the generator would rewrite has a name it did not make, a hard link that may lie outside the sandbox.
    #[error("{path} has a hard link the generator did not make; it is not rewritten, so the sandbox is refused")]
    SharedFile { path: PathBuf },
    /// A part of the sandbox's layout is missing or not a folder.
    #[error("the sandbox folder {path} is missing")]
    MissingPart { path: PathBuf },
    /// Two case files write one path into one sandbox.
    #[error("the path {path} is written by both `{first}` and `{second}`")]
    PathWrittenTwice { path: PathBuf, first: String, second: String },
    /// Two demo worlds state different volumes: one sandbox is on one disk.
    #[error("the demo worlds state two volumes, {first} and {second}; a sandbox is on one")]
    VolumesDiffer { first: String, second: String },
    /// Two case files state different `[system]` headers: one sandbox is one Mac.
    #[error("the case files state two systems, {first} and {second}; a sandbox is one Mac")]
    SystemsDiffer { first: String, second: String },
    /// Two cases state different macOS versions: one sandbox has one.
    #[error("the cases state two macOS versions, {first} and {second}; a sandbox has one")]
    MacosVersions { first: String, second: String },
    /// Two processes of the world's cases have one process id.
    #[error("two processes of the cases have the process id {pid}")]
    ProcessTwice { pid: u32 },
    /// Two cases state one call of a program (the same program and arguments) with different answers.
    #[error("the tool {program} is stated twice with the same arguments and different answers")]
    ToolTwice { program: PathBuf },
    /// A case file does not make one tree.
    #[error("{source}")]
    Case { source: CaseError },
    /// The cases' files could not be written.
    #[error("cannot write the cases: {source}")]
    Tree { source: FixtureError },
    /// The case files' settings could not be written into the data folder's settings file.
    #[error("cannot write the settings of the cases: {reason}")]
    Settings { reason: String },
    /// The case files' earlier scan could not be written into the data folder's history.
    #[error("cannot write the earlier scan of the cases: {reason}")]
    History { reason: String },
    /// The case files' cleanups could not be written into the data folder's cleanup journal.
    #[error("cannot write the cleanups of the cases: {reason}")]
    Journal { reason: String },
    /// The sandbox's `world.toml` is not of the world's format or names an app the app would not read.
    #[error("{path} is not a valid world: {reason}")]
    World { path: PathBuf, reason: String },
    /// A file system call failed.
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
}
