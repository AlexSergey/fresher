# 062/01/02 — The diagnostics types and the recent problems

**Status:** ✔️ done · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** core, engine, app/tauri (bindings)

## What

- `crates/core/src/diagnostics.rs`: `RecentProblem { at, kind, text }`, `ProblemKind` (`module-failed { module }`,
  `scan-stopped`, `cleanup-failed { failure, count }`), `RecentProblems { problems, dropped }`, `Diagnostics`,
  `Chip`, `PreviousExit` (`first`, `clean`, `unexpected { recordedLog }`), `SessionLogState { recording, lines,
  dropped }`, `ReportPaths` (`left-out`, `in-home`), `ReportId`, `ReportPreview { id, text, fileName }`,
  `ReportSaved` (`saved`, `cancelled`). All the IPC types of the plan, so the UI can start on them.
- A failure's kind as a code: `Failure::kind()` (`trash-refused`, …) without its detail, for `cleanup-failed`.
- The text `core.problem.scan-stopped` in the core's locale.
- `crates/engine/src/problems.rs` (new): `RecentProblems` keeper, 50 at most, oldest dropped and counted;
  `observe(&Event, at)` keeps the three kinds of the design; a kept `Text` drops the `DETAIL_ARG` arg and every
  `TextArg::Path` or arg holding a `/`.
- `Bus::publish` hands each event to the keeper first (the keeper lives in the engine's shared state);
  `Engine::recent_problems() -> RecentProblems`.
- `app/tauri/tests/bindings.rs` lists every new type; `bindings.generated.ts` regenerated.

## Interfaces

Produces: the types above (TypeScript in `bindings.generated.ts`), `Engine::recent_problems()`. Unblocks 02/02 and
04/01.

## Checks

- Negative first (`crates/engine/src/problems_tests.rs`): a completed scan, a partial one and a module `Unavailable`
  keep nothing; a failure whose detail and path args hold `/Users/ann/x` and `/Volumes/y` is kept with neither; the
  51st problem drops the oldest and counts it.
- Positive: a failed module, a stopped scan and a cleanup with two `TrashRefused` and one `DeleteFailed` give one,
  one and two problems, in order, with the clock's time.
- Core: the serde shape of each new type (kebab-case tags, camelCase fields).
- `cargo nextest run -p fresher-core -p fresher-engine`; the bindings test; clippy, fmt.
