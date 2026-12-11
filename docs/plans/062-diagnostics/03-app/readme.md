# 062/03 — The shell: the log installed, the marker kept, the commands

**Status:** ✔️ done · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** app/tauri, store, diagnostics

## Goal

The app installs the session log, keeps the clean-exit marker, and answers the six commands of the design.
Design: [`../00-design.md`](../00-design.md), "The commands".

## Steps

| #   | Step                                                                   | Status      | Modules   | Runs                                   |
| --- | ---------------------------------------------------------------------- | ----------- | --------- | -------------------------------------- |
| 01  | [The log, the panic hook and the marker at start and exit](./01-wiring.md) | ✔️ done | app/tauri | after 01/04 and 02/01; parallel with 02/02 and 04/01 |
| 02  | [The diagnostics commands](./02-commands.md)                           | ✔️ done     | app/tauri | after 03/01, 01/03 and 02/02            |

One agent, in order: both steps touch `lib.rs`, `compose.rs` and `dev_runs/commands.rs`.

## Conclusions

Built on 2026-12-11 (`9d5224ef`, `4ef2ec0e`), then one fix round (`cfc5fbba`). **Ruling R10 (2026-12-11):** turning
recording on is ordered start, `set_log(true)`, sink, and a marker that cannot be written answers `storage` with no
sink, so the marker never names an older session's file; a report id that is unknown or replaced is refused with its
own kind `report-gone` ("This report is out of date. Prepare it again."), before the save dialog opens, and the
dialog's default name is the preview's own file name. Only the latest prepared report is kept. A start refused after
`begin` writes `running` and then `ended`, so it is not reported as a crash.
