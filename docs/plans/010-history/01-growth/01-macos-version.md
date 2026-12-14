# 010/01/01 — The macOS version in each point

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** core, store, engine, docs

Design: [`../00-design.md`](../00-design.md), section 1. Every full scan already appends one point to `points.jsonl`;
from this step on it also says which macOS it ran on.

## Files and interfaces

- `crates/core/src/system/installs.rs`: `impl std::fmt::Display for SystemVersion`, written `<major>.<minor>`
  (`27.2`; `15` parsed is written `15.0`).
- `crates/core/src/point.rs`: `ScanPoint` gets, after `app_version`:

  ```rust
  /// The version of macOS at the scan; `None` when it could not be read.
  pub macos: Option<SystemVersion>,
  ```

- `crates/store/src/points/lines.rs`: `StoredPoint` gets `pub(super) macos: Option<String>` with
  `#[serde(default, skip_serializing_if = "Option::is_none")]`, after `app`, written with the `Display` above. The
  header and `VERSION` (1) do not change.
- `crates/store/src/points/view.rs`: `pub fn macos(&self) -> Option<SystemVersion>`; a text that
  `SystemVersion::parse` refuses reads as `None` and does not drop the line.
- `crates/engine/src/point.rs`: `of_scan(shared, plan, system, outcome)` takes the scan's `&SystemFacts` (`system` in
  `session::run`) and asks `system.system_version()`, only once it is known that a point is made. An error is `None`,
  with one `tracing::info!` line without a path. `assemble` takes the version as an argument; `bench::point_of`
  passes `None`.
- `docs/restrictions/privacy.md`, the rule of `points.jsonl`: "a time and versions" becomes "a time and the versions
  of the app, of macOS and of each category".

## Rules

- The version is read through the port that exists (`InstallRecords::system_version`): no new port, no process run,
  nothing read at the app's start, nothing for a scan that leaves no point.
- A version that cannot be read never changes the scan or stops the point.

## Tests (negative first)

- core, `installs.rs`: `a_version_is_written_as_major_and_minor`.
- store, `points/tests.rs`:
  - negative: `a_line_without_macos_reads_as_none` (a line exactly as 0.4.0 writes it);
    `a_macos_text_that_is_no_version_reads_as_none_and_keeps_the_point`;
    `a_point_without_macos_writes_no_such_field`.
  - positive: `the_macos_version_round_trips`; `a_trim_keeps_the_macos_version_of_the_points_it_keeps`.
- engine, `point_tests.rs`:
  - negative: `a_macos_version_that_cannot_be_read_leaves_the_point_without_one` (the default `FakeInstallRecords`
    fails); `a_scan_of_narrower_roots_never_asks_the_macos_version` (`FakeInstallRecords::calls`).
  - positive: `a_point_keeps_the_macos_version_of_its_scan` (`FakeInstallRecords::default().with_version(27, 2)`).
- The existing tests that build a `ScanPoint` get the new field.

## Checks

`cargo nextest run -p fresher-core -p fresher-store -p fresher-engine`, `cargo nextest run -p fresher-e2e --test points`,
`npm run lint:rust`. The bindings do not change (`cargo nextest run -p fresher-app --test bindings`).

Commit: `feat(engine): each scan point keeps the macOS version`
