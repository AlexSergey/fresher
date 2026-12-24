# Architecture

The crates, the layers and the data, as plan [002](../plans/002-base-architecture/readme.md) built them, plan
[004](../plans/004-fast-scan/readme.md) added the disk walk to them and plan
[008](../plans/008-safe-removal/readme.md) the removal, and plan [009](../plans/009-system-knowledge/readme.md) the
system's facts; their designs argue every choice
([002](../plans/002-base-architecture/00-design.md), [004](../plans/004-fast-scan/00-design.md),
[008](../plans/008-safe-removal/00-design.md)). A crate a later plan creates keeps its row here and is described in
detail by that plan. How to write a module: [`modules.md`](./modules.md); how anything is removed, for a developer
about to touch it: [`removal.md`](./removal.md); what the app may see and do, and how to test it:
[`permissions.md`](./permissions.md). The disk analyzer (`tools/analyzer/`, plan
[057](../plans/057-analyzer/readme.md)) is a developer tool outside the app: it is in none of its crates or layers.

## Layers

```
app/ui (React)  ──typed IPC (generated types)──▶  app/tauri: commands, the composition root
      ▲                                                  │
      └───────────── events (one channel) ───────────────┤
                                                         ▼
                                           fresher-engine: registry, event bus,
                                           one operation at a time, settings in memory,
                                           the plan builder, the cleanup and its history
                                                         │
          ┌──────────────────────────────┬───────────────┴─────────────┬───────────────────────────┐
          ▼                              ▼                             ▼                           ▼
 ports of the core: DiskWalk     modules/* (one crate per        Cleaner, from a confirmed   SettingsStore, ScanCache,
 (fresher-scanner) → DiskState   feature) over ONE shared        plan only: fresher-cleaner, CleanupJournal
          │                      walk → findings, each           the only code that removes  (fresher-store: files)
          │                      removal described as data                     │
          ▼                                                                    ▼
 OS ports: FolderReader, ChangeJournal, Volumes                  Trash, OpenFiles, RunningApps, CommandRunner, and
 (fresher-macos: the only unsafe code); KnownFolders,            the calls beneath held folders (fresher-macos,
 InstalledApps, RunningApps (fresher-system)                      fresher-system)
```

- **Strict modularity**: every feature is a module in its own crate under `modules/`; a module never knows another,
  never walks the disk and never deletes. It declares what it wants to see, the engine runs one walk for all modules
  and hands each module its matches; the module turns them into findings.
