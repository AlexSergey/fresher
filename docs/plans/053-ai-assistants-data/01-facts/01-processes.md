# 053/01/01 — Processes and working folders

**Status:** 🔨 in progress · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** core, macos, system, testing

`RunningApps` (`crates/core/src/system/running.rs`) gains `processes()` and `working_folder(pid)` with fail-safe
defaults (an error; `WorkingFolder::Unknown`), with `ProcessEntry` and `WorkingFolder` (design 5).
`SystemFacts::processes()` keeps the list for the scan; `SystemFacts::working_folder(pid)` asks each time.
`fresher_macos::working_folder(pid)` wraps the existing `ffi::libproc::working_folder` and `owner` (no new
`unsafe`): another user's process answers `OtherUser`, a refused or ended one `Unknown`. `MacRunningApps` answers
both from `running_processes()` and it. `FakeRunningApps::with_processes(Vec<FakeProcess>)` states them in tests.

Tests first, negative first: the defaults answer an error and `Unknown`; a fake without processes answers an error; a
child's working folder read by `fresher_macos::working_folder` (a `/bin/sleep` started in a temporary folder); this
Mac's process table lists this test's child with its short name. Checks: `cargo nextest run -p fresher-core
-p fresher-macos -p fresher-system -p fresher-testing`, clippy, fmt.
