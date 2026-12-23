# 065/03/01 — The engine

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-23 · **Modules:** engine, docs

Design: [`../00-design.md`](../00-design.md), "The engine" and "After an item went in part".

## What

- `crates/engine/src/cleanup/operation.rs`: the `progress` callback publishes `Event::CleanupProgress` and sets `told`;
  `Run::item` sends the open batch at once when `told` was set. `removes`, `clears` and `went` need no new arm; their
  comments say what an item that went in part does. `Run` gathers the paths of items with `in_part()` that are not among
  `went`.
- `crates/engine/src/results.rs`: `in_part: InPart` (`cleanup/in_part.rs`), filled at the end of a cleanup, cleared in
  `begin` for the findings and in `keep_state` for the picks of Largest.
- `crates/engine/src/cleanup/{plan,pending}.rs`: `sort_out` takes the set and leaves out a finding any part of which is
  at or below one of its paths, with `SkipReason::Changed`; an uninstall's plan passes an empty set.
- `crates/engine/src/cleanup/history.rs`: `Located` gives the sizes of an item only when it ended `Moved` or `Emptied`,
  else zero with `Completeness::Partial`; `trash.rs` follows by itself.
- `crates/engine/src/apps/management.rs`: `PartlyMoved` with `went >= 1` teaches `Granted`.
- `docs/architecture/README.md`: the cleanup's events, what a partly removed item does to results, Trash line and
  growth.

## Produces

The event on the bus; plans that leave a partly removed item out.

## Checks

Negative first, on `FakeCleaner` with the outcomes given:

- a partly deleted finding stays in the results, is in no `FindingsRemoved`, adds nothing to `moved` or `deleted`,
  nothing to "you cleaned", and gives the history no cleanup to "come back" from; the storage map does not take it out.
- selected again, alone, by its category, or by a finding inside it: left out as `Changed`; a neighbour whose name only
  starts the same is not. After a new scan it is offered.
- a partly moved item adds no size to `waiting` nor to `fromCleanups`, and the same for a failed item of several paths;
  `in_trash` counts it.
- it is no problem in Diagnostics; a `DeletePartlyFailed` is one.
- no `CleanupProgress` follows its item's `CleanupItems`, nor `CleanupFinished`, also when the cleaner panics.

Positive:

- a progress is published with the cleanup's id; two quick items before a told one: their outcomes and its own go out as
  soon as it ends.
- a partly moved folder and item of several paths are put back; a stopped uninstall that moved the bundle teaches App
  Management; growth of the place is told no more.
- a journal that fails in the middle of a partly deleted item ends `Stopped`, with the item in the report.

`cargo nextest run -p fresher-engine`, then `-p fresher-e2e`.
