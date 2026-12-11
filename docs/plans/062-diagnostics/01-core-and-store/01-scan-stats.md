# 062/01/01 — The scan's phase timings

**Status:** ✔️ done · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** core, engine

## What

- `crates/core/src/diagnostics.rs` (new): `ScanStats` and `ScanPhases` as in the design, every `u64`
  `#[ts(type = "number")]`, camelCase; exported from `lib.rs`.
- `LastScan` gains `stats: ScanStats`; every literal of it in the tests gets one (`ScanStats::default()` where the
  numbers do not matter).
- `crates/engine/src/session.rs`: `run` reads `clock.now()` around `decide_access`, the walk, `finish_modules`,
  `resolve_claims` + `commit`, and at `begin`/`end`; the counts come from the `WalkSummary` (entries, unreadable
  and not scanned summed, fallback) and the output's numbered findings. `Output::end` puts the record into
  `LastScan`. A phase that did not run is 0; a walk that did not end has 0 entries.

## Interfaces

Produces: `ScanStats`, `ScanPhases`, `LastScan.stats` (the overview carries it).

## Checks

- Negative first (`crates/engine/src/stats_tests.rs`): a cancelled scan has 0 entries and `commit` 0; a scan whose
  module fails still times its other phases; a stopped walk keeps `walk` and 0 `modules`.
- Positive: with `FakeClock` advanced by a scripted walk and module (`fresher-testing`), each phase reads exactly
  its milliseconds and `total` covers them; a rescan's fallback is in `stats.fallback`.
- Core: the serde shape of `ScanStats` (camelCase, numbers).
- `cargo nextest run -p fresher-core -p fresher-engine`; `UPDATE_BINDINGS=1 cargo nextest run -p fresher-app --test
  bindings` and the diff reviewed; clippy, fmt.

## Conclusions

- `ScanStats` and `ScanPhases` are in `crates/core/src/diagnostics.rs`; `LastScan.stats` is set in `Output::end`.
- `fallback` is a `FullScanReason`, so it and the types it holds (`CheckFailure`, `CheckDifference`, `FoldedPart`,
  `JournalGap`) gained `TS` and are in the bindings. A `CheckFailure` and some `CheckDifference` variants carry a path
  inside a scan root: the report and the Advanced page (062/02/02 and 062/04/01) must not print them.
- A phase is timed around the work it covers, so a cancelled walk keeps its `walk`, and a walk that failed leaves
  `modules` to what the modules' `finish` took (they still run, told the walk is not complete).
- The UI fixtures that build a `LastScan` take `noStats` from `app/ui/src/test/scan-stats.ts`.