- **A finding's removal is data, and may be several paths**: one path moved or emptied, a tool's command, or two to 64
  paths that go together as one item the user confirms (`Removal::MoveTogether`, the first the finding's subject).
  The cleaner checks every path before the first moves, journals every path that went, and puts them back together
  ([`removal.md`](./removal.md)).
- **The engine depends on the core alone**: everything it needs from outside is a port (a trait) in `fresher-core`,
  implemented in another crate and injected by the app.
- **Events, not polling**: the engine streams typed events (`scan-started`, `findings-added`, …) to the UI through one
  channel; the commands take ids, never paths.
- **No async runtime in the core**: `std::thread` and `std::sync::mpsc`; Tauri's runtime stays in the shell.

## Crates

| Crate                 | Folder           | Responsibility                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | May depend on               |
| --------------------- | ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------- |
| `fresher-core`        | `crates/core`    | domain types, the module contract, ports (traits), settings schema, events, commands, errors, texts, the apps view's types (`apps/`, plan 036), the property-list reader (`plist`: the strings and dates of a top-level dictionary from bytes, plan 063); no IO                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | —                           |
| `fresher-macos`       | `crates/macos`   | the only crate with `unsafe` (in `mod ffi`): the bulk read, volumes, the change journal, the IO policy, the Trash call, open files, the protection list, the calls beneath held folders                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | core                        |
| `fresher-scanner`     | `crates/scanner` | the walk, the tree, the matcher, the cache codec, the rescan and the queries behind `DiskWalk`/`DiskState`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | core, macos                 |
| `fresher-rules`       | `crates/rules`   | the shared matcher for declarative rule data (TOML); holds no rules, each module owns its own                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | core                        |
| `fresher-system`      | `crates/system`  | the safe adapters of system knowledge (plan 009): `MacKnownFolders`, `MacInstalledApps` with its own `Info.plist` and code-signature readers, `MacRunningApps`, `MacAccounts` (the other accounts, read from the owners of `/Users`' entries: their own metadata, no program run, nothing opened inside a home), `SystemClock`, `StartedClock`, `ProcessCommandRunner`, the bundle reader (`bundle_facts/`: the measure, Spotlight's last-used date, Homebrew's casks; plan 036); its property-list readers (`Info.plist`, the receipts, the launch agents, the macOS version) parse with the core's `fresher_core::plist` (plan 063)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | core, macos                 |
| `fresher-store`       | `crates/store`   | the only crate that touches the app's data folder: atomic versioned files, `settings.json`, the scan cache, the cleanup journal, the scan points                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | core                        |
| `fresher-cleaner`     | `crates/cleaner` | the only code that removes: rehearses and executes a confirmed plan through its guard, Trash first, puts back ([`removal.md`](./removal.md))                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | core, macos                 |
| `fresher-engine`      | `crates/engine`  | module registry, event bus, one operation at a time, the scan session, settings, the disk queries, the plan builder, the cleanup and its history, the Apps view and the uninstall plan (`apps/`, plan 036)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | core                        |
| `fresher-diagnostics` | `crates/diagnostics` | the session log (plan 062): its own `tracing` subscriber keeping the session's lines in a bounded ring, each value redacted (the home written `~`, a value with any other path left out whole, 300 characters at most), a sink for the log file and the bug report's text; no IO | core |
| `fresher-module-<id>` | `modules/<id>`   | one feature: descriptor, rules or code, texts; `jetbrains` (older IDE versions' folders); `temp` (old items of the temporary folders); `logs` (the old log files and crash reports of the user's `~/Library/Logs`, one finding per file, group System); `dev-caches` (the package managers', Go's and Xcode's caches); `app-leftovers` (the data of apps no longer installed, group Apps); `app-caches` (the `Caches/<bundle id>` folders of installed apps, emptied while the app is closed, and the cache folders a table ties to an installed browser or web-engine app, group System); `downloads` (unfinished downloads, installers of installed apps, old macOS installers and big files not opened in `~/Downloads`, group Your files, only once the folder is allowed); `stale-projects` (the artifact folders and tool caches of projects nothing changed in for a year, among them the folders a tool tagged as its cache, and the Rust build caches unused for a week, group Development; decided from the projects in `finish`); `local-ai-models` (the models of Hugging Face, LM Studio and Ollama, group Development; one finding per model, decided in `finish`; an Ollama model is one finding of several paths, its manifests and the layers no other model names); `user-data` (the Photos library, Mail and Messages' attachments, described as holders with the place where the user frees each and never offered, group Your files; sized in `finish` from the walk's tree); `unused-toolchains` (the rustup toolchains and, behind a switch off by default, the nvm Node versions nothing points at, group Development; decided in `finish` from the pointer and pin files it reads); `xcode` (Xcode's device support, previews, simulator caches and archives, group Development; four categories, decided in `finish` while Xcode and the Simulator are closed); `ai-assistants` (the old sessions of terminal coding assistants such as Claude Code, one finding per session titled by its project, group Development; decided in `finish` from the processes and the running sessions' files, and never one an assistant works on now); `device-backups` (the iPhone and iPad backups Finder keeps in `MobileSync/Backup`, one finding per backup titled by its device, group Your files; decided in `finish`, reading only the description keys of a backup's `Info.plist`); `demo` and `trial` are dev-only (debug builds) | core, rules                 |
| `fresher-testing`     | `crates/testing` | fixture trees, fakes of the ports, the module harness and the category contract (dev only)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | core                        |
| `fresher-sandbox`     | `crates/sandbox` | the case files of a feature, their checks, the sandbox layout and its generator (a binary); also the demo worlds and the scenarios of the recordings (plan 038, exported to the UI with `ts-rs`); dev only, a dependency of the app and the tests alone                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | core, testing, macos, store, diagnostics |
| `fresher-e2e`         | `crates/e2e`     | end-to-end and golden tests of the core (tests only)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | anything                    |
| `fresher-app`         | `app/tauri`      | the composition root: real adapters, module registration, commands, the event channel                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | anything                    |

The "May depend on" column lists normal dependencies; `fresher-testing` is allowed as a dev-dependency of any crate,
and a module never depends on another module. The column is the constant `TABLE` (and `MODULE_ALLOWED`) of
[`scripts/check-crate-deps.ts`](../../scripts/check-crate-deps.ts), which reads `cargo metadata` and fails on any edge
outside it, and on a crate that is not in it (`npm run check:crate-deps`, in the pre-push hook and CI;
[`../quality.md`](../quality.md)). The scanner may depend on `fresher-macos` but does not: it reads folders through the
`FolderReader` port (its own portable `StdReader` in tests), and the app injects the macOS reader.

Rules of the layout:

- The core crates know nothing about Tauri; the shell knows nothing about rules' internals.
- **The core, the engine and the modules know nothing about the operating system** (the user's decision of
  2026-11-15: macOS first, Windows not ruled out). Every OS call is an adapter behind a port, and only `fresher-macos`
  and the adapters built on it are macOS-specific; a module names a known folder (plan
  [009](../plans/009-system-knowledge/readme.md), `KnownFolders`, `Pattern::Under`), never a macOS path such as
  `~/Library/Caches`.
- Only `fresher-cleaner` may call a deleting file system function (`std::fs`'s, or `fresher-macos`'s `remove_at`),
  at its single deletion point (enforced by Clippy's `disallowed-methods`; [`removal.md`](./removal.md)). The app
  gives the system's `Trash` to the cleaner and to nothing else; the engine reaches the cleaner only through the
  `Cleaner` port, with a confirmed plan.
- A test gets `Reach::Sandbox` (or a sandbox folder): the cleaner acts only below a folder that holds the sandbox
  marker. A development build outside a sandbox gets `Reach::DryRun` — every check on the real disk, no act, each item
  ends "a dry run" — and `DryRunTrash`, a Trash that refuses every call. Only a release build's composition makes the
  token for the real disk ([`removal.md`](./removal.md), "Reach and the sandbox").
- **Sandbox mode** (plan [007](../plans/007-safe-development/readme.md), a debug build only, `app/tauri/src/sandbox.rs`):
  `FRESHER_SANDBOX=<folder>` makes the composition (`sandbox_engine`) live entirely in a folder the sandbox generator
  made: its `home/` is `~` and the known folders (its `private/var/folders/xx/sandbox/T` and `private/tmp` the two
  temporary places), `.fresher-data/` the data folder, `home/.Trash` the Trash, the cleaner is
  `Reach::SandboxFolder`, and the protection is the real Mac's list joined with the sandbox home's and its temporary
  places' (`Protection::joined`). The walk's reader is the bulk reader seen through the sandbox's stated facts
  (`FactsLens` over `world.toml`'s `[[entry]]` lines, plan 017): an old status change, an owner, a flag or a socket
  that cannot be made on disk; the cleaner reads the disk. The scanner's avoid list is the places that prompt of both homes, so no scan raises a
  system prompt. Volumes, open files and commands stay real, read-only; the access is the stand-in `UnknownAccess` (the
  sandbox's world is not the Mac's, `docs/hacks/`); the running apps are never the Mac's
  but the sandbox's declared ones (`world.toml`, none without it: plan 016), Spotlight answers only the sandbox's
  listed apps and the apps `world.toml` declares elsewhere, and cannot be asked when it says `spotlight = "off"` (plan
  019), and the clock starts at the moment the
  generator wrote into `world.toml` and runs from there (`StartedClock`; the system's without one), so the case files'
  ages hold however long ago the sandbox was generated (plan 016); the process's IO policy is set
  only by the app's start, never by `sandbox_engine`, so the autotests run the same composition on fakes. The window
  shows a banner naming the sandbox and listing what its world simulates (`Build::Sandbox.simulated`, a list of `Simulated`: running apps always, Spotlight,
  access and installs when the world states them: "Simulated: open apps, Spotlight, access, installs."; a development build outside one: "nothing
  can be removed outside a sandbox"; nothing in a release build). A release build has no such branch.
- **Demo mode** (plan [038](../plans/038-demo-recordings/readme.md), a debug build only, `app/tauri/src/demo.rs`, beside
  sandbox mode): `FRESHER_DEMO=<absolute scenario path>` with `FRESHER_SANDBOX` (refused without it) sizes and places
  the window and registers two commands under `#[cfg(debug_assertions)]`: `demo_play` returns the scenario and the
  private texts (and writes the window's rectangle for the recorder), `demo_finished` writes the result and ends the
  app. Neither exists in a release build; the core is not involved.
- **The development run record** (plan [026](../plans/026-dev-run-record/readme.md), debug builds only,
  `app/tauri/src/dev_runs/`): when `FRESHER_DEV_RUNS` names a folder (set by `npm run dev`), the composition begins a
  run; the app subscribes it to the engine before the window loads and wraps the generated invoke handler, so
  every action the UI sends and every event but the scan's progress go to an append-only `.events.jsonl`, and a
  snapshot `.json` is rewritten after each scan and cleanup. The core, the engine and the modules know nothing of it.
- **A fresh start** (debug builds only, outside sandbox mode, `app/tauri/src/dev_fresh.rs`): `FRESHER_DATA_DIR=<absolute
  folder>` (set by `npm run dev:fresh` only, below the development identifier's data folder) makes the composition keep
  the app's own data there instead of the identifier's data folder; the folder must not exist yet (no `..`, no link),
  the app creates it; `FRESHER_PRETEND_NO_ACCESS=1` wraps the access probe (`app/tauri/src/pretend_access.rs`)
  so it answers Full Disk Access as denied until the invoke handler sees the user's Check again (`probe_system_access`
  or `refresh_access`); the window's focus keeps the pretence. It only narrows; a release build reads neither variable.
- External programs (the Docker CLI, `tmutil`) are called through the `CommandRunner` port, so tests use fakes. Each
  is named by its absolute path: the real runner (`ProcessCommandRunner`) refuses a bare name as not installed and
  never looks one up in `PATH`, which another program of the user can set.
- **The system's facts** (plan [009](../plans/009-system-knowledge/readme.md)): the engine's `Ports.system`
  (`SystemPorts`: known folders, installed apps, running apps, install records, small files) becomes one lazy `SystemFacts` per scan, handed to
  every module as `cx.system()`; the engine adds its own interests for the projects (`ProjectFinder::interests()`, in
  the core, so the module harness finds the same projects) under `ModuleId::system()` and, after the walk, asks the walk
  what it saw of them (`DiskWalk::subtrees`) and sets the projects before any `finish`. Nothing of it is written to disk.
  The engine also adds the Apps view's interests (`apps::file_interests`: every child of `Preferences`,
  `Preferences/ByHost`, `LaunchAgents`, `HTTPStorages` and `Cookies`) under `ModuleId::apps()`: their matches are
  dropped, and a small file there stays a node, so a settings plist or a launch agent of a few KiB is a part of an
  app's footprint. The interest set changed with them, so the first scan after that update reads the whole disk once.
  The system facts also hold the user's launch agents that name their program (`SystemFacts::launch_agents`, read
  once per scan through `InstalledApps::launch_agents`; plan 045), kept in the committed places beside the installed
  list, so the Apps view reads no disk.
- The UI gets everything it shows (names, descriptions, sizes, danger levels, the text of a refusal) from the core, as
  dictionary keys with arguments; the UI's own dictionary holds only its chrome. A technical detail (a tool's own
  message) travels as the arg `detail` (`DETAIL_ARG`), which no template names: the sentence stays plain and the UI
  shows the detail only on demand. An error's `Display` form is for logs and never reaches the UI.
- The IPC types are generated from the core's Rust types (`ts-rs`) into `app/ui/src/ipc/bindings.generated.ts`; a
  test keeps the file up to date.

## Ports

| Port             | Implemented by                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | Fake for tests                                                                             |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| `Clock`          | `fresher-system`'s `SystemClock`; in sandbox mode its `StartedClock`, from the moment in `world.toml`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | `FakeClock`                                                                                |
| `Trash`          | `fresher-macos`'s `MacTrash` (the system's Trash call; put back by `renamex_np`); in a development build outside a sandbox `DryRunTrash` (refuses every call)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | `FakeTrash` (a Trash folder inside the fixture)                                            |
| `OpenFiles`      | `fresher-macos`'s `MacOpenFiles` (the user's own processes, `libproc`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | `FakeOpenFiles`                                                                            |
| `CommandRunner`  | `fresher-system`'s `ProcessCommandRunner` (`std::process`, no shell; a 60 s timeout; the caller's cancel token kills it)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | `FakeCommandRunner`                                                                        |
| `KnownFolders`   | `fresher-system`'s `MacKnownFolders` (the macOS layout of a home folder; opens nothing)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | `FakeKnownFolders` (`home_layout` of a fixture root)                                       |
| `InstalledApps`  | `fresher-system`'s `MacInstalledApps` (the apps folders and one below, the older JetBrains Toolbox's folder four below; an app link read where it points; `Info.plist`, code signature; what it cannot read in `unread`; `find` by bundle id through Spotlight, `mdfind`, or a sandbox's declared apps; `bundle`: one bundle's facts (the measure by `lstat`, the entry's owner and flags, Spotlight's last-used date, the Homebrew cask that links it) through `BundleReader`, `BundleReader::stated` in sandbox mode; `launch_agents`: the regular `*.plist` files of the user's `~/Library/LaunchAgents` whose top-level `Program` is an absolute path (`fresher_system::launch_agents`, at most `MAX_PLIST` each, a link never followed; in sandbox mode the stated folder's); `is_as_listed`: the canonical-path check of the uninstall; `search_complete`: Spotlight knows the Finder and every mounted volume is indexed, `mdutil -s` through its own 10 s runner, a network volume never asked) | `FakeInstalledApps` (`partial`, `failing_search`), `installed_app`                         |
| `UserGroups`     | `fresher-system`'s `IdGroups` (`id -G` through the `CommandRunner`, read at first use and kept; a failure kept until the next run of the bundle facts, a cancelled read not kept); one shared by the bundle reader and the cleaner's check 8; `IdGroups::none()` in sandbox mode | `FixedGroups` |
| `Accounts`       | `fresher-system`'s `MacAccounts` (the entries of `/Users` and their owners, uid 501 or more, not the current user; no root, no program, nothing opened inside a home) | `FakeAccounts` (a list of names) |
| `SwapUsage`      | `fresher-system`'s `MacSwap` (`fresher-macos`'s `sysctlbyname("vm.swapusage")`: no root, no program; read only)                                                       | `FakeSwap` (`unknown()`: cannot read, the default; `used(size)`)|
| `RunningApps`    | `fresher-system`'s `MacRunningApps` (`fresher-macos`'s process table, each executable's bundles)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | `FakeRunningApps` (a script), `running_app`                                                |
| `InstallRecords` | `fresher-system`'s `MacInstallRecords` (the installer receipts in `/var/db/receipts`, read only; the version of macOS from its own version file)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | `FakeInstallRecords`, `changed_at`                                                         |
| `Cleaner`        | `fresher-cleaner`'s `DiskCleaner`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | `FakeCleaner` (records the executed plan)                                                  |
| `CleanupJournal` | `fresher-store`'s `FileCleanupJournal`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | `MemoryCleanupJournal`                                                                     |
| `DiskWalk`       | `fresher-scanner`'s `Scanner`, with the macOS reader in the app; `subtrees` answers what the last walk saw below a folder (sizes, newest folder time, newest file time) before the commit                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | `NaiveWalk` on a fixture tree                                                              |
| `FolderReader`   | `fresher-macos`'s `MacFolderReader` (bulk read; a folder past `PATH_MAX` is opened one name at a time from `/`, only up to 64 names: a deeper one is unreadable, so a hostile deep tree cannot make the walk quadratic); `fresher-scanner`'s portable `StdReader`; in sandbox mode `MacFolderReader` through `FactsLens`                                                                                                                                                                                                                                                                                                                                                                                                                     | `StdReader` on a fixture tree, through `FactsLens` for its stated facts                    |
| `SmallFiles`     | `fresher-core`'s `ReaderFiles` over the scanner's reader, as the app composes it (in sandbox mode over its stated lens); behind `SystemFacts::small_file`: a regular text file of at most 4 KiB, never a link                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | `DiskFiles` (the standard library, on a fixture tree), `NoFiles` (every read `Unreadable`) |
| `ChangeJournal`  | `fresher-macos`'s `MacChangeJournal` (FSEvents)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | `FakeChangeJournal` (a script)                                                             |
| `Volumes`        | `fresher-macos`'s `MacVolumes`: `identify`, `available` (what a cleanup measures), `space` (the map's volume)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | `FakeVolumes` (`with_space`, `answering_available`)                                        |
| `ScanCache`      | `fresher-store`'s `FileScanCache`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | `MemoryScanCache`                                                                          |
| `ScanPoints`     | `fresher-store`'s `FileScanPoints`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | `RecordingPoints`, in the engine's tests                                                    |
| `DiskState`      | `fresher-scanner`'s `TreeState`, returned by `DiskWalk::commit`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | `FixedDiskState` (a tree from paths and sizes)                                             |
| `SettingsStore`  | `fresher-store` (`FileSettingsStore`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | in memory, in the engine's tests                                                           |
| `AccessProbe`    | `fresher-system`'s `MacAccess` (`fresher-macos::privacy`: the guarded places, checks that never prompt, its own tries remembered); in sandbox mode the app's `UnknownAccess`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | `FakeAccess` (any state, guarded places, tries)                                            |
| `SystemUi`       | `fresher-system`'s `MacSystemUi` (`/usr/bin/open` with a settings pane's address, `-R` and a path, or `open_folder`: `-a Finder` and a folder's absolute path, refused unless `lstat` shows a folder reached through no link, never opened, so nothing at it is launched; `open_website`: the fixed `https://getfresher.app/#install`, in the default browser)                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | `FakeSystemUi` (records every call)                                                        |
| `FinderSettings` | `fresher-system`'s `MacFinderSettings` (`defaults read com.apple.finder FXRemoveOldTrashItems` through the `CommandRunner`: `1` is After30Days, `0` or a missing key Never, anything else Unknown; it never writes a setting)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | `FakeFinderSettings` (a fixed answer)                                                      |

The stand-ins until a later plan are listed in [`../hacks/`](../hacks/README.md).

## Data

No database: the app keeps its own state in small plain files, with nothing to install.

- **The data folder** is `~/Library/Application Support/app.getfresher.fresher/` — never inside a scanned root. The app
  passes it to `fresher-store` (`DataFolder::open`); the store never looks it up itself.
  **The former id's data:** on the first start of `app.getfresher.fresher` (its data folder not there yet), the shell
  copies `settings.json` and `cleanups.jsonl` from 0.1.0's folder, `io.github.alexsergey.fresher/`, once the
  single-instance lock is held: a temporary name, then a rename that never replaces a file; a failure is logged and
  the app starts without that file (`app/tauri/src/former_data.rs`, plan 048). The scan cache is not copied and the
  former folder is left as it is; it reads only the app's own two folders, so it is not a scan.
  **One instance:** the shell holds an advisory lock (`flock`) on the data folder itself while it runs
  (`app/tauri/src/instance.rs`), so a second process of the same identifier does not start; nothing is written for it
  and the system drops it when the process ends. Opening the bundled app again is handled by macOS, which activates
  the running copy (the shell brings its window forward on the reopen). The folder is private to the user, so no other
  account can hold the lock; a relaunch releases it before the new copy starts.
  A development build (`npm run dev`) runs with `app/tauri/tauri.dev.conf.json`: the identifier
  `app.getfresher.fresher.dev`, so its data folder, single-instance lock and permission grants are separate; a
  debug build with the release identifier refuses to start, and so does a build without debug assertions with the
  development identifier (it would really remove and record nothing) or with its page not embedded (a plain
  `cargo build --release` or `tauri dev --release` loads it from the `devUrl`, whose port anything may serve).
- **`settings.json`**: `{ "format": "settings", "version": 1, "values": { "<key>": <value>, … } }`. Values are checked
  against the settings schema in the core (pure); an unknown key or a broken value falls back to its default and is
  reported, never a crash. Each setting carries its **group** (where the settings screen shows it: `general`, `scan`,
  `ignored`, `permissions`, or `module` for every module's) and its **effect** (`now`, or `next-scan`: a change marks
  the last scan, or the scan running, and the UI offers "Scan again to apply it"; the app never rescans on its own). The
  kinds are `switch`, `number`, `choice`, `folders` (`~`, `~/…` or a plain absolute path, never a protected folder),
  `ids` (of categories, modules or groups, checked by what they hold: `IdOf`) and `paths` (the ignore lists).
  `reset_settings` puts every setting but the ignore lists back to its default in one save.
- **The ignore list** (`core.ignore.modules`, `core.ignore.groups`, `core.ignore.categories`, `core.ignore.paths`):
  the engine keeps a scan's ignored findings in memory but leaves them out of every answer and plan, so a restore
  shows them again without a rescan; the cleaner gets the ignored paths as protection. An ignored group hides every
  registered module of it (resolved through the registry when the lists are taken), whatever the module's own entry
  says; `ignore` refuses a module or a group nobody registered. Ignoring a module is not `<module>.enabled`: the
  module still runs, and its findings are only hidden. The overview says which modules are hidden and why
  (`Overview.hiddenModules`, each `{ module, by }`, `by` the module's own entry or its group), so the UI never
  works it out. `ModuleInfo.group` carries each module's group and `ModuleInfo.choices` its choices (`ChoiceInfo`: a name and the categories it selects, with its two texts); the engine's `hidden_modules` resolves the lists. `ignore` and `restore_ignored` change the lists through the same check and
  save as `update_setting`. The app's own commands beside the engine: `pick_folder` (the system's folder picker,
  `tauri-plugin-dialog`, called from Rust only) and `get_own_data` (the footprint below). Since plan 039 two more: `get_agreement` (the text, its version and whether
  the current one was accepted; a read) and `accept_agreement(version)` (an action; `AgreementChanged` for another
  version). The acceptance is two settings of a group the screen never shows (`core.agreement.version` and
  `core.agreement.accepted-at`), written only by `Engine::accept_agreement`; every prepare and every confirm checks it
  (`BlockedReason::Agreement`, after the settings file and before the journal; [`removal.md`](./removal.md), "Fail
  closed"). Since plan 047 three more, for the first-run screen: `get_onboarding` (`OnboardingView { due }`, a read
  of memory: due when the first-run answer was never given and Full Disk Access, as the engine last knew it, is
  `Denied` or `Unknown`), `answer_onboarding` (an action, idempotent; `SettingsReadOnly` on a settings file that is
  not `Loaded`, so a broken file is never replaced by it) and `probe_system_access` (the screen's Check again: the
  system's permissions only, as the window's focus checks them, never a module's tool; then the status). The answer
  is the hidden key `core.onboarding.answered` (a switch, default off, `SettingGroup::FirstRun`): never a row,
  refused by `update_setting` as unknown, written only by `Engine::answer_onboarding`, kept by a reset.
- **The build's flags** (plan 043): `flags.toml` at the root says what a build ships with, one table per flag (`about`,
  `type`, `values`, and its `release` and `development` value). `app/tauri/build.rs` reads it before the build
  (`build/flags.rs`), applies the override `FRESHER_FLAGS=name=value,...` of the build's own command line, and writes
  `FLAGS: BuildFlags` into `OUT_DIR` (`src/flags.rs` includes it); the compiler holds the rest (a flag without a
  field, a `type` that is not the field's, a value without a variant). The build fails on a file or an override that
  breaks the shape (not TOML, a missing or other key, an empty `about`, fewer than two or repeated or non-kebab-case
  values, a `release` or `development` outside `values`, an override naming an unknown flag, a value outside the
  flag's, a flag twice or an item without `=`). Nothing reads the file at runtime: a flag is the build's, not the
  user's. The UI reads the flags only from `AppInfo.flags`.
- **The High switch** (plan 042; `HighLevel::{Offered, Withheld}`, `crates/core/src/danger.rs`): a required argument
  of `Engine::new` and `Engine::with_cleanup`, set by the app from `FLAGS.high` (`app/tauri/src/compose.rs`, `sandbox.rs`;
  `offered` in 0.2.0, `withheld` in 0.1.0; sandbox mode follows it too); tests and the sandbox autotest pass
  `Offered` (a case file with `high = "withheld"` runs as a build that withholds High). `Withheld` (`crates/engine/src/withheld.rs`)
  leaves out of every answer a finding whose own level or category is High: pages, `finding`, totals, the found size,
  `explained_under`, "Can be freed" on the map, a module's categories and choices (an empty choice dropped), its
  left-outs, insight parts at High, an app page's footprint items of a High kind and an Apps row's parts of a High
  kind; and it refuses with `CommandError::HighWithheld` every prepare holding a High item (first in
  `rehearse_and_keep`, before the agreement and settings checks), `pick_own_item` and `prepare_uninstall(_,
Everything)`. `AppInfo.flags.high` reports it to the UI. The rule:
  [`../restrictions/deletion-safety.md`](../restrictions/deletion-safety.md), "High is withheld when the build says so".
- **Atomic writes**: a temporary file in the same folder, `fsync`, then a rename.
- **The version policy**: every file the app writes carries `format` and `version`. What holds the user's decisions or
  history (settings, the cleanup journal, history points) is migrated forward one version at a time; what can be
  rebuilt (the scan cache) is discarded on a version change. A file from a newer version of the app, or one that could
  not be read, is never overwritten: the settings are read-only and the defaults are used in memory. A broken settings
  file is moved aside to `settings.broken.json` on the first save.
- **The footprint**: one folder, a budget of 50 MB (`FOOTPRINT_BUDGET`), measured by `DataFolder::footprint()` without
  following links.
- **The session files** (plan 062, `crates/store/src/session/`): `session.json` is the clean-exit marker
  (`FileSessionMarker`: `{ format, version, state: running | ended, log }`, written atomically; `begin` reads how the
  last session ended, `LastSession`, and writes `running`, `end` writes `ended`; a broken file counts as ended, so a
  doubt never alarms; a marker that cannot be read or written never stops the start: the session runs without one and
  the last session counts as first or ended). `session.log` is the session log's file (`FileSessionLog`), written
  only while the user's switch "Record a log file for this session" is on, never in `settings.json`: a start rotates
  the last one to `session.previous.log` by rename, and the file stops at 1 MiB (`SESSION_LOG_CAP`) with a last line
  saying so, so two files at most. The lines come through `fresher-diagnostics`' redaction first; the store only
  writes them.
- **Clearing the scan cache** (plan 062, `ScanCache::clear`): every slot's file that exists is written again as an
  empty file, atomically; none is created and none deleted. An empty file reads as no cache (no warning, a free slot),
  so the next scan is a full one (`FullScanReason::NoCache`). It is not a deletion: the cleaner is not involved.
- **The scan cache** (`FileScanCache`, behind the core's `ScanCache`): fixed slots, one per scan scope —
  `scan-1.bin`, `scan-2.bin` (current) and `scan-1.previous.bin`, `scan-2.previous.bin` (previous). A save of a
  scope renames its current file over its previous one and writes the new one atomically; a new scope takes a free
  slot or the one written longest ago. Each file is a binary envelope — `FRSHSCAN`, its format version, the scope
  key, the stored length and a CRC-32 — around the scanner's body compressed with deflate level 1. A file is capped at
  8 MiB on disk (`CachePolicy`), so the cache takes at most 32 MiB of the footprint budget. A broken, foreign, older
  or newer file is discarded (one full scan, never a wrong result) and never overwritten except by a save into its
  slot. The cache never deletes a file: rotation is a rename, so it never holds more than its four files.
- **The scan tree's `newest`** (plan 044; `Node.newest`, `Tree::newest`): the later of `modified` and `changed` (the
  status change, so a file copied or restored with an old `modified` still counts) of the files, links and special
  entries below a folder, as read by the walk (`fold`), `.DS_Store` left out and a folder's own time left out. It is
  the node's own value until `freeze` and its subtree's after, as the sums are, so the tree needs no second walk for
  it; a folder with anything below it not read in full is never listed on Folders. A rescan keeps it from the cache for a copied folder and
  takes the new listing's for one read again, so it is never older than the truth: a file that went may leave a folder
  newer than it is until the next full scan.
- **The cache body** (the scanner's `codec`; tree format 7, which stores each node's `newest` as a delta from its
  parent's right after the modification time): its own tree format version, the time the state was taken, the roots with
  their volumes and journal positions, the avoid list, the interest fingerprint and the claims table; then every node
  of the frozen tree depth-first, children in name order — its name front-coded against the previous sibling, its
  flags, child count, own bytes, modification time, hits, for a node with hits its status change, access and inside,
  owner and access (one byte), all as variable-length integers — then the hard link and clone groups. Totals are not
  stored: the reader sums them again. A body that does not read whole is refused (one full scan). A body whose file
  would pass the cap (measured compressed, as the store writes it) has its smallest subtrees with no hit, claim or
  unreadable folder collapsed into their folder (totals and counts only) until it fits; one that does not fit even
  then is not saved.
- **Rescan** (the scanner's `rescan`): every committed scan is saved to the cache with each root's journal
  position, taken before the walk read anything. A scan the user starts (`WalkMode::Auto`) loads the cache, checks it
  is of the same roots, volumes, avoid list and interests, asks the change journal what changed since (`ChangeJournal`,
  FSEvents), reads again only those folders with their parents and the unreadable ones, copies the rest of the tree,
  then reads a sample of the copied folders: one difference the journal does not name when asked again (a folder it
  names then changed after the rescan first asked it, or just before, since the system numbers a change a little after
  it is made; the cached tree is then patched again with that answer, so the folder is read as it is now), a gap in
  the journal, a position older than two weeks or too many changes, and the scan is full (`WalkSummary::fallback` says
  why; for a failed check, the first folder that differed, as a path inside its root, and what differed in it). The
  engine logs the reason and keeps it for the last scan (`Engine::fallback`), which the development run record writes;
  the interface never shows it. The progress of one walk only rises: a rescan that becomes full has reported what it
  walked again, the full walk counts from zero, and the scanner passes on only the counts that pass the highest seen, so
  the bar holds until the full walk passes them. A cache of another avoid list is refused (`OtherAvoidList`), since
  reading only the changes would then be wrong. The cache never shows a result by itself: at launch the engine starts
  nothing (no scan, no restore of the last result; rule 10), and the first scan the user starts after a restart is a
  rescan of the cache the last one saved. The places walked outside the roots are never served from the cache: a rescan
  walks each again in full, whatever the journal says (it reports no read, and a status change through a hard link
  elsewhere moves no event in the folder).
- **Places outside the scan roots** (`WalkRequest.places`, the engine's `places.rs`): the user's temporary folder and
  `/private/tmp` (`KnownFolder::is_walked_place`), when a registered module's interest is anchored in one, enabled or
  not, it lies outside the home, and no scan root holds it or lies in it, are walked as roots of their own after the
  scan roots: only the interests anchored in a place match there, a folder of another user is listed as itself and
  not entered (`NotScanned::OthersFolder`, which leaves the scan complete), and `<UserTemp>/TemporaryItems` is never
  opened (`NotScanned::SystemItems`, never a reason to ask for Full Disk Access). A place that is missing or cannot
  be read is not scanned, with why, and never stops the walk. The places are not in the cache's key (changed places:
  `OtherRoots`). The cleaner counts the last scan's places as roots; the engine skips a place the cleaner's
  protection (`Cleaner::protection`) refuses for ever; the storage map shows each place as a root of its own, named
  by its known folder (`VolumeMap.places`).
- **The scan in memory** (the scanner's `walk`, `tree` and `matcher`): one parallel pass, a worker per core (at most 16) taking folders from one queue, each folder read in one bulk call per batch of entries, every entry matched
  against every module's interests with one lookup, and one aggregator building the tree. Files under 1 MiB are
  folded into their folder (a small hard-linked or cloned file keeps only its identity, in the link and clone tables);
  larger files and matched files are nodes of their own; hard links and clones are counted once. Each node keeps its
  entry's access for the user (the owner of the home folder) in one byte — owned, writable by the mode bits, the
  three locks — read in the same bulk call; a match's entry facts (removability) come from its node and its
  parent's. The committed tree is the `DiskState`.
- **Queries** (the engine's `disk.rs` over the last committed `DiskState`): `disk_roots`, `disk_node`,
  `disk_children` (by size or by name, paged), `largest_files`, `items` (plan [035](../plans/035-large-files/readme.md): the files and folders the Largest screen
  offers, in one pass), `search_names` (case ignored, in memory, a lowercase
  copy of the names built by the first search) and `unreadable_places`, every limit capped at 500. A query reads the
  state's `Arc` outside the engine's lock, so it never blocks a scan; `NoScan` before any commit, `StaleNode` for an
  id of another state. The IPC commands come with the screens that use them (plans 003 and 012).
- **The storage map** (the engine's `storage/`; the section "The storage map" below): `storage_map` in three phases
  — before any scan the configured roots' volumes, all "Not scanned yet"; during a scan the findings so far (ignored
  ones left out) as "Explained" on the volume of their root; after a commit the full map of the state — one map per
  volume holding a root, the home's first. `storage_meaning` (one volume's by-meaning groups, ending with its parts)
  and `storage_place` (a page of the by-place view, opened through the folders that are almost all one child, or at
  the folder asked for a step of the breadcrumb: `Descent::{Through, Stay}`) read the last state; a place is refused
  with `Busy` while a scan runs. The `Shares` of a state are built by the first query after a commit or a change of
  the ignore lists and kept beside the state; the volumes (`Volumes::space`, through the cleanup ports) are read at a
  scan's start and commit, or once before the first scan, never per query, and the committed volumes are kept beside
  the committed state.
- **The webview keeps nothing**: the window runs `incognito`.
- **The cleanup journal** (`FileCleanupJournal`, behind the core's `CleanupJournal`): an append-only JSON-lines file,
  `cleanups.jsonl`, private to the user (`0600`). A header line `{"format":"cleanup-journal","version":3}`, then one
  record per line tagged by `type` — `begin` (every item of the cleanup: its path, identity, the parts after the
  subject of an item of several paths (`more`, each with its identity; version 2), action, category, finding key,
  reason, danger level and sizes), `item` (its outcome, where it landed in the Trash and, for an item of several
  paths, how many parts went: `went`; since version 3 the outcome may be `partly-deleted` or `partly-moved`, with how
  much of the item was `gone` when the cleanup stopped), `end` and `put-back` (with the parts of an item of several paths it brought
  back: `back`) —
  in forms of the file's own, not the IPC types. A path is a string when it is UTF-8 and `{"bytes":"<hex>"}`
  otherwise. Write-ahead: `begin` is synced before it returns (and a new file's folder before it), the engine syncs
  the items every 50 and every second, `end` and `put-back` are synced. A torn last line (a crash) is skipped and
  counted when reading, and the next record starts on a new line; a `begin` with no `end` reads as interrupted. Ids
  continue from the highest in either generation. A file from a newer version or one that cannot be read makes the
  journal read-only, and a cleanup is refused; a file that is not a journal is renamed to `cleanups.broken.jsonl` at
  the next write; an older version is read through the migrations line by line and becomes the previous generation
  at the next write. **Rotation**: when a `begin` finds `cleanups.jsonl` at 4 MiB or more, the file is renamed over
  `cleanups.previous.jsonl` and a new one starts, so a cleanup never spans two files and the journal keeps about
  8 MiB of the 50 MB budget (a hundred cleanups of a hundred items take 6.9 MB); the oldest generation drops off by
  that rename. History reads the previous generation, then the current one, line by line. `since(moment)` gives every
  cleanup begun at or after a moment, of both generations, with its outcomes and put backs: what "you cleaned" is summed
  from ([Growth](#growth)).
- **Scan points** (`FileScanPoints`, behind the core's `ScanPoints`; plan
  [056](../plans/056-growth-since-last-scan/readme.md)): `points.jsonl`, private (`0600`), a header line
  `{"format":"scan-points","version":1}`, then one line per point, in forms of the file's own. A point is the totals of
  one full-scope scan (the roots include the home) that ended `Completed` or `Partial`: categories and modules with
  their ids and plain names, the largest 30 apps (`TOP_APPS`) and 20 top-level folders of the home (`TOP_FOLDERS`),
  the rest summed, the home volume's used, free and capacity, the time, the app's version and each category's
  revision. Nothing ignored is in it, and no path, finding or item name. A point line over 64 KiB is refused. Plan
  [010](../plans/010-history/readme.md) added what a comparison needs: the macOS version (`macos`); for a category
  everything the scan saw of it beside what is offered (`whole`); the categories looked for in full that hold nothing
  (`empty`, only from a completed scan); for an app its data folders whole (`data`) and a number of their names
  (`names`); and for a category, an app and a folder a number of what was ignored or, for a category, could not be
  judged or was passed over for lack of access (`without`). The version stays 1, since every new field is optional on
  read and left out when there is none: 0.4.0 appends to a file of 0.5.0 and keeps its lines, and 0.5.0 reads the older
  lines. The file never passes 1 MiB: an append that would pass it drops only the oldest points it needs room for and
  rewrites the file atomically. A newer version or an unreadable file is never written; a broken file is renamed aside,
  never deleted. **At a scan's end**, on the scan's thread, in this order: the engine builds the point from the report
  it holds, reads the history (`ScanPoints::past`, the points as `PastPoint`, oldest first), compares, reads the cleanup
  journal when there is a point to compare with, publishes `ScanFinished`, then appends the point, so it is never
  compared with itself. A history that is missing, newer, broken or unreadable means no growth, and a failed append is
  logged; neither changes the scan. `past` is read at a scan's end (above) and when History's tab Disk over time opens or
  a pair of scans is chosen ([History](#history)), and nowhere else; nothing is read or written at the app's start. A
  `PastPoint` carries what both need: the outcome (`Completed` or `Partial`), the home volume's used, free and capacity,
  the apps' names and the folders. A file that is not a points file reads as no scans yet, and the next scan moves it
  aside.
- **The Trash view** (plan [037](../plans/037-trash/readme.md); `TrashView`, one `TrashLine` per Trash folder that
  holds something, built by `Engine::trash`, read by the `get_trash` command). A line is `index`, `volume` (a name,
  none for the home's own), `waiting` (what is there, in bytes on disk, or none when it is not known),
  `fromCleanups` (what this app's cleanups put there) and `goneBy` (a moment). The folders are the home's Trash, the
  Trashes of the volumes (`<mount point>/.Trashes/<uid>`) and, in sandbox mode with `--real-trash`, the Mac's home
  Trash; an item that landed elsewhere is never counted. `fromCleanups` comes from the cleanup journal: every item of
  every cleanup still found in a known Trash, each item's allocated size once; an item put back, emptied from the
  Trash or replaced counts nothing, and one that went only in part counts as an item and adds no size, for its size
  there is not known: the sums may be too small, never too large (`Completeness::Partial`). `waiting` is the last
  scan's measure of the folder (a scanned node of its state) plus what cleanups moved there since that scan, never below
  `fromCleanups`; with no scan of the folder it is none.
  There is no walk of the Trash of its own, so the first number stays the scan's measure until the next scan
  ([`../known-issues/app-trash-waiting-stale-after-emptying.md`](../known-issues/app-trash-waiting-stale-after-emptying.md)).
  `goneBy` is the latest end of a cleanup in that Trash plus 30 days, only when Finder's setting says After30Days and
  the date is still ahead. A line is left out when there is nothing waiting and no share. No path crosses the IPC:
  the UI names a Trash by its `index`, and `open_trash(index)` refuses an index that is not in the last answer
  (`unknown-trash`). The app never empties a Trash, and nothing in the core can: `open_trash` only asks the system to
  open the folder in Finder.
- Whole states kept for a comparison down to folders (plan 010, not in 0.5.0) will choose their files in their own
  plan, under the same policy.

## The storage map

Plan [012](../plans/012-storage-map/readme.md): where the space of a volume went, in parts that add up to its
capacity. The core holds the types (`StorageMap`, `VolumeMap`, `MapPart`, `PartKind`, `SummaryPart`, `RemainderReason`,
`MeaningGroup`, `PlaceView`, `DiskSpace`); the engine builds them; the UI draws them and decides nothing.

- **The parts**, in this order, each with a core-given name, description and danger tone: Explained (the findings of
  the modules; the only part offered for cleaning), Your folders (scanned, claimed by no module), Not scanned yet
  (during a scan only), the remainder (used space the scan did not measure), the system's volumes, the virtual
  memory volume, the user's other volumes by their own names, the disk's own space (capacity minus free minus every
  mounted volume's used space), and Free. `VolumeMap::new` is the only way to build a map and refuses parts that do
  not add up to the capacity or come out of order.
- **The summary** (`VolumeMap.summary`, `SummaryKind`, plan 042): what the disk card draws, the parts merged in the
  core into five, always in this order, each with a core-given name and one-sentence description
  (`core.storage.summary.<kind>.*`): Can be freed (Explained), Your files and apps (Your folders, Not scanned yet, the
  remainder, the other volumes), macOS (the system's volumes), System space (the virtual memory volume and the disk's
  own space) and Free. The UI draws only the summary; the detailed parts stay in the core for the by-meaning and
  place queries.
- **The remainder always says why**: its reasons are folders the scan could not read (with the permission that would
  show them), the Mac's other accounts, local snapshots and the file system's bookkeeping, and files that changed
  while the scan ran. The other accounts (plan [058](../plans/058-other-accounts/readme.md)) come from the `Accounts`
  port (`MacAccounts`, the owners of `/Users`' entries, no root), read once at each scan's commit, never at the start
  or on a query; the reason is added only on the home's volume, when the remainder is 1 GB or more, second in order
  after the unreadable folders, and names the accounts, never their sizes. A failed read gives no reason. The disk
  card shows the line under its legend. The remainder is "Outside the scanned folders" when the roots do not cover
  the volume, and then its second description reads "Apps and the system's data, which the scan did not look at". A
  part with no reason is not drawn; there is no catch-all part ([`../rules.md`](../rules.md), rule 3).
- **The volume** (`Volumes::space`): capacity (the container's, `f_blocks`), this volume's own used space
  (`getattrlist`, `ATTR_VOL_SPACEUSED`, the only `unsafe` for it, in `fresher-macos`'s `ffi`), free, purgeable
  (shown beside Free, never counted in it), its kind, and the neighbours: the mounts of the same disk number with the
  same `f_blocks`, each with its role (system, virtual memory, other).
- **One claim per byte** (the engine's `shares.rs`, `attribution.rs`): every owned node of the state
  (`DiskState::owned`, and `find` by path) is counted by the claims' rule on the tree's own sizes. The deepest owner owns
  its subtree, an outer owner keeps its sizes minus the owners nearest inside it, a node inside a counted owner is wholly
  explained, and an owner whose category or path is ignored is unclaimed: its bytes fall to the user's folders, never to
  an outer owner.
  Apps are found by bundle id (`NewFinding::for_app`: a module that knows the app names it, see
  [`modules.md`](./modules.md)), so an app's data folders, its bundle and its findings are one group.
- **By meaning** (`meaning.rs`, scoped to one volume's roots): the apps largest first, the categories no app names, the
  named places (the Trash) and the largest of the user's folders, then Your folders; every byte of the roots is in
  exactly one leaf, and the volume's other parts are appended at the end (`append_volume_parts`). **By place**
  (`place.rs`): a folder's children largest first, each with its explained size; the UI dropped it with plan
  [027](../plans/027-scan-screen/readme.md) and it is back as Largest, Browse (plans
  [035](../plans/035-large-files/readme.md) and [044](../plans/044-largest-folders/readme.md), the section "The
  largest files" below), read-only, with its way up as a breadcrumb.
- **The three phases** (`query.rs`): no scan, scanning and complete (the phase is in the map, `MapPhase`); a query
  takes what it needs under the results' lock and builds after letting it go, so none blocks a scan.
- **After a cleanup** (`query.rs`, `cleaned_under`): the complete map takes out the tree's sizes of every path the
  cleanups since the commit removed whole (`Results::keep_cleaned`): a permanent delete leaves the root, a move to the
  Trash leaves Explained and stays in the root among Your folders (the Trash is the user's folder). The cleanup reads
  the state's volumes again at its end, so Free and the remainder follow too; no rescan, nothing read on a query. Of an
  item removed in part only the whole parts that went are taken out. The
  by-meaning groups stay those of the scan until the next one.
- **Budget**: the shares of a scan of the `LARGE` tree take under 50 ms and 5 MB
  (`crates/e2e/tests/storage_budget.rs`, run by hand; [`../testing.md`](../testing.md)).
- The commands are `get_storage_map` and `get_storage_meaning(volume)` (`app/tauri/src/storage_commands.rs`;
  `get_storage_place` was removed by plan 035; the by-place view lives on as Largest's Browse, `get_largest_place`,
  read-only since plan 044, and `Engine::storage_place` has no caller in the UI). The storage map's sandbox case file (plan 012/05) is not built yet: it
  waits for plan [007](../plans/007-safe-development/readme.md) to be merged into `main`.

## Apps and uninstall

Plan [036](../plans/036-uninstall/readme.md): the user picks an installed app, sees everything tied to it by bundle id
and uninstalls it as one item. An engine view over the last committed scan, like the storage map; not a module (an app
is not junk, and a module's findings land on Clean up). The core holds the types and the texts (`crates/core/src/apps/`:
`AppSummary`, `AppDetail`, `FootprintItem`, `PartKind`, `KeptReason`, `NotOffered`, `UninstallChoice`, the two
categories), the engine builds them (`crates/engine/src/apps/`), the UI renders them.

- **The list** (`list.rs`): the apps of the installed list over the last committed scan, never any of Apple's
  (`com.apple.`, the system's apps folder), never Fresher's own bundle, and only a bundle directly in `Applications` or
  `~/Applications` or one folder below that the protection passes. Each row is offered or carries one reason, the first
  that holds: not measured, installed by a package manager (a Homebrew cask link), needs an administrator, locked or
  protected (`Removability::of` the bundle's entry), open (the app or a helper is running, asked again at each listing
  and at prepare). When the installed list could not be read the view says so and lists nothing. The bundle's facts
  and the cleaner's check 8 come from one pure rule, `fresher_core::entry_facts` (`crates/core/src/stat_access.rs`,
  plan 045): write access by the owner's, the group's (the user's groups, `UserGroups`) or the others' bit, and the
  parent's locks without its no-unlink flag ([`../restrictions/deletion-safety.md`](../restrictions/deletion-safety.md),
  "No administrator rights"), so the row and the rehearsal never disagree.
- **Two copies of one app** (plan 045): the listed copies of one bundle id are twins; the copy macOS opens, the
  carrier (`fresher_core::carrier`, `crates/core/src/system/version.rs`: the newest `version`, then `build`, by
  `compare_versions`; at a tie the one directly in `/Applications`, then fewer path components, then byte order),
  carries the data they share. Such a part (named by the id, or an own-team group container no app of another id
  shares) is kept `SharedWithCopy` on every other copy, whose row leaves it out of its size and says "An older copy of
  {app} {version}. Its settings are shared and stay." (`OtherCopy::Older`, or `Other` when not older). On the carrier
  it goes only with Everything, and only while every other copy is offered now; else it is kept there too. The storage
  map attributes a twin id to the carrier. The list keeps the copies together where the largest of them stands, the
  carrier first (`list::filtered`); another copy's row names the carrier (`AppSummary.copyOf`) and has the mark "Maybe
  an old version" or "Another copy" (`OtherCopy::badge`), the carrier's says how many copies are listed
  (`OtherCopy::copies_badge`).
- **The footprint** (`footprint.rs`, `places.rs`): pure over the committed state and the installed list. A const table
  of places (caches, logs, saved state, launch agents, web data, settings, support, containers, group containers); a
  part is a first-level child named by the app's bundle id or a helper's (`BundleId::names`, the longest naming id
  wins), never by name, a vendor prefix or a look-alike. A part is kept, listed and never in a plan, when another
  installed bundle names the id, the group container's team is shared, the node is a link, a container needs other
  apps' data and it is not granted, the node was not read in full or the user ignored it. When the installed list is
  incomplete every part but the bundle is kept. Plan 045 adds `Preferences/ByHost/<id>.<host id>.plist`,
  `Application Scripts/<id>` (a container) and the launch agents whose `Program` is inside the bundle (from the system
  facts; an agent run from another copy's bundle is named from the carrier, `Naming::CopyProgram`, and goes with that
  copy).
- **The measure** (`cache.rs`): the bundle's size, owner and last-use date are read once per committed state, on
  demand, on at most four threads, outside every engine lock, and cancelled when a scan starts; a gate keeps two
  listings from measuring twice. "Last used" is the later of Spotlight's date and the newest change of the app's own
  caches, saved state, settings and support, never the executable's access time. A measure tells how far it got by
  `AppsMeasuring { done, total }`: `0` first, then at most one every 50 ms (the scan's throttle, `throttle.rs`),
  each counted and sent under one lock so `done` never goes down, and `total` last unless it was cancelled; a list
  answered from the kept facts sends none.
- **The uninstall plan** (`uninstall.rs`): `prepare_uninstall(app, choice)` builds one engine-made finding of the
  category `core.uninstall-keep-data` (Medium, the default choice) or `core.uninstall-everything` (High): the bundle,
  then the parts the choice takes, as one item that moves together (`MoveTogether`; a bundle alone is a plain move to
  the Trash). At most 64 paths, else the uninstall is refused, never truncated. The finding is never in the results, on
  Clean up or in a total; the ordinary prepare, rehearsal, confirmation, journal and put back run unchanged. On the
  carrier, Everything also takes each other copy's bundle (`FootprintKind::OtherCopy`, listed right after the bundle,
  counted in the choice and never in the row), in the same item; a non-carrier offers one choice, "Remove this copy"
  (`KeepData` relabelled, `ChoiceView::this_copy`), and its Everything is refused (`NotOffered::OtherCopy`). The other
  copies travel in the pending plan (`Purpose::Uninstall.copies`): at confirm `judge_again` refuses with `PlanGone`
  when the carrier or its copies changed or a copy is no longer offered or on disk as listed, and App Management is
  asked for every bundle. The bundles App Management guards go first in the item, so a refused one ends it before
  anything moved. Each choice carries its sizes by kind (`ChoiceView.parts`) and its danger.
- **The context** (`cleanup/context.rs`): the plan's context holds the apps folder as a root only for an uninstall;
  every other plan (a cleanup, a Largest pick) refuses both apps folders (`Protection::with_refused`), and put back adds
  no refusal. The protection itself lets through only a whole `.app` bundle in an apps folder
  ([`../restrictions/deletion-safety.md`](../restrictions/deletion-safety.md)). The plan is made from the listing and
  refused unless `InstalledApps::is_as_listed` holds: the canonical path equals the listed path byte for byte, and the
  bundle is a real folder with `Contents/Info.plist`; it is asked at prepare and again at confirm, with the running
  apps asked anew.
- **The paths that went**: the paths of an uninstall item that moved (the first parts of a partly done one) leave the
  results and join the state's gone paths, so the list and Largest hide them until the next scan.
- **App Management**: a capability that is never probed. `NotAsked` until the first uninstall, then learned for the
  session from the outcome (`apps/management.rs`; [`permissions.md`](./permissions.md)).
- **The commands** are `get_apps(query)`, `get_app(app)`, `reveal_app(app)` and `prepare_uninstall(app, choice)`
  (`app/tauri/src/apps_commands.rs`); the engine reveals only a listed app's own path.
- **UI**: the screens `apps` (the list, filters, "not used for"; while a scan runs, Clean up's scanning card,
  `screens/scan/scan-progress-card.tsx`; then "Measuring your apps · n of m" with its bar from `AppsMeasuring`, the line
  alone before the first count and after the last; an offered row has its own **Uninstall…** button, outside its open
  action) and `app` (the footprint item by item, the notice, Uninstall…); both open the uninstall dialog
  (`product/uninstall-dialog/`, plan 045): the choice at its top, then the plan's bar by kind and its items. Opening it
  prepares keep-data and a switch prepares the other choice again; each prepare has its request token, and an answer to
  an older request is dropped, so the plan shown is the one confirmed. The sidebar lists Clean up, Suggestions, Largest,
  Apps, Review, History and Settings. The cleanup state carries an `origin` (`selection` or `uninstall`): a finished
  uninstall keeps the Clean up selection, and a refusal of the confirmation shows on Review for either origin.
- **While High is withheld** (plan 042): an app's page offers only "Keep my settings" and lists no file of a High
  kind, an Apps row shows no part of a High kind nor counts its bytes, and an uninstall of everything is refused.

## A cleanup in the engine

`crates/engine/src/cleanup/operation.rs` runs a confirmed plan on its own thread; what the cleaner does with each item
is in [`removal.md`](./removal.md).

- **The events**: `cleanup-started`, `cleanup-items` (the outcomes, in batches), `cleanup-progress`, `findings-removed`
  when findings left the results, `cleanup-finished`. `cleanup-progress` tells of the one item in hand for 5 seconds or
  longer, at most once a second: its place in the plan, the seconds, the stage and, where parts can be counted, how many
  went of how many. The cleaner calls the engine for it from its watching thread, under a lock: the engine only
  publishes and sets a flag. When an item told of ends, its outcome goes out at once with those waiting before it. No
  progress follows its item's outcome, nor `cleanup-finished`. The recent problems and the run record ignore it.
- **An item that went in part** (`ItemOutcome::in_part`: a stop, or a failure after something of it went) is not
  removed: its finding stays in the results with the size of the scan, and the report adds no size of it. That size is
  no longer true, so `Results::in_part` keeps the item's paths, less the whole parts that went, and the plan builder
  leaves out any finding at or below one of them (`SkipReason::Changed`) for as long as that size is in use: a scan's
  finding until a scan begins, a row picked in Largest until a scan commits a new disk state, so a cancelled scan does
  not free it. After a panic of the cleaner the item in hand is held back the same way. An uninstall is not held back: a
  part of the app, its bundle or another copy's at or below such a path counts as size zero with `Completeness::Partial`
  (or `Unknown` when it never was measured) in the list, the page and the plan until a scan commits a new disk state
  (too small, never too large), and the cleaner tells growth from the size it had before (`PlanItem::growth_base`). The
  whole parts that went leave the results, the map and the Largest screen as any removed path. The Trash line, the
  storage map and the growth say what they do with it in their own sections.

## The largest files

Plan [035](../plans/035-large-files/readme.md): the biggest things the user owns that no module explains, listed so
the user can choose one. The core judges, the UI renders.

- **Three views** (the engine's `largest/`), each its own query: **Files** (`largest`: items below the home, ranked by
  allocated size, ties in path order, filtered by kind, place and `Unchanged`, paged by `MAX_PAGE` = 100; a plain
  folder is never one of them), **Folders** (`largest_folders`, plan 044, below) and **Browse** (`largest_place`: a
  folder's children, the home first, a folder opened through the breadcrumb; read-only: no pick, only going in, Show
  in Finder and Ignore). The items come from
  `DiskState::items` (one depth-first pass over the committed tree, never entering owned nodes, links, hidden names,
  `Library`, `.Trash` or `.app` bundles), at the minimum of the setting `core.largest.min-size` (10, 50, 100, 500 MB or
  1 GB, default 100 MB), at most `MAX_ITEMS` = 10 000 kept, computed once per state and minimum and kept beside the
  state. Cloud-only files are not listed (they take no space).
- **The judgement** (`judge.rs`): every row is offered or withheld with one reason, in a fixed order (explained, library,
  trash, hidden, app, link, not seen, standard folder, protected, holds explained, read in part, ignored, offered). One
  function, `judge_reached`, answers for the Files rows, the Folders rows, the pick and the plan: it also asks every
  folder above the row whether it opens, so a row inside a package, a claimed folder or a protected place is never
  offered. A folder holding an ignored path is withheld but still opens; a folder holding any claimed node is
  withheld.
- **Ignored paths** (plan 051): a path on the ignore list, and everything under it, leaves every view: Files and
  Folders never list it, Browse leaves it out of the page and its total, as a removed row. It is hidden, not
  subtracted: a folder above it keeps its whole size, as the disk holds it.
- **Folders** (plan 044; `largest/folders.rs`): the folders of the home that nothing changed in for long, so the user
  can look at them in the Finder and decide; since plan 052 a listed folder can be ticked and removed whole, as a pick. `DiskState::left_alone(root, rule, min, before)`
  answers the highest folders below a root, read in full, of at least `min` allocated bytes, whose `newest` (above) is
  older than `before` (`LeftAlone`: the folder and its newest change; largest first, ties in path order, no cap),
  entering only what the items' rule enters (no package, link, hidden name or folded subtree). `min` is the setting
  `core.largest.folder-min-size` (500 MB, 1, 5 or 10 GB; default 1 GB), `before` is the state's `taken` minus the days
  of the stale projects' setting (`Settings::stale_days`; its definition `STALE_PROJECTS_UNUSED_FOR` lives in the core,
  so the module and the engine read the same one), never the clock. The engine maps each answer by a verdict, the ignore
  list read first:

  | Answer                                          | Verdict | Why                                                                                       |
  | ----------------------------------------------- | ------- | ----------------------------------------------------------------------------------------- |
  | on the ignore list, or under an ignored folder  | drop    | never listed, even when it holds explained items (ignored wins)                           |
  | holds an ignored path                           | enter   | not listed; its other children may be                                                     |
  | offered, or withheld as holding explained items | list    | a plain folder of the user's, or one holding what Scan explains, with its whole size      |
  | withheld, a standard folder or one above it     | enter   | not listed; its children may be                                                           |
  | withheld for any other reason                   | drop    | explained, library, trash, hidden, app, link, not seen, protected: nor anything inside it |

  A folder a cleanup removed is skipped. Nothing is kept beside the state: the page is computed per request
  (`FoldersQuery { offset, limit }`, answered as `FoldersPage`: `FolderRow`s with the place from `~`, `newest`, `LeftFor`
  in months under two years and then in years, `project`, true when the folder holds a `.git` folder, `offer` (the
  judgement of `judge_reached`: a folder holding explained items is listed but withheld, so it has no tick and says
  why) and `picked`; and the totals, the home's sizes, `min_size` and `days`, so the UI computes none).
- **The pick**: `pick_own_item(node)` is refused (`NotOwnItem`) unless the judgement answers offered at that moment (below
  the home, never the home itself, not removed since the scan), and for a plain folder unless the Folders list holds it
  at that moment, with the settings as they are (plan 052): a file, a package or a folded subtree from Files, or a
  folder from Folders, never a folder of Browse. The answer is a finding of the core's category `core.own-file` (danger
  High, `Removal::MoveToTrash` of the whole item), kept in `Results.own` apart from the scan's findings: never in a
  total, a card, the map or a findings page. A folder holding a `.git` folder takes the reason
  `core.own-file.reason.project` (it may hold work not committed or pushed; no `git` is run). The plan builder adds the
  picks still offered (judged again at prepare and at confirm, by the same judgement, not by the list); a pick inside
  another picked folder is left out of the plan as `Covered` and counted once, and the UI's selection summary adds
  nothing for it either. A removed pick leaves the lists until a rescan.
- **The commands** are `get_largest`, `get_largest_folders`, `get_largest_place`, `pick_own_item` and `reveal_node`
  (`app/tauri/src/largest_commands.rs`). `reveal_node(node)` shows a node below the home in the Finder
  (`Engine::reveal_node`, through the system UI port): the UI names the id, the engine holds the path; it removes
  nothing. `ignore` takes a row too, `IgnoreTarget::Node { node }` (plan 051): the engine resolves the node as
  `reveal_node` does (`NoScan`, `Busy`, `StaleNode`, `NotOwnItem` for the home, a path outside it or one removed) and
  adds `IgnoredEntry::Path`, the entry Clean up's "Ignore this item" adds; its findings leave Clean up, and Settings →
  Ignored restores it on both screens.
- **UI**: the screen `screens/largest/` (`Screen` `largest`; Files, Folders and Browse as tabs; the filters and a
  selection bar for Files' picks; `folders-list.tsx` with the usage bar and the three tiles, `browse-view.tsx` with no
  tick, only Open) and the components `product/own-item-row/`, `product/folder-row/` (`FolderRow`) and
  `product/middle-path/` (a long place is cut in the middle, the last two segments whole); the sidebar lists Clean up,
  Suggestions, Largest, Apps (plan 036), Review, History and Settings. Every row of Files, Folders and Browse ends with
  the ⚙ menu of Clean up's rows (`screens/use-largest-row-menu.ts`, plan 051): Show in Finder, a separator, Ignore this
  item, both by the row's node; the lists are asked again on an ignore change.
- **Shown while the build's `largest` flag is `shown`** (plan 043): the sidebar and the navigation leave Largest out
  otherwise. Largest is shown in 0.2.0 (hidden in 0.1.0). A pick is High, so its files are removable only while the
  build offers High: the core refuses `pick_own_item` (`HighWithheld`) while High is withheld. The two queries are
  still answered; nothing in the UI asks them while Largest is hidden.

## Problems and reasons

Plan [011](../plans/011-diagnostics/readme.md). No raw technical error reaches the user. A problem the user sees has
one of three forms, each with its carrier:

- **A refusal** (a command that could not run): `Refusal { text }`, built from a `CommandError` by the app; the UI
  renders `text`.
- **A reason** (why something is missing, skipped or blocked): a typed enum of the core that turns into a `Text`
  (a dictionary key with args) in the answer that holds it.
- **A module's problem** (its part failed, or it left an item out): `ModuleError::Failed { reason }` or
  `out.left_out(LeftOutItem)`, each with a text the module declared in `ModuleDescriptor::with_problems`.

The rules of the shape:

- A `Text` is the only thing the UI shows. The sentence says what happened and what to do next, in plain English.
- A technical detail (a tool's own message) is the arg `detail` (`DETAIL_ARG`); no template names it, and the UI shows
  it only behind "Details" (`product/problem-text`).
- An error's `Display` form is for the log and never reaches the UI; a test serializes every `CommandError` and
  checks that no refusal holds its `Display`.
- A module's declared key must have a text, name no `{detail}`, and be used by a run; an undeclared failure or
  left-out reason fails the module's contract test (`UndeclaredProblem`, `DetailInSentence`).

| Type              | Made by                                   | Shown by                                                 |
| ----------------- | ----------------------------------------- | -------------------------------------------------------- |
| `Coverage`        | the engine, per scan (what was read)      | the overview and the storage map                         |
| `NotScanned`      | the engine's storage map before a scan    | the storage map's "Not scanned yet"                      |
| `RemainderReason` | the storage map (a part that is no file; `OtherAccounts { names }` since plan 058) | the storage map's remainder lines |
| `SkipReason`      | the cleanup plan builder                  | the review screen, per item                              |
| `Failure`         | the cleaner, per item                     | the result summary, through `ProblemText`                |
| `BlockedReason`   | the cleanup plan builder                  | the review screen, per item                              |
| `ModuleOutcome`   | the engine, per module (`ModuleFinished`) | the module section, through `ProblemText`                |
| `LeftOutCount`    | the engine, summed from `out.left_out`    | `LeftOutLines` under the category, from `ModuleFinished` |
| `Hold`            | a module, on a finding (`NewFinding::held`) | the held-back findings (`FindingSet::HeldBack`), at High |

### The recent problems and the scan's numbers

Plan [062](../plans/062-diagnostics/readme.md). Beside the three forms above, the engine keeps what the user may need
to say when something went wrong, for the Advanced page and the report; it is memory only and of this session:

- **`RecentProblems`** (`crates/engine/src/problems.rs`): at most 50, the oldest dropped and counted. `Bus::publish`
  hands each event to it first. It keeps a module's failure (`module-failed`), a scan that stopped (`scan-stopped`,
  but not one a module's failure already explains, and not the user's own cancel) and a cleanup's failed items, one
  per kind of `Failure` with their count (`cleanup-failed`). A refusal of a command is not kept: it shows where it
  happened and its warn line is in the log. A problem holds a time, a kind and a `Text`, never a `detail` or an
  argument that is a path.
- **`ScanStats`** (`LastScan.stats`, `crates/core/src/diagnostics.rs`): the entries read, the folders not read, the
  folders not entered on purpose, the findings, why a rescan read every folder (`FullScanReason`), and the phases'
  milliseconds (`ScanPhases`: permissions, walk, modules, commit, total) on the engine's clock. The reason can carry a
  path, so the Advanced page and the report show only its kind.
- **The session log** (`crates/diagnostics`, `SessionLog`): the app's own `tracing::Subscriber` (no
  `tracing-subscriber`), a ring of 2 000 `info`, `warn` and `error` lines. Each field's value is redacted before it
  is kept: the home becomes `~`; a value that is one path in the home is kept whole; a value with any other `/` is
  left out whole; a value is cut at 300 characters. `fresher_diagnostics::Report` renders the report from the same
  lines and the stats; the shell keeps the text it showed under an id, and the file it writes is that text.

### Left-outs

A module that recognizes an item and does not offer it reports `out.left_out(LeftOutItem { category, reason, sizes,
path, title, subject })` (the name `LeftOut` is taken by a cleanup plan's view): the item's path and its title as its
finding would carry it, and its `subject`, the open app's name when the reason is about one app (a plain name, data, not
a text). Every reason has a kind (`LeftOutKind`), declared by the module with `ModuleDescriptor::with_kinds`: **kept for
good** (`Kept`: in use or never a candidate by its nature, such as the version you use or a socket), **needs an
administrator** (`NeedsAdministrator`: the system's or another user's item), **locked** (`Locked`: by the user in
Finder), **recent** (`Recent`: held back only by time: changed within the days set in Settings, an app removed lately, a
log written lately) or **needs a step** (`NeedsStep`: held back until the user does something: an app is open, a
download runs, a list could not be read, Fresher could not tell, a partial scan). Every module lists every reason; a
reason it does not list needs a step (shown, never offered). The kinds by module are in
[`../categories/README.md`](../categories/README.md), "Left out: held back, kept for good, or not Fresher's to remove".
The engine sums the left-outs per (category, reason, subject) into `LeftOutCount` (saturating, the weakest completeness)
in `crates/engine/src/left_outs.rs`, with the reason's kind, and keeps the `LEFT_OUT_SHOWN` (10) largest items of a
count of any kind but kept as `shown` (`LeftOutEntry`: title, path, sizes; the larger first, then by path); a kept count
lists none, so the event stays bounded by the module's categories and reasons. Once summed, a needs-a-step count gets
its `step` (`LeftOutCount::finish_step`): the title of what the user can do, built by the engine, never the UI, from the
text `<reason>.step` (`step_key`) with the count's allocated size as `size` and its subject, when known, as `subject`
("Quit Xcode to free 1.2 GB"); a count of another kind has none. The open-app reasons of Xcode, app caches, dev caches,
local AI models, temp, downloads, JetBrains and app leftovers give the running app's name as the subject. The contract
requires the step text of every needs-a-step reason (`MissingStep`), lets it name only `{size}` and `{subject}`
(`StepArgs`), and refuses a `{subject}` in it when a run leaves out an item of that reason without a subject
(`StepWithoutSubject`). It sends them with `ModuleFinished.left_out`, sorted by category, then by reason key, then by
subject (none first), for every outcome (completed, failed, cancelled, panicked). A left-out whose category is not the
module's own is dropped and logged once as a warning, and the contract refuses it (`ForeignLeftOutCategory`); an
undeclared reason is counted (as needing a step) and logged once. A left-out of a category in the scan's ignore list, or
of an ignored module or a module of an ignored group, is not counted, and a category's details drop a left-out-only
category once it, its module or its group is ignored. The paths stay on the Mac like a finding's (rule 6); the dev-run
record carries them as it carries findings. Left-outs are event-only: they are not in the scan cache; the app starts
with no result, so they come with the scan the user starts. The rules engine reports none yet.

A card and a category's details with something offered hold only what can be cleaned (the user, 2026-12-05). Every
left-out count but a kept one is on Suggestions (plan 061), unless it takes nothing on the disk (plan 064), and none is on
Clean up: a step line under "Needs a step from you" and a held-back line under "Held back for now" (the sentence is a
toggle that opens its items by name, short path from `~`, full path in the tooltip, and size, then "And N more items").
Only a category with no offered item shows its lines in its details, as folded bars, its kept counts among them ("3 items
kept (1.4 GB): This is the version you use."), and no size and count in its header.

What Fresher cannot remove is never offered (plan 060). A finding whose removability is not `removable` (it needs an
administrator, the user locked it, macOS protects it) is in no category total, no `found`, no "can be freed" on the map
and no plan of a whole category: `Overview.unremovable` sums it per removability and `get_findings` pages it with
`set: unremovable`; a plan naming it by id still refuses it. A module's left-out reason may be of the kinds
`needs-administrator` or `locked` (`ModuleDescriptor::with_kinds`); those counts list their items like the recent and
needs-a-step ones. Suggestions gathers both under "Only you can remove": a card in the attention colour led by a key
icon, one folded line per reason with what the user can do, each finding with Show in Finder (by its id). Nothing in it
can be ticked, and the module tiles and the details no longer show those lines.

A finding may be **held back** by time (plan 061): a module reports an item it would offer but for its age as a
finding marked `NewFinding::held(Hold::Recent, newest)` instead of a `Recent` left-out. `held` sets the hold, the
finding's `unchanged_since(newest)` (so a held item cannot be made without the time it is held by, and the cleaner's
check 12 skips it when anything in it changed after the scan) and raises its danger to High, so Review, the plan's
highest level, the confirmation's High tick and the High switch all treat it as High with no other code; with High
withheld it is withheld like any High finding. The engine keeps a held finding out of every category total, `found`,
"can be freed" (the map and `explained_under`), the claims (`resolve_claims` takes only the unheld findings, so the
map's shares are as they were for the left-out; nor is its path among the raised paths the High switch hides from the
map), the Apps pages and the map's apps, and the whole-category branch of the plan builder; a removable held finding
is not in `Overview.unremovable` either. It stays in the findings by id, so it is
planned only when the user picks it by id, and the cleaner checks it again like any finding. `get_findings` pages
it with `set: held-back`; removability wins over a hold, so a held finding the app cannot remove is on the
`unremovable` page and in `Overview.unremovable` like any finding it cannot remove.

### Insights

A module may also describe space it does not offer (`out.describe(Insight)`, plan 032: Docker). The engine collects
them per module and sends them with `ModuleFinished.insights`, whatever the outcome, dropping a repeated identity of one
module with a warning. An insight is text and numbers: never a finding, never in a total, the storage map, the scan
cache or the journal, and nothing in it can be selected; the UI keeps the last scan's insights per module from the
event. An insight also says its section (`Tool`, a tool's card, or `Holder`, what a part of the disk keeps), where a
holder's space is freed (`place`, a text) and what it stands for on the disk (`size`, zero when unknown; Docker sets its
"On your disk" figure). The shown commands are text; no code path of the app runs one.

The user's own holders (the Photos library, Mail, Messages' attachments) are the module `user-data`'s, sized from the
walk's tree ([modules](./modules.md)). The system's holders are the engine's, not a module's (plan 061;
`crates/engine/src/holders.rs`): at the end of a scan
the user started that got through (never a stopped one), after the modules' `ModuleFinished` and before
`ScanCoverage`, the engine reads the swap in use (`SwapUsage`, a counter of the system, no root) and the start-up
disk's `Update` neighbour from the volumes the scan read at its start, and describes each at or above 1 GiB as a
`Holder` insight of the core (`SystemHolder`: "Swap in use", "A macOS update waiting", each with its place). It keeps
them in its results under the core's module id `core` and sends them with `InsightsChanged { scan, module, insights }`,
even when there is none; the results and the UI ignore the event of another scan, and the UI replaces that module's
insights (adding an entry for `core`). Nothing of it leaves the Mac.

Check again (plan 061; `crates/engine/src/recheck.rs`): a module whose descriptor says `with_recheck()` may describe
again, only when the user presses a card's button, through `Module::recheck` (the default describes nothing). Docker
keeps what its last `finish` saw of each runtime's socket and disk file and asks the running runtimes again with it,
through the same read-only CLI call as in a scan. `Engine::check_insights(module)` refuses while a scan or a cleanup
runs (`Busy`), before any scan (`NoScan`) and for a module unknown or that does not recheck (`UnknownModule`); it runs
nothing for a module that is off or described nothing in the last scan. It builds a fresh context (the system's facts
gathered anew, the module's settings, its own cancel token), keeps only the insights the module describes (a finding
or a left-out is dropped with a warning), withholds parts as the High switch says, replaces the module's insights in
the results while the last scan is still the same, and sends them with `InsightsChanged`. A module's failure keeps the
old insights and is only logged: the card itself says its tool's state.

### Suggestions

What Fresher found but does not tick is summed in `Overview.suggestions` (plan 061; `crates/engine/src/suggestions.rs`),
so the sidebar's count, the Suggestions ring and the Clean up tile read one figure. The engine keeps each module's last
left-out counts and insights in its results from `ModuleFinished` (memory only, never stored, cached or journalled;
forgotten when the next scan begins) and sums, per section in order, the lines the section draws and their allocated
sizes:

| Section     | A line is                                                                                                   |
| ----------- | ----------------------------------------------------------------------------------------------------------- |
| `step`      | a `NeedsStep` count, or a place the last scan did not enter (not for a tool, nor a `not-applicable` access) |
| `tool`      | a `Tool` insight, adding its `size`                                                                         |
| `held-back` | a removable held finding, or a `Recent` count                                                               |
| `only-you`  | a reason the app cannot remove something for, its findings and counts merged: at most three                 |
| `holder`    | a `Holder` insight, a module's or the system's, adding its `size`                                           |

A section with no line is left out, and so are `Kept` counts, hidden modules, ignored categories and ignored findings
(the current ignore lists; the High switch through the findings and left-outs it already withholds). A held finding
inside another finding about a path adds its line but not its size (what holds it counts it already), and a held
finding holding others adds its size less the outermost of them that are not held back, so no byte is counted twice.
While a scan runs, the last scan's coverage adds no step. Nothing of it is in `found` or "can be freed".
`Overview.suggestionsTotal` is every section together (the lines and the sizes added, the weakest completeness wins;
zero before a scan): the summary's centre reads its sizes, so the UI adds nothing up.

Plan 064 makes the figure lighter:

- **A line that takes nothing is not a line.** A count, a held finding or an Only you reason whose sizes are
  `allocated == 0` and complete (`Sizes::takes_nothing`) is dropped before counting; a section left with no line is
  absent. An incomplete zero is unknown and stays. Tools and holders are never dropped, and a coverage step, which has
  no size by nature, is never a zero line. `get_findings` with `set: held-back` leaves them out too, so its `total`
  agrees with the section.
- **A notable line is one worth a look**: a `step` count or a `held-back` line (a held finding by its own size, or a
  recent count) of at least the threshold on the disk, every coverage step, and every line of the other sections.
  `SuggestionTotal` and `SuggestionsTotal` carry `notable` beside `lines` (every line that is not a zero line, the small
  ones too) and `sizes` (the sums of the notable ones only, as the screen lists only those). The sidebar's count, the summary's title, the Clean up tile and the
  tabs read `notable`. When lines are left but none is notable, the summary and the Clean up tile say "Only small
  things" with no size; the sidebar shows no count, and a tab its name alone.
- **The threshold** is the core setting `core.suggestions.min-size`, "Smallest suggestion to show" (10 MB, 50 MB,
  100 MB by default, 500 MB, 1 GB; effect `Now`, so no new scan), read by the engine on each `overview`.
  `Overview.suggestionsMinSize` is the figure it used, so the interface splits its lines at the same number and never
  reads the setting itself.

### Growth

What grew since an earlier scan, and what the user cleaned since then (plan
[010](../plans/010-history/00-design.md), which argues every rule). **Whatever cannot be compared is silent**: a growth
missed once is better than a wrong one. The comparison is pure logic in the core (`crates/core/src/growth/`), the
engine joins it with the journal (`crates/engine/src/growth.rs`), the UI draws it. The numbers are one value,
`GrowthRules::DEFAULT`.

- **The reference** is the newest point made at least 20 hours and at most 730 days before this scan. One for the whole
  result, so every number on screen has the same "since", and a second scan at once says the same as the first.
- **What is compared**: an app by its data folders, a top-level folder of the home by its size (never `Library`,
  `Applications` or a hidden one), a category by the smaller of the growths of `whole` and `size`, so an app that was
  closed or an item that turned old is not growth. Each must be in both points and known in full in both, with the same
  `without` there and in every point between; an app also with the same `names`, and installed in both; a category with
  the same revision. Growth under 100 MB is not told, nor what shrank. A point of 0.3 or 0.4 serves only folders with
  nothing ignored inside them now.
- **`by_status`**: a category that fills up when an item's status changes, with no byte added, is never compared
  ([`../categories/README.md`](../categories/README.md), "By status").
- **An item a module could not judge** (`out.not_judged(category, path)`, [`modules.md`](./modules.md)) goes into the
  category's `without`: the same items in both scans compare, another one is silent once.
- **What was not seen in full** makes a category's `whole` partial, so silent: a module says so with
  `out.known_in_part(category)`, and the engine says it of every category of a module with a place the walk did not read
  (`crates/engine/src/seen.rs`).
- **The cleaned sums** (`crates/engine/src/cleanup/since.rs`): the sizes of the items cleaned since the reference, in
  all and by category. An item put back, skipped, failed, partly done or ignored counts nothing. Growth is net of what
  was cleaned; the two numbers are never added or subtracted.
- **In memory with the result** (`KeptGrowth`), gone when a scan begins; a scan that was stopped or does not include the
  home has none. **A cleanup** drops the growth of each category, app and folder it touched, removed in part or whole,
  and of an uninstalled app, and the sums are read again. **A put back** does the same for the places it tried. **An
  ignore** drops the growth of what held the item, and the sums are read again under the new lists, as after a restore;
  a restore does not bring the growth back, its history starts again at the next scan.
- **What crosses the IPC**: `Overview.growth` (`since`, `macos` when it was updated in between, the five largest apps
  and folders, each with whether Apps has a row of it, how many more, the categories with their growth and cleaned size,
  the cleaned total; null when there is nothing to tell) and `AppSummary.grew` (`by`, `since`), on the copy of an app
  macOS opens. No path, no new command; `get_overview` reads no file for it.

### History

The disk over time and two scans compared (plan [010](../plans/010-history/02-charts/readme.md)). Pure logic in the core
(`crates/core/src/history/`), read by the engine (`crates/engine/src/history.rs`) only when asked, drawn by the UI. The
numbers are `HistoryRules::DEFAULT` (12 tiles, 8 lines a list, 14 days for a dashed line) and `GrowthRules::DEFAULT`
(100 MB). **Nothing is drawn that was not measured**: a link between two scans exists only where they may be compared.

- **`growth::change`** is the change of a value between any two points, and the shared predicates (same revision, same
  `without`, nothing partial, unbroken in every point between, same capacity) are the ones part 01's growth uses;
  neither weakens the other.
- **The timeline** (`timeline.rs`): one `HistoryScan` per point; the used space and each category as a series, one
  `SeriesValue` per scan with its `Link` to the scan just before: `none` (no line), `joined` (a solid line) or `gap`
  (dashed, more than 14 days). The tiles are the categories the registry has now, not hidden now, not `by_status`, the
  largest first, at most 12; a tile's change is over the newest unbroken run of its series, from 100 MB.
- **The pair**: the newest scan and its Clean up reference by default, so History and the Clean up card say the same
  "since"; when two scans share one second, the nearest earlier scan with another time is taken.
- **The comparison** (`compare.rs`): the disk, the apps and top-level folders (places), the categories, each more or
  less by at least 100 MB, what was cleaned between the two scans (the journal), and notes (`older-scan`,
  `partial-scan`, `other-disk`) where a part cannot be compared. A reversed pair is put in order.
- **What is hidden now**: a category, module or folder ignored now, a category the registry no longer has and a
  `by_status` category are not shown. The High switch does not hide High categories: History describes the disk and
  offers nothing to remove.
- **Commands**: `get_history` (the `History` with the timeline and the default pair, or a `problem`: `newer` or
  `unreadable`) and `compare_scans(pair)` (a `ScanComparison`, or null when the file no longer has a scan of the pair).
  Neither is refused during a scan or a cleanup; each reads the files anew. No path crosses the IPC.
- **The findings** (plan [010](../plans/010-history/03-analyzers/readme.md), `findings.rs`; the numbers are the
  four fields `run`, `span`, `least` and `findings` of `HistoryRules::DEFAULT`): `history::findings` names what keeps
  growing and what came back after a cleanup, with how much and about how much a day, and acts on neither. **Keeps
  growing**: an app, a top-level folder or a category that grew at every step of a run of at least 3 scans, ending at
  the newest scan, over at least 3 days and by at least 100 MB; every step must be comparable under the predicates
  above and strictly larger. **Came back**: a category that was cleaned with Fresher (at least 100 MB) and holds at
  least 100 MB more at the newest scan than at the first scan after the cleanup, over at least 3 days. One finding a
  subject (a category found both ways is told as came back), the largest growth first, at most 6. The finding
  carries only a category id, an app's display name or a folder's single name, times and sizes. The engine adds
  `cleanups_since` (`cleanup/`): each cleanup of the journal since the oldest kept scan, summed by category with the
  ignore lists of the moment, items put back left out; only times, category ids and sizes reach the core.
  `get_history` fills `History.findings` and reads the journal only when the history holds at least 3 scans
  (`CAME_BACK_SCANS`, what a came-back needs), so opening the tab Disk over time reads the journal too; nothing reads
  it at the app's start, at a scan's end or in the background. Measured in release: 14.7 ms for a 1 MiB points file
  and a 4 MiB journal (limit 100 ms). In TypeScript the type is `HistoryFinding`, since `Finding` is a scan's.

### A failed start

`app/tauri/src/start_failure.rs`: when setup fails, the app logs the error, destroys the half-started main window (a
hidden web view would still run script and call commands without their state), manages a `StartFailed` marker and
shows the native dialog with the plain sentence `core.start.failed` (a development build adds the error under it; a
release build never does). The dialog does not block the main thread: its callback ends the app with exit code 1.
`shell::on_run_event` holds an exit with no code while the marker is there, so closing the last window or Cmd-Q waits
for the dialog.

### Permissions in the shell

When the main window gains focus, `shell::on_focus` probes the permissions again on a blocking thread
(`tauri::async_runtime::spawn_blocking`), never on the event loop's; the engine publishes `access-changed` when
something changed. The commands are `refresh_access` (the same check and every module's tool check, answering the
status), `probe_system_access` (the first-run screen's Check again: the focus's check only, answering the status),
`open_access_settings` (takes a `Capability`, never an address or a path) and `relaunch` ("Reopen Fresher": refused
while a cleanup runs, otherwise the engine is shut down and the app restarts). `reveal_finding` ("Show in Finder" on
an item the app may not remove) takes a finding's id, never a path: the engine shows that finding's own path through
`SystemUi::reveal`, and refuses an id of another scan (`unknown-finding`) and a tool's object (`nothing-to-reveal`).
`check_insights` (a suggestion card's Check again) takes a module id: the engine checks that module's tool again and
publishes `insights-changed`; refused while a scan runs, before any scan and for an unknown module.
`open_website` (Settings → Updates, "Open getfresher.app") takes no argument: the engine asks
`SystemUi::open_website`, which opens the website's download section in the default browser at an address the core
holds; the app itself makes no request ([`../restrictions/privacy.md`](../restrictions/privacy.md), "No network").
`app/tauri/Info.plist`, merged by the bundler, holds the five reason strings of plan 006's design and no other usage
key (`app/tauri/tests/info_plist.rs`).

### Diagnostics in the shell

`diagnostics::Session` (`app/tauri/src/diagnostics/`) is managed once the instance lock is held: the session log, the
clean-exit marker, how the last session ended and the report the dialog shows. Six commands (plan 062): `get_diagnostics`
(the macOS version, the chip, the access status, the last scan with its stats, the recent problems and the log's
state, all from memory), `record_session_log { on }`, `get_previous_exit`, `prepare_report { paths }`, `save_report
{ id }` and `clear_scan_cache`. `prepare_report` renders the report (`fresher_diagnostics::Report`) and keeps the text
under a new id, only the latest; `save_report` takes that id, never a path or a text, refuses an unknown or replaced one
(`report-gone`) before the system's save dialog opens, and writes exactly the kept text to the file the user picks (a
cancel answers `cancelled`; a failed write is `storage`, logged with the io error's kind only). `clear_scan_cache`
(`settings_commands`) empties the walk's cache through the engine, refused `busy` while a scan or a cleanup runs, and
answers the data folder's new `OwnData`.

## UI

The interface, as plan [003](../plans/003-base-ui/readme.md) built it; its design argues every choice
([`00-design.md`](../plans/003-base-ui/00-design.md)): the visual language "Graphite and Iris", the motion system, the
components and the screens. React, TypeScript and plain CSS Modules over one cascade of layers; no component, animation,
router, state or CSS library. The baseline is Safari 16.0 (macOS 13, the minimum).

### Folders and boundaries

```
app/ui/src/
├── design/    generic, knows nothing of the product; every text comes in by props
│   ├── tokens/  base/  motion/  icons/        tokens, the cascade, the motion hooks, the icon allowlist
│   └── primitives/  data/  feedback/  layout/  effects/      one folder per component
├── product/   the app's components: take the core's types, render texts through i18n
├── screens/   the frame and the screens (scan, category, review, cleanups, settings): wire state to product
├── state/  ipc/  i18n/  locales/  test/
└── gallery/   the dev-only gallery: every component in every state (`gallery.html`, never in `dist/`)
```

The import boundaries, enforced by ESLint (`@typescript-eslint/no-restricted-imports`, one config per folder in
`eslint.config.ts`):

- `design/` imports `design/` and React; only `design/icons/` imports `lucide-react`. Never `product/`, `screens/`,
  `state/`, `ipc/` or `i18n/`.
- The design layer's `primitives/menu/` (a button's menu of actions, with the keyboard and focus handled) stands beside
  `primitives/tooltip/`; the card's settings menu is built on it, and so is a finding row's (`Menu.tabIndex` keeps
  a trigger out of the tab order when its row is not the list's focused row). The virtual list has one tab stop on its
  rows and the focused row's controls follow it; the arrow, Home, End, Page and Space keys act only from the row
  itself, a key on a control inside a row is the control's.
- `product/` imports `design/`, `i18n/` and types from `ipc/bindings.generated` (`import type`). Never `ipc/index`,
  `state/` or `screens/`: it takes its data by props.
- `screens/` imports everything above, `state/` and `ipc/`.
- `gallery/` imports `design/`, `product/` and `test/`. Never `state/` or `ipc/index`.
- Only `ipc/` imports `@tauri-apps/api`.
- `screens/` and `product/` never read an error's `message` or `code` (`no-restricted-syntax` in `errorDetailConfig`
  of `eslint.config.ts`): they show the core's text. The lint matches names (`e`, `err`, `error`, `reason`, `failure`,
  `cause`, and `.error` of a refusal), so it is a tripwire, not a guarantee: an aliased or destructured read slips
  through, and review catches it.

### Themes

Plan [059](../plans/059-theme-groundwork/readme.md) laid the groundwork; no second theme exists yet (idea
[Themes](../ideas/themes.md)).

- **The slot**: `index.html` and `gallery.html` name the theme on the root, `data-theme="graphite"`. Graphite's values
  are the default block of `design/tokens/semantic.css` (`:root, ::backdrop`); another theme is a block
  `:root[data-theme='<name>'], [data-theme='<name>'] ::backdrop` holding the same token names, `color-scheme`
  among them.
- **Only semantic tokens in styles**: outside `design/tokens/`, no stylesheet writes a colour value (the contrast
  test), reads a palette token of `primitive.css` or writes a radius in pixels (the token use test,
  `design/tokens/usage.test.ts`). A radius off the scale gets a token named for what it rounds (`--radius-card`).
  The contrast test checks every theme block.
- **Props say what, not how**: a `design/` component's props describe meaning (`variant`, `tone`, `level`, `size`),
  never a look (a colour, a radius in pixels). A theme can then redraw a component without touching its callers.
- **Where a form would change**: a theme that draws a component differently does it behind the component's props, a
  `design/` component for a control or a frame, a `product/` component for the form of data (the disk card's ring).
  The data and the logic stay in the core, `state/` and the screens' hooks. The choice of a form per theme is built
  with the first theme that needs it.

### State

- **The store keeps totals, not findings**: the engine status, progress, module outcomes, the overview (totals per
  category and `Overview.found`), the settings, the access status, the dictionary, the last failure. A category whose
  findings add up to nothing (every size zero and completely known) has no total, so no tile. A batch of findings only
  marks the overview stale; `state/refresh.ts` asks `get_overview` at most 4 times a second during a
  scan and once more at its end; progress reaches React at most 10 times a second.
- **The storage map** (`state/connect.ts`, `state/reduce.ts`): the store keeps the core's `StorageMap`, asked with the
  overview and again when a scan starts or ends; the UI draws only each volume's five-part summary
  (`VolumeMap.summary`). The detailed parts stay in the core for its by-meaning and place queries; no screen asks
  for them now.
- **Clean up** (`screens/scan/`, plans 042 and 061; the screen kind is still `scan`): a toolbar ("Scan", when the last
  scan finished as "2 minutes ago", formatted by `i18n/relative-time.ts` from the core's time and an injected wall
  clock, `state/wall-clock.ts`, which in a sandbox follows the core's clock (`AppInfo.now`, its world's) so a fresh scan
  reads "now"; Scan again, or Stop while scanning), then **the disk card** (`product/disk-card/`): the ring of the home
  volume made of the summary's four used parts with Free as the track, "<size> can be freed" in its centre (Scan before
  the first scan), the disk's name and "<free> free of <capacity>", and a two-column legend with an "i" per part holding
  the core's description; hovering a legend row or its arc highlights the other; a part too small to see gets a minimum
  arc. Other volumes are compact disk cards under it. **While scanning** the disk card gives way to the scanning card
  (`product/scanning-card/`): the swoosh (`design/data/swoosh-progress/`) fills to `ScanProgress.expected`, the core's
  estimate of the entries the scan reads (`screens/scan/progress.ts`: entries against it, clamped and held at 99 % until the scan
  ends, the share of modules finished without an estimate), with the percent, "Looking at <module>" (the modules still
  running take turns every 2.5 s on the injected clock, `screens/scan/use-looking-at.ts`, a new name fading in and its
  colour breathing between the tertiary and the primary text colour every 1.2 s, with full motion only) and the size
  found so far; nothing below it looks finished: the tiles wait for the scan's end. Once it has ended (completed,
  partial or stopped), **the separator** "What you can remove" (`design/layout/section-separator/`) and **the groups**
  (`screens/scan/scan-groups.tsx`), one per level, its heading the core's `core.danger.<level>.zone` and `.meaning` with
  the group's icon; Safe and Usually safe have a "Select all" (its description in a tooltip), Look before removing has
  none. **Tiles** (`product/category-tile/` on `design/layout/tile/`, two columns in `product/category-grid/`): the
  category's icon badge (`product/category-icon/`, the core's `CategoryIcon` mapped to one `lucide-react` shape), its
  name and its `.line`, a checkbox, the size and count, Details and the `⋯` menu; the border tinted by the group. After
  the groups, one tile "N suggestions" (`ui.screen.scan.suggestions.*`) with a bar by section and **Open Suggestions**;
  it reads `Overview.suggestionsTotal`, and nothing of Suggestions is listed here. The selection bar
  (`product/selection-bar/`) floats at the bottom on Clean up and on a category's details; it counts what is brought to
  Review (`summarizeBrought`: a Safe or Low category whole, a pick as one item) and the "Look before removing"
  categories to check there.
- **What grew** (plan 010), drawn from `Overview.growth` and `AppSummary.grew`, nothing worked out but a bar's width:
  **the card** (`screens/scan/growth-card.tsx`), under the disk cards and the Trash line and above "What you can
  remove", once the scan has ended: "What grew since <date>", a row per app or folder with its bar and growth, how many
  more grew, a macOS update in between, what was cleaned, and **Open Apps** when Apps has a row of one of them. With
  something cleaned and nothing grown it is one line; with nothing to tell there is nothing. **A category's tile** has a
  line under its description, and **an Apps row** one under its summary. A put back that was answered dispatches
  `cleanups-changed`, and a finished cleanup does the same by itself: both mark the overview stale, so it is asked
  again. Apps asks for its list again when a cleanup ends.
- **Lists are paged**: `state/findings.ts` keeps at most 10 pages of 100 findings per app, least recently used
  dropped, but never a page with rows on screen of a mounted list: with more lists on screen than that (Review with
  every category selected) it keeps their pages and no more. `useFindings(view)` gives a virtualised list its total
  and the rows it shows, and holds the view while the list is mounted; once it unmounts its pages are dropped like any
  other. A category's details ask the core
  for `FindingsQuery.order: largest`. The pages start again on an ignore change (`CoreState.ignoreChanges`, bumped by
  a `core.ignore.*` setting change) as on a cleanup's removal, so an ignored row leaves at once and a restore brings
  it back.
- **Selection** (`state/selection.ts`): what is brought to Review and what of it is ticked to go. Scan and a module
  choice only bring categories (`toCheck`, any level), none of whose findings goes. An item the user ticks one by one
  on a category's details or on Largest (`toggle-finding`) comes ticked (`findings`), since the user picked that very
  item; in Review the rows tick and untick (`tick-finding`, sent only by Review's rows; an unticked pick stays listed
  in `brought`), and whole categories minus the findings ticked off in them go only by a Review tile's all-checkbox
  (`tick-all`; `untick-all` keeps the category to check). So a category brought from Scan opens with nothing
  ticked, a pick opens ticked. The action `choose { categories, within }` drops the
  module's own selection and brings the categories of a module choice that hold a finding ("Remove everything",
  "Keep settings"), touching nothing outside the module; emptied when a scan starts; nothing is pre-selected; a
  group's Select all (Safe and Usually safe only) brings that group only, and Review with its confirmation stays the
  gate. The core receives only what is ticked in Review (`cleanupSelectionOf`). Its total is a preview summed with the core's rule; the confirmation shows only the
  core's cleanup plan (plan 008).
- **Cleanup** (`state/cleanup.ts`): `idle`, `preparing`, `confirming { plan }`, `running`, `finished { report }`,
  `refused { refusal }`, from the review screen's button to the result; the commands are sent from
  `state/cleanup-actions.ts`, which is also where the agreement is met: before a prepare it asks the core
  (`get_agreement`) and opens the agreement sheet (`product/agreement-sheet/`) when the current version is not
  accepted; one acceptance per click, then the prepare goes on. The sheet is not the guard, the engine is. The
  confirmation sends back exactly the plan's own summary (`confirmationOf`) and, for a High plan, the tick
  `highRiskUnderstood` of the dialog (cleared at every opening); a finished cleanup empties the selection, and `findings-removed` drops the finding pages and marks the overview stale.
- **The cleanup's screens** (plan [008/07](../plans/008-safe-removal/07-interface/readme.md), rebuilt by plan 042):
  Review (`screens/review/`) opens on **the summary card** (`review-summary.tsx`: the size that goes to the Trash and
  its item count, "You can put them back from Cleanups", a bar split by group and a chip per group, which says how
  many items are not checked yet), the separator "What goes", then **one tile per category**
  (`review-tile.tsx`, grouped by `review-groups.ts`, by level then whole size, so a tick never moves a tile): the
  all-checkbox (the only sender of `tick-all`; none on a tile of single picks, whose category may hold far more), its
  icon, name and line (Look: "tick each one you have checked"), a pill "<n> of <m> checked" (green when all, amber
  when not), its size ("<ticked> of <whole>" while not all is ticked), and every item with its own checkbox, name and
  short path (`product/paths/short-path.ts`: `shortPath(path, AppInfo.home)` shows `~` for the home at a component
  boundary; the full path stays in the tooltip and the accessible name). A category brought from Scan comes with
  nothing ticked, an item picked one by one comes ticked; with nothing brought, the empty state sends to Scan. **The bar** (`review-bar.tsx`, "Ready to remove"): count, size, Deselect all,
  Move to the Trash, inactive while nothing is ticked. Its panel (`screens/review/cleanup-panel.tsx`) asks the core
  for a plan and shows it in the confirmation (`product/confirm-dialog/`: Cancel first, the permanent choice off and
  red when ticked, the High tick for a High plan, what will not be removed and why); then the progress with Stop
  (`product/cleanup-progress/`) and the result (`product/result-summary/`, the space measured beside the estimate; "Nothing was removed" with the reasons alone when
  nothing went).
  Once an item takes long, a line under its title says from `cleanup-progress` what is done to it, how many files or
  parts went of how many, for how long, and when Stop has to wait. Its height is always kept, nothing in it animates
  and it is in no live region. An item that went in part has its own sentence in the result; when Fresher
  removed no other whole, the title says "Partly deleted permanently" or "Partly moved to the Trash" under a plain stop
  mark, with no size and no green.
  The Cleanups screen (`screens/cleanups/`) lists the history from the journal; one cleanup shows each item with its
  outcome (and its size, but for one that went in part, which makes the cleanup's own size a lower bound, or not known
  when nothing else went) and puts back one item or all still in the Trash. A put back where every item came back goes to the list,
  with a success toast ("1 item is back where it was.", spoken by the toast region), where the cleanup's row says
  "Put back: n of m" (with "· In the Trash: k" while some stay), from the summary's `putBack` and `inTrash` counts; a
  put back where any item stayed keeps the cleanup on screen with each item's answer. Every text of an outcome or a
  reason comes from the core.
- **The Trash line** (plan 037; `product/trash-line/`, fed by `screens/scan/use-trash.ts`): under the scan screen's
  disk card, one line per `TrashLine` of `get_trash`, "Waiting in the Trash: 23 GB, 20 GB of it from cleanups here", the
  date the app's share leaves by itself when the core gives one, and **Open Trash**, the only action (never one that
  empties; a test fails on any button named so). The view is asked again on mount, after a scan, after a finished
  cleanup and when the window gains focus; a failed call hides the line and shows nothing. The result of a cleanup
  keeps "Show in the Trash" and adds an invitation to look and empty it by hand.
- **The quit question** (`screens/quit-question.tsx`): while a cleanup runs, closing the window or the app menu's
  Quit (⌘Q, an item of the app's own in `app/tauri/src/shell.rs`) publishes `quit-requested`, and the UI asks; **Stop
  and quit** stops at the item in hand, which may stay partly removed, and the question says so. The Dock's Quit cannot be held
  ([`../known-issues/app-quit-during-cleanup.md`](../known-issues/app-quit-during-cleanup.md)).
- **Suggestions** (`screens/suggestions/`, plans 061 and 064; screen kind `suggestions`): the sidebar's second entry,
  with the count of notable lines (`Overview.suggestionsTotal.notable`) beside it. It reads nothing itself: it draws
  `Overview.suggestions`. A summary card (`summary-card.tsx`: a ring by section, the size "yours to decide", a legend
  of the sections with a notable line whose rows carry the tabs' short names and are buttons that open their tab), the separator "What you can do", then
  the sections the core counted, in its order, on tabs (`design/layout/tabs`, the component Largest uses; each tab has
  its label and the count of its notable lines; one section alone has no tabs). The tab shown first is open and
  stays open when an earlier section appears during a scan, until the user opens another or its section goes; then the
  first one opens. A tab the user opened opens again when a new scan finds its section, and coming back from a tool's
  Details opens Your tools. The panel holds that tab's `Section` (`section.tsx`; its colour,
  icon and title in `sections.ts`):
  **Needs a step from you** (`step-tiles.tsx`: what to quit or open, and the coverage steps such as "Turn on Full Disk
  Access"), **Your tools** (below), **Held back for now** (`held-rows.tsx`), **Only you can remove**
  (`cannot-remove.tsx`) and **Your data and the system** (`holder-tiles.tsx`: swap, a waiting macOS update, Photos, Mail
  and Messages). A held-back row has a checkbox, unticked until the user clicks it: ticking it brings the finding to
  Review by its id, ticked there, and the confirmation applies the High tick like any High item. Every other line is
  information: no step, tool, holder or only-you line can be selected. Before a scan it says "Not scanned yet"; opening
  it starts no scan and reads nothing. When a scan starts the store forgets the last one's suggestions with its totals
  (`startScan` in `state/reduce.ts`), so no number of it stays beside an empty panel, and "Nothing else to do" waits for
  the overview of the scan that ended. The overview says how many categories are ignored, not which: when there are some and
  the settings are not loaded, `use-shown-left-out.ts` asks for them and draws no left-out line until they come, so the
  lines agree with the core's count.
  **The fold** (`fold.ts`, `fold-toggle.tsx`; Needs a step and Held back only): lines go largest first by size on the
  disk. Only lines of at least `Overview.suggestionsMinSize` are listed (the setting itself is never read): the five
  largest in view, the rest under one toggle, "Show 12 more · 1.4 GB", then "Show less". So the rows listed are the
  tab's count. The smaller ones are only counted in a last line (`small-note.tsx`), "3 smaller than 100 MB are not
  listed.", with a button that opens the setting; when nothing is listed it first says "Nothing here takes 100 MB or
  more." Coverage steps come first and are never folded; a held row the user ticked is always listed and in view, a
  small one too, as the five places go by size alone and ticks are ignored. Findings and recent counts share the five
  places. The toggle's size is the sum of the folded lines, a path inside another line
  counted once; when it is a lower bound ("+") only because the core listed 100 of more held findings, no reason is given for
  it. It can exceed the section's size when an offered item lies inside a held folder (the section leaves
  that item's bytes out). Your tools, Only you and Your data are not folded. Check again's asking state lives with
  the screen, so a switch of tab does not lose it.
- **Your tools** (plans 032 and 061; `screens/suggestions/tool-cards.tsx`, `product/insight-card/`, `screens/insight/`):
  Suggestions' "Your tools" section, one card per `tool` insight of the last scan (the section's icon, the core's title
  and summary, its parts as a bar of the core's sizes, the figures, and the first command the core gives on its parts
  with **Copy**, `screens/insight/command-copy.tsx`, shared with the insight screen), then a hint to check again after
  running a command (no checkbox, nothing selectable, not counted in the groups, the selection bar or the ring). A card
  has **Check again** (`screens/suggestions/use-check-insights.ts`): only on the press, the core reads the module's tool
  again (`check_insights`); every card of that module dims its bar, figures and command (`aria-busy` on the figures) and
  says "Asking {name}…" until the command answers, the new figures arriving with `insights-changed`; a refusal is the
  frame's toast. A card has Details, which opens the insight screen (`Screen.insight`, a module and an identity): the
  figures, one block per part with its detail, effect, danger level as wording and its command with **Copy** (the web
  view's clipboard; the text stays selectable as the fallback, and a failed copy says so), and the notes. Every sentence
  is the core's; the UI owns only the section's heading and sentence, the hint, Check again, Asking, Details, Back,
  Copy, Copied and Could-not-copy. Back returns to Suggestions, the focus on the card's Details; the screen returns to
  Clean up when the insight is no longer in the last scan.
- **A category's details** (`screens/category/`, plan 042): Back to Clean up; the name, the group (a dot and its name),
  size and count; three answers side by side (What it is, with who makes it under it; If you remove it; Comes back?);
  each line held back by time or a step as an "i" bar with its items, each kept for good as one quiet line
  (`product/left-out-lines/`); the module's choices ("Remove everything", "Keep
  settings"); the items (`FindingRow` variant `details`: the name first, the path small under it, no level badge),
  with "Select all" for Safe and Usually safe only. It replaced the module pages.
- **One menu on every row and tile** (`design/primitives/menu/`, `screens/use-row-menu.ts`): Show in Finder and
  Ignore this item (rows with a path), a separator, Ignore all <category>; the pointed item
  fills with the accent colour; an item carries only its label, no hint, and no menu turns a module off (Settings
  does). A tool's object has only the category item. The same menu is on the details' rows,
  Review's rows and Clean up's tiles; Largest's rows have its first two items (`screens/use-largest-row-menu.ts`).
- **Settings** (`screens/settings/`, plan 042): a second sidebar (`settings-sidebar.tsx`): the search, then General,
  Scan, Ignored, Permissions, About, then "What it looks for", the module groups as a tree that opens and closes
  (`product/module-groups.ts`, texts `core.group.<group>.name`; a group holding the current page stays open), each
  module a page (`settings-page.tsx`: its group, its name, its description, its settings, its on/off switch last).
  Fresher's own data sits on General. **The search** (`settings-search.ts`, `settings-search-view.tsx`) matches
  labels, descriptions (with the current value) and section names; results list "Group › Module", the setting's name
  and its description with the match marked; the tree dims sections without a match and counts matches; Enter in the
  field or a click opens the page with the setting focused (`Screen.settings.focus`, `focus-setting.ts`); Esc clears.
  A whole-number setting is a slider (`design/primitives/slider/`) from its minimum to its maximum, sent on release,
  with a number field beside it; the core's refusals stay. The app's sidebar lists no module; a module is ignored
  from a menu and restored in Settings → Ignored.
- **Settings → Ignored** (`screens/settings/ignored-group.tsx`) has three tabs, "Sections", "Not looked for" and
  "Items" (plan 005's categories and paths), each with its count; the tabs are the design system's `Tabs`
  (`design/layout/tabs/`: an ARIA tab list, arrow keys, one tab stop). Scan's "N ignored" link opens the first tab
  that has an entry (`Screen.settings.tab`).
- **History** (`screens/history/`, plan [010](../plans/010-history/02-charts/readme.md)) has two tabs, "Disk over time"
  and "Cleanups" (`Screen.cleanups.tab`; History opens on the first, a cleanup's back link on the second). The first
  reads `get_history` each time it opens (`use-history.ts`): the disk card with the chart, the category tiles, and the
  comparison of two scans chosen in two selects (`compare-scans.tsx`; each choice calls `compare_scans`). The
  `TimelineChart` (`design/data/timeline-chart/`) is hand-made SVG with no chart library: dots at the scans, solid or
  dashed straight lines where the core says `joined` or `gap`, no fill and no curve; it computes only geometry
  (positions, range, round ticks). A scan in the choices is named by the `moment` text argument, a date with its time.
- **The High switch in the UI**: `AppInfo.flags.high` says whether the core offers High. Everything else that
  High would show (the groups, Review's tiles, an app page's choices) comes from the core, which leaves it out.
- **The design pieces** of plan 042: the mockups' colours as tokens (`design/tokens/`), the primary button's sheen and
  the menu's accent hover, the section separator, the tile, the category icon badge, the disk card, the swoosh, the
  slider, and the logo beside "Fresher" in the sidebar (`design/brand/logo-mark.tsx`).
- **Navigation** (`state/navigation.ts`): the screen is a discriminated union (`scan`, `category` with its category,
  `largest`, `review`, `cleanups`, `cleanup` with its cleanup, `insight` with its module and identity, `settings` with
  its page, an optional tab and an optional setting to focus); no router. `screenToShow` returns to Scan when a shown
  category is no longer among the categories the core lists. The sidebar has Scan, Largest (only while the build's
  `largest` flag is `shown`), Apps, Review, Cleanups and Settings and scrolls in a short window. When the focused element leaves the
  screen, the focus goes to the screen's heading (`screens/keep-focus.ts`). A heading focused that way (`tabindex="-1"`)
  only marks where the keyboard and VoiceOver continue: it shows no focus ring (`design/base/reset.css`); every control
  keeps its ring.
- **The start and the first-run screen** (plan [047](../plans/047-first-run-onboarding/readme.md)): `connectCore`
  also asks `get_onboarding`; the store's `onboarding` is `loading`, then `shown` (due) or `hidden` (not due, or the
  ask failed: the screen never blocks the app), and `onboarding-answered` hides it for good. `AppFrame` renders
  nothing while it is `loading`, then, while it is `shown`, the first-run screen (`screens/onboarding/`, its card
  `product/first-run-card/`) as the window's whole content, with no sidebar and the build banner above it; an
  unreachable core shows its error state instead. The screen's state (Asking, Waiting, Not yet, On) comes from the
  store's `fullDiskSettingsOpened`, its Full Disk Access and the screen's own Check again; it scans nothing and
  moves on only on a press. Skip for now and Continue answer and land on Scan, never started; Open System Settings
  answers first (macOS may quit and reopen the app), and a refused answer goes on without a toast
  (`state/onboarding-actions.ts`).

### The demo player

`app/ui/src/demo/` (plan [038](../plans/038-demo-recordings/readme.md)) plays a scenario on the real interface for the
recordings: a finder of targets by role and name, a drawn pointer, the steps, the player and its start. It is a lazy
chunk imported in `main.tsx` only under `import.meta.env.DEV && inApp()`, so a release bundle has none of it (a check:
`data-demo-player` is absent from `app/ui/dist`). It asks the shell through the one IPC module and does nothing outside
demo mode.

### The window

- An overlay title bar with the traffic lights inset into the sidebar (`titleBarStyle: "Overlay"`, `hiddenTitle`,
  `trafficLightPosition`); the top strip is the drag region.
- The sidebar is the native sidebar material through a transparent window (`transparent: true`, `windowEffects`
  `sidebar`, following the window's active state). `main.tsx` sets `data-window="vibrant"` only inside the app; in a
  browser and in every test the window is drawn solid (`design/base/window.css`).
- The window is dark whatever the system's appearance (`theme: "Dark"`): the one theme is dark, and on a Mac set to
  light the material under the sidebar would be light, with light text on it. A light theme must change this too.
- `app.macOSPrivateApi: true` with the `macos-private-api` feature of `tauri`: the transparent window needs it, and it
  only bars the Mac App Store, which the app does not use (the user's decision of 2026-11-15; plan
  [013](../plans/013-release/readme.md) distributes outside it). Since Tauri 2.12.1 both are documented as no-ops, but
  `tauri-build` still checks that they agree.
- The capability (`app/tauri/capabilities/default.json`) allows the app's own commands and exactly two window
  permissions, for the drag region: `core:window:allow-start-dragging` and `core:window:allow-internal-toggle-maximize`
  (a double click zooms, as in every Mac window). A test in `app/tauri/tests/` fails on any other `core:` or plugin
  permission.
- The window never leaves the app's page: a navigation guard (`app/tauri/src/navigation.rs`, a plugin over every
  webview) cancels any address but `tauri://localhost`, and the dev server's origin in Tauri's dev mode. The CSP adds
  `form-action 'none'`, `base-uri 'none'` and `frame-ancestors 'none'`, which `default-src` does not cover.
