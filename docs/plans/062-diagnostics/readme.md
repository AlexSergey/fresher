# 062 — Diagnostics, the bug report and the overdue deferred items

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** core, scanner, engine, store,
testing, sandbox, diagnostics, app/tauri, app/ui, scripts, e2e, docs

Drafted on 2026-12-09. The user (translated): "let's do all the deferred things as one plan". It takes the five items
of [`../../deferred/`](../../deferred/README.md) that were due at 0.2.0 and are still open. The detailed design:
[`00-design.md`](./00-design.md) (written 2026-12-10 after the approval; the cleaner is not touched, so it left the
modules, and the new crate `fresher-diagnostics` joined them).

## Intent

Outside readers now try Fresher (the Habr article, 2026-12-09). When something goes wrong they need one button that
saves what Fresher saw, for them to read and attach to an issue; today each problem is shown only where it happened.

## Goals

- **The session log** ([session-log-file](https://github.com/AlexSergey/fresher/blob/48e06cc8/docs/deferred/session-log-file.md)): a bounded ring buffer in memory
  always; "Record a log file for this session" in Settings writes it to the data folder, off again at the next
  launch. The home folder shortened to `~`, no path outside it, no file contents; a test proves it. The scan's phase
  timings as one typed record, shown with the scan's result.
- **The diagnostics corner** ([diagnostics-screen](https://github.com/AlexSergey/fresher/blob/48e06cc8/docs/deferred/diagnostics-screen.md)): an "Advanced" group of
  Settings answering "is the app working, and what did it not do?": the version, the permissions, the last scan's
  statistics, the recent problems (texts and codes, no paths).
- **The bug report** ([bug-report-file](https://github.com/AlexSergey/fresher/blob/48e06cc8/docs/deferred/bug-report-file.md)): "Save a report…" shows the whole content
  first, one switch leaves paths out, the system's save dialog writes it; nothing is sent. A clean-exit marker in the
  data folder: after an unexpected exit the next launch says so and offers the report.
- **Clear the scan cache** ([own-data-clearing](https://github.com/AlexSergey/fresher/blob/48e06cc8/docs/deferred/own-data-clearing.md)) in "Your Fresher data": writes an
  empty cache through the store, which deletes nothing (the first option the item names).
- **The fast scan on the developer's home** ([fast-scan-home-run](../../deferred/fast-scan-home-run.md)): the user's
  run by hand with the release build, read-only, its numbers into plan 004's conclusions; the diagnostics corner's
  statistics give most of them.

## Non-goals

- Sending anything anywhere (no crash reporter, no network: [privacy](../../restrictions/privacy.md)).
- A log on by default on disk.
- A screen of its own: diagnostics is a Settings group.

## Plans

| #   | Plan                                                                                         | Status      | Modules                                           |
| --- | -------------------------------------------------------------------------------------------- | ----------- | ------------------------------------------------- |
| 01  | [The core's numbers, problems and cache, and the store's session files](./01-core-and-store/readme.md) | ✔️ done     | core, scanner, engine, store, testing, sandbox |
| 02  | [The crate fresher-diagnostics: the session log and the report](./02-diagnostics-crate/readme.md) | ✔️ done     | diagnostics, app/tauri, scripts, docs     |
| 03  | [The shell: the log installed, the marker kept, the commands](./03-app/readme.md)            | ✔️ done     | app/tauri, store, diagnostics                     |
| 04  | [The Advanced page, the report dialog and Clear the scan cache](./04-ui/readme.md)           | ✔️ done     | app/ui                                            |
| 05  | [The e2e, the docs, the user's walk and the home run](./05-finish/readme.md)                 | 🔨 in progress | e2e, app/ui, docs                                 |

Fourteen steps in four lanes, so subagents can work side by side (2026-12-11..12, beside plan 063). Each lane is
one agent:

- **2026-12-11, first, in parallel:** lane A (core, engine) 01/01 → 01/02 → 01/03; lane B (store) 01/04; lane C
  (diagnostics) 02/01.
- **2026-12-11, once 01/02 is in:** lane C 02/02; lane D (UI) 04/01 on the mock; the shell 03/01 once 01/04 and
  02/01 are in.
- **2026-12-12:** the shell 03/02 (after 01/03 and 02/02); lane D 04/02 and 04/03 in parallel.
- **2026-12-12, last:** 05/01, then 05/02 (its docs may start beside 05/01), then the user's walk.

05/03, the home run, is the user's after the walk and does not hold the merge. Two agents never edit the same file at
once (the plans' readmes say which files their steps share).

## Agent's calls (to check)

1. Diagnostics lives in Settings ("Advanced"), not in the sidebar.
2. The bug report is plain text (Markdown headings), paths left out by default; the switch puts them back.
3. Scan cache cleared by writing an empty cache, no new deletion path in the cleaner.
4. The home run stays the user's step at the end of the plan; it does not block the merge.
5. The five deferred files leave `docs/deferred/` when this plan is done, each linked from the conclusions.

The detailed design's own calls, made on 2026-12-10 and waiting for a confirm: [`00-design.md`](./00-design.md),
"Agent's calls (to check)".

## Decisions

- 2026-12-10, the user: the draft is approved with the agent's calls above as they are (translated: "yes, I approve
  both"). Built on 2026-12-11..12 in parallel with 063, walked by the user by hand and released in 0.4.0 on
  2026-12-13.
- 2026-12-11, the user: build it autonomously with subagents, taking the recommended decisions; the design's
  agent's calls are taken as they are.

## Conclusions

**Built on 2026-12-11** on `feat/062-diagnostics`, step by step, each reviewed (plans 01 to 04 are done; their
conclusions list the commits). **Squash-merged into `main` before the user's walk** as `f032ff00` (the user,
2026-12-11: "merge into main"); the plan stays 🔨 until the user's walk (05/02); the home run (05/03) is the user's
after the walk.

What was built: `ScanStats` with the phase timings on the last scan; the recent problems; `Engine::clear_scan_cache`
over `ScanCache::clear` (empty files, nothing deleted); the store's `session.json` marker and `session.log`; the new
crate `fresher-diagnostics` (the session log as our own `tracing::Subscriber`, its redaction, the report); the shell's
wiring and six commands; the Advanced page, the report dialog, the notice after an unexpected exit and the Clear row.
The five deferred items are closed except the home run: [session-log-file](https://github.com/AlexSergey/fresher/blob/48e06cc8/docs/deferred/session-log-file.md),
[diagnostics-screen](https://github.com/AlexSergey/fresher/blob/48e06cc8/docs/deferred/diagnostics-screen.md),
[bug-report-file](https://github.com/AlexSergey/fresher/blob/48e06cc8/docs/deferred/bug-report-file.md) and
[own-data-clearing](https://github.com/AlexSergey/fresher/blob/48e06cc8/docs/deferred/own-data-clearing.md) were
removed from `docs/deferred/` (their last version is at `48e06cc8`, the last commit of `main` before this plan);
`fast-scan-home-run` stays there until 05/03 is written.

**Rulings made while building** (2026-12-11; the user said to take the recommended decisions, so each is recorded
here and not asked):

- **R0** the design's thirteen agent's calls are taken as they are.
- **R1** under "paths left out" the report also masks the home's paths in the previous session's lines: a run
  starting at `~` goes to the next ` <name>=` or the line's end and becomes `<a path in your home>`; the design's
  words "no `~/` at all" hold for the whole report.
- **R2** 05/01 runs the two e2e suites; the whole `npm run pre-push` runs once at the end, not twice.
- **R3** the docs and the walk list are written by the build; the walk and 05/03 are the user's.
- **R4** a scan's full-scan fallback can carry a path or an entry's name, so the report and the page show only its
  kind.
- **R5** `scan-stopped` is not kept after a module's failure (it is already a problem) nor after the user's own cancel.
- **R6** the panic hook logs only the source file's name and line (`session.rs:42`): a `/` in a value would leave it
  out whole.
- **R7, R7b, R8, R9** the privacy rule of the log, deny by default: the home becomes `~`; a `/` continues a home path
  only after a letter, a digit, `.`, `_`, `-` or `/`, never after a `%XX` escape; `%2F` and `%2E` are decoded first;
  a value is cut at 300 characters; a whole value that is one home path is kept whole; any other `/` leaves the value
  out; a target or field name that is not a code identifier is written `unknown`; a sink that panics is dropped. The
  report's previous-session lines use the same one rule. The cost: a rare home path (`~/a,/b`, a name with `(`) is
  left out.
- **R10** a refused report id answers its own kind `report-gone`; recording is started in the order start, marker,
  sink.
- **R11** (2026-12-11) a rescan's full-scan reason is logged only by its code (`FullScanReason::code`,
  `CheckDifference::code`), and an installer receipt that is skipped is logged without its file name: a name has no
  `/`, so the redaction would keep it.
- **R12** (2026-12-11) a session marker that cannot be read or written is logged as a warning and the app starts
  without one; the last session then counts as first or ended, never as a crash: a disk cleaner must launch on a full
  disk.

**The user's walk** (pending, not done): DG-01..DG-06 of [`test-cases/diagnostics.md`](../../test-cases/diagnostics.md)
on the development build with a real scan of the home, and DG-01, DG-03 and DG-06 once on a release build
(`npm run build`). The list: (1) Advanced before and after a scan, its numbers against the scan; (2) the log switch,
`session.log` in the data folder, no path outside `~`, off at the next launch; (3) Save a report… with paths left out,
read whole, the file the same text; (4) `kill -9` and the notice; (5) Clear the scan cache, then a scan that reads
every folder; (6) the menu's Quit, the Dock's Quit and Quit & Reopen after Full Disk Access are not crashes. Find
anything: fix it or write it to `docs/known-issues/` before the merge; set the results in the table of
[`test-cases/README.md`](../../test-cases/README.md). Then 05/03, the fast scan on the home, by hand.

Not verified here: nothing of the above by a person; the autotests and the e2e hold the redaction, the commands and
the flows on fixtures and mocks.
