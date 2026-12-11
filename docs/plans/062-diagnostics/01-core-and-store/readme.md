# 062/01 — The core's numbers, problems and cache, and the store's session files

**Status:** ✔️ done · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** core, scanner, engine, store, testing, sandbox

## Goal

The typed record of a scan's phases, the recent problems with no paths, the IPC types of diagnostics, the scan cache
cleared through the store, and the two session files of the data folder. Design: [`../00-design.md`](../00-design.md).

## Steps

| #   | Step                                                                      | Status      | Modules                              | Runs                                       |
| --- | ------------------------------------------------------------------------- | ----------- | ------------------------------------ | ------------------------------------------ |
| 01  | [The scan's phase timings](./01-scan-stats.md)                            | ✔️ done     | core, engine                         | lane A, first                              |
| 02  | [The diagnostics types and the recent problems](./02-types-and-problems.md) | ✔️ done | core, engine, app/tauri (bindings) | lane A, after 01                           |
| 03  | [Clear the scan cache](./03-clear-scan-cache.md)                          | ✔️ done     | core, store, scanner, engine, testing, sandbox | lane A, after 02                 |
| 04  | [The clean-exit marker and the log file](./04-session-files.md)           | ✔️ done     | store                                | lane B, from the start, parallel with lane A |

Lane A (01 → 02 → 03) is one agent: the three steps touch `crates/core/src/lib.rs`, `engine.rs` and the bindings.
Step 04 touches only `crates/store/src/session/`, `lib.rs` and `own_files.rs` of the store, so it runs beside them.

## Conclusions

Built on 2026-12-11 (`a8d075df`, `3ee2fe35`, `55c9ef5f`, `af26c75a`, each reviewed); what each step built is in its
own Conclusions. Decisions made on the way: a module's failure ends the scan as stopped, so it would have given two
problems; **ruling R5 (2026-12-11):** `scan-stopped` is kept only when the scan stopped for a reason that is not
already a problem and is not the user's own cancel (the engine's cancel path tells the keeper, and the flag is cleared
at `ScanFinished`, with the machine's lock held across the cancel and the mark, `9c2eecfe`, `d70d03c1`). **Ruling R4:**
`ScanStats.fallback` can carry a path, so the report and the page show only its kind. Clearing the cache leaves its
slot files at 0 bytes, so the footprint's file count is unchanged.
