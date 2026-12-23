# 065/01/02 — The progress of the item in hand

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-23 · **Modules:** core, cleaner, testing, engine,
app/tauri, app/ui

Design: [`../00-design.md`](../00-design.md), "The progress".

## What

- `crates/core/src/cleanup/progress.rs`: `ItemProgress` and `ItemStage`, exported. `event.rs`:
  `CleanupProgress { cleanup, item }`, its comment saying when it comes: at most once a second, only for an item in hand
  for 5 seconds, never after the item's own end.
- `crates/core/src/cleanup/port.rs`: `Cleaner::execute` gains `progress: &(dyn Fn(ItemProgress) + Sync)` before `out`.
  Its comment says that it is called from another thread, that it may only publish, and what a cancel does now.
- Every implementation passes it on: `crates/cleaner/src/lib.rs` (not used yet), `crates/testing/src/cleanup_fakes.rs`,
  `crates/engine/src/{testing,high_tests}.rs`, `crates/engine/src/cleanup/testing.rs`,
  `crates/engine/src/apps/uninstall_tests.rs` (two), `crates/e2e/tests/cleaning/mod.rs`, `app/tauri/src/testing.rs`.
  Every caller in a test passes `&|_| {}`; the engine too, until 03/01.
- `crates/core/tests/compile_fail/unconfirmed_plan_execute.rs` and its expected output.
- `FakeCleaner::telling(finding, Vec<ItemProgress>)`: it calls `progress` with each before that item ends.
- The event joins the "nothing to do" arm of `app/tauri/src/dev_runs/run.rs` and the bindings' list; the bindings are
  regenerated. `app/ui/src/state/reduce.ts` takes the event and changes nothing yet.

## Produces

`ItemProgress`, `ItemStage`, `Event::CleanupProgress`, the new `execute`, `FakeCleaner::telling`.

## Checks

- negative: a fake told nothing calls `progress` never; a cancelled fake tells nothing of an item it does not reach; an
  unconfirmed plan still does not compile.
- positive: the JSON of the event for each of the five stages; what a fake was told comes before its item's end; the
  TypeScript union holds `cleanup-progress` with numbers.
- `cargo nextest run -p fresher-core -p fresher-testing -p fresher-cleaner -p fresher-engine -p fresher-app`,
  `cargo clippy --workspace --all-targets -- -D warnings` (every caller compiles), `npm run lint:ts`.
