# 062/02/02 — The report

**Status:** ✔️ done · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** diagnostics, app/tauri

## What

- `crates/diagnostics/src/english.rs`: `english(&Dictionary, &Text) -> Option<String>`, moved from
  `app/tauri/src/dev_runs/english.rs` with its tests; `dev_runs` calls the crate's (a path arg goes through the
  `Redactor` in the report, as it is in the dev record).
- `crates/diagnostics/src/report.rs`: `ReportInput<'a> { made: Timestamp, version, build: &'a str, macos, chip,
  previous_exit, access: &'a AccessStatus, capability_names, last_scan: Option<&'a LastScan>, problems: &'a
  RecentProblems, dictionary: &'a Dictionary, log: &'a [LogLine], log_dropped, recording, previous_log: &'a [String] }`
  and `Report::render(&ReportInput, ReportPaths) -> String`: the headings and lines of the design, in that order; a
  section with nothing says so in one line ("No scan yet in this session.", "No problems in this session."); the
  previous session's section only when it has lines. Sizes and counts with thin-space thousands as in the design;
  milliseconds as seconds with one decimal.
- `file_name(made: Timestamp) -> String`: `Fresher report 2026-12-11.txt`.

## Interfaces

Produces: `Report::render`, `file_name`, `english` for 03/02.

## Checks

- Negative first: with `ReportPaths::LeftOut` the text holds no `~/`; with either value it holds no `/Users/`,
  `/Volumes/` nor `/private/`, even when a problem's text or a capability's name was given one; an empty input renders
  every heading with its "nothing" line; a previous log with no lines adds no heading.
- Positive: a golden text (`crates/diagnostics/tests/golden/report.md`) of a full input, compared byte for byte;
  `InHome` puts `~/Projects/app` back where it was; the phase times read "walk 12.3 s"; the file name of a fixed
  timestamp.
- `cargo nextest run -p fresher-diagnostics -p fresher-app` (the dev record's English); clippy, fmt.

## Conclusions

- `ReportInput.capability_names` is `&[(Capability, String)]`: a capability without a name shows its id. `macos` is
  `Option<&str>`. `english` moved with its tests; `dev_runs` calls the crate's (`clock::at_secs` and `Utc::date` are
  now used by tests only).
- Every text that is not a log line (the version, the build, macOS, problem texts, capability names and notes) goes
  through `Redactor::new(None)` on one line: a value with a `/` is written `<left out>`.
- A scan's fallback reason shows only its kind, one fixed phrase per variant, never the payload.
- The previous session's lines (`previous.rs`): a run starting at `~/` (or a bare `~` value) goes to the next
  ` <name>=` or the end of the line; `LeftOut` writes `<a path in your home>` for it, `InHome` keeps it when it is
  one path. A line with a `/` outside such a run, a `/..`, or a run that is not one path is dropped.
- The golden text is `crates/diagnostics/tests/golden/report.md`, compared byte for byte by
  `tests::report::positive::the_full_report_is_the_golden_text`; `UPDATE_GOLDEN=1` rewrites it.
