# 062 — Diagnostics, the bug report and the overdue deferred items

**Status:** ✅ approved · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** core, engine, store, cleaner,
app/tauri, app/ui, e2e, docs

Drafted on 2026-12-09. The user (translated): "let's do all the deferred things as one plan". It takes the five items
of [`../../deferred/`](../../deferred/README.md) that were due at 0.2.0 and are still open. A draft in one file; the
detailed design and steps come once it is approved.

## Intent

Outside readers now try Fresher (the Habr article, 2026-12-09). When something goes wrong they need one button that
saves what Fresher saw, for them to read and attach to an issue; today each problem is shown only where it happened.

## Goals

- **The session log** ([session-log-file](../../deferred/session-log-file.md)): a bounded ring buffer in memory
  always; "Record a log file for this session" in Settings writes it to the data folder, off again at the next
  launch. The home folder shortened to `~`, no path outside it, no file contents; a test proves it. The scan's phase
  timings as one typed record, shown with the scan's result.
- **The diagnostics corner** ([diagnostics-screen](../../deferred/diagnostics-screen.md)): an "Advanced" group of
  Settings answering "is the app working, and what did it not do?": the version, the permissions, the last scan's
  statistics, the recent problems (texts and codes, no paths).
- **The bug report** ([bug-report-file](../../deferred/bug-report-file.md)): "Save a report…" shows the whole content
  first, one switch leaves paths out, the system's save dialog writes it; nothing is sent. A clean-exit marker in the
  data folder: after an unexpected exit the next launch says so and offers the report.
- **Clear the scan cache** ([own-data-clearing](../../deferred/own-data-clearing.md)) in "Your Fresher data": writes an
  empty cache through the store, which deletes nothing (the first option the item names).
- **The fast scan on the developer's home** ([fast-scan-home-run](../../deferred/fast-scan-home-run.md)): the user's
  run by hand with the release build, read-only, its numbers into plan 004's conclusions; the diagnostics corner's
  statistics give most of them.

## Non-goals

- Sending anything anywhere (no crash reporter, no network: [privacy](../../restrictions/privacy.md)).
- A log on by default on disk.
- A screen of its own: diagnostics is a Settings group.

## Agent's calls (to check)

1. Diagnostics lives in Settings ("Advanced"), not in the sidebar.
2. The bug report is plain text (Markdown headings), paths left out by default; the switch puts them back.
3. Scan cache cleared by writing an empty cache, no new deletion path in the cleaner.
4. The home run stays the user's step at the end of the plan; it does not block the merge.
5. The five deferred files leave `docs/deferred/` when this plan is done, each linked from the conclusions.

## Decisions

- 2026-12-10, the user: the draft is approved with the agent's calls above as they are (translated: "yes, I approve
  both"). Built on 2026-12-11..12 in parallel with 063, walked by the user by hand and released in 0.4.0 on
  2026-12-13.
