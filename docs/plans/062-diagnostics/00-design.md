# 062 — Design: diagnostics, the bug report and the overdue deferred items

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** core, scanner, engine, store,
testing, sandbox, diagnostics, app/tauri, app/ui, e2e, docs

## Intent

The user (2026-12-09, translated): "let's do all the deferred things as one plan". Outside readers now try Fresher
(the Habr article, 2026-12-09). When something goes wrong they need one button that saves what Fresher saw, for them
to read and attach to an issue; today each problem is shown only where it happened (the toast, the module's section,
the cleanup's result) and the log goes nowhere: `tracing` is called across the crates, but no subscriber is installed.

It takes the five items of [`../../deferred/`](../../deferred/README.md) due at 0.2.0 and still open:
[session-log-file](https://github.com/AlexSergey/fresher/blob/48e06cc8/docs/deferred/session-log-file.md), [diagnostics-screen](https://github.com/AlexSergey/fresher/blob/48e06cc8/docs/deferred/diagnostics-screen.md),
[bug-report-file](https://github.com/AlexSergey/fresher/blob/48e06cc8/docs/deferred/bug-report-file.md), [own-data-clearing](https://github.com/AlexSergey/fresher/blob/48e06cc8/docs/deferred/own-data-clearing.md),
[fast-scan-home-run](../../deferred/fast-scan-home-run.md).

## Goals

- Settings gets an **Advanced** page that answers one question: "is Fresher working, and what did it not do?" — the
  version and the Mac, the permissions, the last scan's numbers with its phase timings, the recent problems, the
  session log's switch and **Save a report…**.
- A **session log** is always kept in memory (bounded); "Record a log file for this session" writes it to the data
  folder too, and is off again at the next launch. The home is written `~`, no path outside the home is kept, no file
  contents; a test proves it.
- The scan's **phase timings** are one typed record on the last scan, shown on the Advanced page and in the report.
- **Save a report…** shows the whole text first, one switch puts the home's paths back (left out by default), the
  system's save dialog writes it. Nothing is sent, ever.
- A **clean-exit marker** in the data folder: after an unexpected exit the next launch says so and offers the report.
- **Clear the scan cache** in "Your Fresher data": the store writes an empty cache; nothing is deleted.
- The **fast scan on the developer's home** is the user's run at the end; the Advanced page gives most of its numbers.

## Non-goals

- Sending anything anywhere: no crash reporter, no upload, no "email us" link, no network
  ([privacy](../../restrictions/privacy.md), "No network").
- A log file on by default, or one that survives the session's switch.
- A screen of its own or a sidebar entry: Advanced is a page of Settings.
- New deletion code: the cleaner is not touched (`own-data-clearing`'s first option).
- The left-outs kept with the scan cache across a restart (`diagnostics-screen`, need 2): the recent problems are of
  this session; a launch shows nothing until a scan (rule 10).
- Peak memory and the cache files' sizes on the Advanced page: the home run reads them from Activity Monitor and the
  data folder (`fast-scan-home-run`, step 1).
- Refusals of commands in the recent problems: a refusal is shown where it happened, and its warn line is in the log.

## The design

### Where each part lives

| Part                                | Crate                                     | New or changed                                                                                     |
| ----------------------------------- | ----------------------------------------- | -------------------------------------------------------------------------------------------------- |
| The IPC types of diagnostics        | `fresher-core` (`diagnostics.rs`)         | `ScanStats`, `ScanPhases`, `RecentProblem`, `ProblemKind`, `Diagnostics`, `PreviousExit`, `SessionLogState`, `ReportPreview`, `ReportId`, `ReportSaved` |
| The phase timings                   | `fresher-engine` (`session.rs`)           | `LastScan.stats`, timed on the engine's `Clock`                                                    |
| The recent problems                 | `fresher-engine` (`problems.rs`)          | a bounded list fed by the bus's events; `Engine::recent_problems()`                                |
| Clearing the scan cache             | `fresher-core`, `fresher-store`, `fresher-scanner`, `fresher-engine` | `ScanCache::clear`, `DiskWalk::clear_cache`, `Engine::clear_scan_cache()`           |
| The marker and the log file         | `fresher-store` (`session/`)              | `FileSessionMarker` and `LastSession` (`session.json`), `FileSessionLog` (`session.log`)          |
| The log, its privacy, the report    | **new** `fresher-diagnostics` (`crates/diagnostics`, deps: core, tracing) | `SessionLog` (a `tracing` subscriber), `redact`, `english`, `Report`                 |
| The commands, the dialog, the wiring | `fresher-app` (`app/tauri/src/diagnostics/`) | installs the subscriber, begins and ends the marker, the commands                               |
| The page and the dialog             | `app/ui` (`screens/settings/advanced/`)   | the Advanced page, the report dialog, the launch notice, the Clear row                             |

`fresher-diagnostics` is a library crate with no IO: the store writes the log file, the app writes the report. Its
row in the crate guard (`scripts/check-crate-deps.ts`) allows `fresher-core` only. No new third-party dependency:
the subscriber implements `tracing::Subscriber` itself (no span is used anywhere in the workspace, so it keeps none),
rather than adding `tracing-subscriber` for a ring buffer ([dependencies](../../restrictions/dependencies.md), "Few
dependencies").

### The session log

- **Installed once**, first thing in `fresher_app::run()`, as the global default subscriber:
  `SessionLog::new(home, clock, capacity)` — the home is known only after Tauri's setup, so the log starts with no home
  and `SessionLog::set_home` is called once in `start()`, right after the one home lookup; until then any value with a
  `/` is left out whole (stricter, never looser).
- **What it keeps**: events at `info`, `warn` and `error`, as `LogLine { at: Timestamp, level, target, fields:
  Vec<LogField> }`, in a ring of 2 000 lines (the oldest dropped, the number dropped counted). `target` is the module
  path (`fresher_engine::session`), never a file path.
- **Privacy by field** (`redact.rs`): each field's value (the message is the field `message`) is rendered, then:
  1. the home, spelled as the disk spells it, becomes `~` wherever it is a whole path prefix (`/Users/ann` and
     `/Users/ann/…`, never `/Users/anna`);
  2. a value that still holds a `/` after that, other than inside a `~/…` it made, is **left out whole**:
     `LogValue::LeftOut`, rendered `<left out: a path outside your home>`;
  3. a value that holds a `~/…` is `LogValue::InHome(text)`, every other `LogValue::Plain(text)`;
  4. every value is cut at 300 characters, so no file's contents can ride on a field.
  A whole field is the unit, so a path with spaces never leaks in parts.
- **No file contents**: the rule of [privacy](../../restrictions/privacy.md) ("Logs never contain file contents")
  stays a rule of review for the call sites; the cap of rule 4 bounds a mistake.
- **The panic hook**: `fresher_app::run()` adds a hook that logs `error` "the app panicked" with the source location
  (`file:line` of our own code) and the thread's name, never the panic's message (it may hold a path), then calls the
  previous hook. The engine's module isolation (`catch_unwind`) is unchanged.
- **Recording**: "Record a log file for this session" calls `record_session_log { on }`. On: the app opens
  `FileSessionLog` (it rotates `session.log` to `session.previous.log` by rename, then starts a new `session.log`),
  writes the ring's lines so far, and every later line as it comes. Off: the file is closed and kept. The switch is
  held in memory only, never in `settings.json`, so every launch starts with it off. The file stops at 1 MiB with a
  last line saying so; at most two files, 2 MiB, inside the data folder's 50 MB budget.
- **Lines are written as** `2026-12-11T14:03:05Z WARN fresher_engine::session a module failed module=docker
  reason=docker.failed.timeout` (UTC, from the injected clock). With paths left out, an `InHome` value is written
  `<a path in your home>`.

### The scan's numbers

`LastScan` gains `stats: ScanStats`:

```rust
/// What one scan read and how long each phase took, on the engine's clock.
pub struct ScanStats {
    pub entries: u64,             // entries the walk read; 0 for a walk that did not end
    pub unreadable: u64,          // folders that could not be read, every reason summed
    pub not_scanned: u64,         // folders not entered on purpose (other volumes, avoided places)
    pub findings: u32,            // findings of this scan, the withheld and the ignored ones included
    pub fallback: Option<FullScanReason>, // why a rescan read every folder
    pub phases: ScanPhases,
}

/// Milliseconds per phase; `total` is from `ScanStarted` to `ScanFinished` (the phases need not add up to it).
pub struct ScanPhases {
    pub access: u64,   // the permissions and the tools checked (decide_access)
    pub walk: u64,     // the walk, the modules' `on_match` included
    pub modules: u64,  // every module's `finish`
    pub commit: u64,   // the claims resolved and the state committed, the cache's save included
    pub total: u64,
}
```

Every `u64` is `#[ts(type = "number")]`. The session measures each phase with `shared.ports.clock.now()` before and
after; a phase that did not run is 0. The record is the scan's result: the overview carries it, the Advanced page and
the report show it. Nothing else changes in the overview.

### The recent problems

`fresher-engine/src/problems.rs`: `RecentProblems`, at most 50, the oldest dropped and counted, kept for the session.
`Bus::publish` hands every event to it before the subscribers; it keeps:

| Event                                                | Problem (`ProblemKind`)                   | Text                                                        |
| ---------------------------------------------------- | ----------------------------------------- | ----------------------------------------------------------- |
| `ModuleFinished` with `ModuleOutcome::Failed`        | `module-failed { module }`                | the module's reason                                         |
| `ScanFinished` with `ScanOutcome::Stopped`           | `scan-stopped`                            | `core.problem.scan-stopped`                                 |
| `CleanupFinished` with failed items                  | `cleanup-failed { failure, count }`, one per kind of `Failure` | the failure's text (`core.cleanup.failed.<kind>`) |

`RecentProblem { at: Timestamp, kind: ProblemKind, text: Text }`. **No paths**: the text keeps no `detail` arg
(`DETAIL_ARG`) and no arg that is a path or holds a `/`; a test sends a failure whose detail and args hold paths and
reads them back without one. `Engine::recent_problems()` answers `RecentProblems { problems, dropped }`.

### The clean-exit marker

`session.json` in the data folder, written atomically by `fresher-store`:
`{ "format": "session", "version": 1, "state": "running" | "ended", "log": bool }`.

- `FileSessionMarker::begin(&folder) -> Result<(Self, LastSession), StoreError>` reads the file, answers the
  store's `LastSession`: `First` (no file), `Ended` (`ended`) or `Running { recorded_log }` (`running`; a broken file
  counts as `Ended`: a doubt never alarms), then writes `running`. `set_log(true)` when recording starts. `end()`
  writes `ended`. The app maps it to the core's `PreviousExit` (`first`, `clean`, `unexpected { recordedLog }`).
- The app calls `begin` in `start()` right after the single-instance lock is held (a second process never touches
  it) and `end` in `shell::on_exit`, which every way out passes: the window's close, Quit, the Dock's Quit, the
  relaunch. A failed start writes nothing more: it ends before `begin`.
- `Unexpected { recorded_log: true }`: the crashed session recorded a log, so the app reads the last 1 000 lines of
  `session.log` once at start (`FileSessionLog::read_last`), passes them through `redact` again, and keeps them for the
  report under "The log of the session that ended unexpectedly".
- Reading and writing the app's own folder at start is not a read of the user's disk (rule 10), like the settings.

### Clear the scan cache

- `ScanCache::clear(&self) -> Result<(), StoreError>` (core port). `FileScanCache::clear` writes every slot's current
  and previous file that exists as an empty file, atomically; it creates none and deletes none. An empty file reads as
  no cache, silently (`load` answers `None`, no "discarded" warning), and an empty current file is a free slot.
- `DiskWalk::clear_cache(&self) -> Result<(), WalkError>`: `Scanner` clears its cache; `PacedWalk` and the fakes of
  `fresher-testing` pass it on or record it.
- `Engine::clear_scan_cache()` holds the state's lock, refuses `Busy` while a scan or a cleanup runs, then clears. The
  results in memory stay: what is on screen is still true; only the next scan reads every folder
  (`FullScanReason::NoCache`).
- The command `clear_scan_cache` answers the data folder's new `OwnData`, so the line above it updates.

### The report

`fresher_diagnostics::Report::render(&ReportInput, ReportPaths) -> String`, plain text with Markdown headings, in
English (the app's only language; the problems' texts rendered through the engine's dictionary with `english`, moved
from `app/tauri/src/dev_runs/english.rs` into the crate so the release build has it; the dev record calls it there):

```markdown
# Fresher report

Made on 2026-12-11 at 14:03 UTC. Read it before you send it: Fresher sends nothing, you choose what to do with it.
Paths in your home folder are left out.

## Fresher and this Mac
- Fresher 0.4.0 (release)
- macOS 15.2, Apple silicon
- The last session ended unexpectedly.

## Permissions
- Full Disk Access: allowed
- …

## The last scan
- Finished 2026-12-11 13:58 UTC: a rescan, completed
- Read 4 712 001 entries; 3 folders could not be read; 2 not entered on purpose; 412 findings
- Times: permissions 0.1 s, walk 12.3 s, modules 1.2 s, commit 0.8 s, in all 14.6 s

## Recent problems
- 13:58 module-failed (docker): Docker did not answer in time.

## Session log
1 204 lines, none dropped; recorded to a file: no.
2026-12-11T13:57:01Z INFO fresher_engine::session …

## The log of the session that ended unexpectedly
…
```

- `ReportPaths::LeftOut` (the default) writes every `InHome` value as `<a path in your home>`; `ReportPaths::InHome`
  writes it as `~/…`. A path outside the home is not in the input at all, whatever the switch.
- No other account's name is in any input ([privacy](../../restrictions/privacy.md), "Other accounts' names"): the
  report takes no storage map and no disk card.
- **The same text is saved as shown**: `prepare_report { paths }` builds the text, keeps it under a new `ReportId`
  and answers `ReportPreview { id, text, file_name }`; `save_report { id }` opens the system's save dialog
  (`tauri_plugin_dialog`, `blocking_save_file`, the name `Fresher report 2026-12-11.txt`, `.txt` only) and writes
  exactly that text to the path the user picked. An unknown or older id is refused. The dialog's cancel answers
  `ReportSaved::Cancelled`. The app writes the file outside the data folder, at the user's own choice; it is not the
  store's (the store owns only the data folder).

### The commands

| Command                       | Kind   | Takes        | Answers                                  |
| ----------------------------- | ------ | ------------ | ---------------------------------------- |
| `get_diagnostics`             | read   | —            | `Diagnostics`                            |
| `record_session_log`          | action | `on: bool`   | `SessionLogState`                        |
| `prepare_report`              | read   | `paths: ReportPaths` | `ReportPreview`                  |
| `save_report`                 | action | `id: ReportId` | `ReportSaved` (`saved` or `cancelled`) |
| `get_previous_exit`           | read   | —            | `PreviousExit`                           |
| `clear_scan_cache`            | action | —            | `OwnData`                                |

```rust
pub struct Diagnostics {
    pub macos: Option<String>,        // "15.2"
    pub chip: Chip,                   // AppleSilicon | Intel
    pub previous_exit: PreviousExit,
    pub access: AccessStatus,
    pub last_scan: Option<LastScan>,  // with its stats
    pub problems: RecentProblems,
    pub log: SessionLogState,         // { recording, lines, dropped }
}
```

The version and the build come from `app_info`, as today. Each command goes into `dev_runs::commands`' `ACTIONS` or
`READS` (a test checks the handler against them), the types into `app/tauri/tests/bindings.rs`, the TypeScript into
`ipc/index.ts` and its mock.

### The UI

**Settings → Advanced** (a new `SettingsPage` kind `advanced`, in the sidebar after Updates and before About). The
page's line under its title: "Is Fresher working, and what did it not do? Nothing here leaves your Mac." Then, in the
style of the other pages (headed groups of `Surface` rows, never a bare list):

1. **Fresher and this Mac** — the version and build, macOS and the chip; "The last session ended unexpectedly." when
   it did.
2. **Permissions** — one row per capability with its state, as the Permissions page words it, and its link there.
3. **The last scan** — when, its kind and outcome; entries read, folders not read, findings; the phase timings as a
   row of small tiles (Permissions · Walk · Modules · Commit · In all) with the walk's share as a thin bar. Before a
   scan: "No scan yet in this session." Rule 10: the page reads only memory.
4. **Recent problems** — each with its time, its text (Details as in `product/problem-text`) and its code in a muted
   mono line; "No problems in this session." when there are none, with "{n} older problems are not shown" when some
   were dropped.
5. **Session log** — the switch "Record a log file for this session", described: "Writes what Fresher does to a file
   in its own folder, with your home folder shown as ~ and no other paths. It turns itself off when Fresher quits.";
   under it "{n} lines so far".
6. **Report a problem** — "Saves a text file of this page and the session's log. You read it first, and you send it
   yourself: Fresher sends nothing." and the button **Save a report…**.

**The report dialog** (`Dialog`): the title "Your report", the whole text in a scrolling monospace block, the switch
"Include paths in your home folder" (off; described "Shows paths like ~/Projects/app. Paths outside your home are
never included."), the buttons **Cancel** and **Save…**. Turning the switch asks `prepare_report` again; Save sends the
id of the text on screen. Saved: a toast "Report saved."; cancelled: nothing.

**After an unexpected exit**: at launch the frame asks `get_previous_exit`; for `unexpected` a `Notice` above the
first screen: "Fresher quit unexpectedly last time. If something went wrong, you can save a report and send it to
us." with **Save a report…** (the same dialog) and **Dismiss**. Shown once per launch; nothing is written for it.

**Your Fresher data** (General page): a row under the size, "Clear the scan cache" — "Forgets what Fresher remembers
of your last scan. The next scan reads every folder again, so it takes longer. Your settings and history stay." —
with the button **Clear**. No dialog (nothing of the user's is touched); disabled while a scan or a cleanup runs;
after it, the size line updates and the row says "The scan cache is empty."

Every text is an `ui.*` key in `app/ui/src/locales/en.json`, checked by `check:texts`; the problems' and the
capabilities' texts come from the core.

### Privacy, proven by tests

- `fresher-diagnostics`: a log fed events with the home path, a path under it with spaces, a path outside the home
  (bare, quoted, in a `Debug` error, after `=`), a sibling home (`/Users/anna`), a long value; the ring and every
  written line hold no `/` that is not inside `~/…`, no `anna`, nothing over the cap. A property test
  (`proptest`) over random values with paths spliced in holds the same.
- The report: with `LeftOut` no `~/` at all; with `InHome` only `~/…`; never a `/Users/` nor `/Volumes/`.
- The store: `session.json` holds no path; `session.log` is only what the log gave it.
- The engine: a recent problem holds no path from a failure's detail or args.
- The app: `prepare_report` on a shell whose engine scanned a fixture home with a failing module holds the module's
  code and no path.

### Tests and docs

- Unit tests in each crate (negative first), the bindings' test, the UI's unit tests and stories, the Playwright e2e
  (the Advanced page, the report dialog and its switch, the launch notice, Clear the scan cache), the core e2e
  (`crates/e2e/tests/diagnostics.rs`: stats in the overview, a stopped scan's problem, the cache cleared and the next
  scan full, the marker over two engines' lives).
- Docs: architecture (the crate's row, "Data": `session.json`, `session.log`, the cache's clear; "Problems and
  reasons": the recent problems; the commands), privacy (the session log, the report), testing (the new tests),
  quality (the crate guard's row), dependencies (`tracing`'s users), a test-case file `docs/test-cases/diagnostics.md`,
  the changelog, the five deferred items out of `docs/deferred/`.

## Open questions

None: the draft's calls were approved as they are, and the choices below are the agent's, each easy to overrule
before the build starts.

## Decisions

- 2026-12-10, the user: the draft is approved with the agent's calls as they are (translated: "yes, I approve both").
  Built on 2026-12-11..12 in parallel with 063, walked by the user by hand and released in 0.4.0 on 2026-12-13. The
  approved calls: diagnostics lives in Settings ("Advanced"), not in the sidebar; the bug report is plain text
  (Markdown headings), paths left out by default, the switch puts them back; the scan cache is cleared by writing an
  empty cache, no new deletion path in the cleaner; the home run stays the user's step at the end and does not block
  the merge; the five deferred files leave `docs/deferred/` when the plan is done, each linked from the conclusions.
- 2026-12-11, the user: build it autonomously with subagents and take the recommended decisions; the thirteen
  agent's calls below are taken as they are.

- 2026-12-11, agent's rulings while building (the user said to take the recommended decisions): the calls above hold,
  with these changes to the design. The privacy rule is deny by default and stricter than "the home is `~`, any other
  `/` leaves the value out" alone: a `/` continues a home path only after a letter, a digit, `.`, `_`, `-` or `/`,
  never after a `%XX` escape; `%2F` and `%2E` are decoded; a value is cut at 300 characters; a whole value that is one
  home path is kept whole; a target or a field name that is not a code identifier is written `unknown`. Under "paths
  left out" the previous session's lines are masked too. A scan's fallback shows its kind only. `scan-stopped` is not
  kept after a module's failure or the user's cancel. The panic hook logs only the file's name and line. A refused
  report id answers `report-gone`. All are in the global plan's Conclusions.

## Agent's calls (to check)

1. A new crate `fresher-diagnostics` (core only) holds the log, its privacy and the report, rather than putting that
   logic in the Tauri shell, which stays thin.
2. Our own `tracing::Subscriber`, no `tracing-subscriber` dependency.
3. The privacy unit is a whole field: a value with a path outside the home is left out whole, not cut around the path.
4. The log keeps `info` and above, 2 000 lines in memory; the file stops at 1 MiB, one previous file kept.
5. The switch "Record a log file for this session" is held in memory, never in `settings.json`.
6. The report is in English only, its headings fixed in Rust; the problems' texts rendered from the dictionary;
   `dev_runs/english.rs` moves into the new crate.
7. `prepare_report` keeps the text it showed and `save_report` writes exactly that text by its id.
8. The marker's broken or unreadable file counts as a clean exit (no false alarm); a failed start writes no marker.
9. After an unexpected exit with a recorded log, its last 1 000 lines go into the report under their own heading.
10. Recent problems: a module's failure, a stopped scan, a cleanup's failed items by kind; command refusals are not
    kept (they show where they happen, and their warn lines are in the log).
11. "Clear the scan cache" has no confirming dialog and is refused while a scan or a cleanup runs.
12. The phase timings are shown on the Advanced page and in the report, not on the Clean up screen (rule 7: one
    question per screen).
13. Advanced sits after Updates and before About in the Settings sidebar.
