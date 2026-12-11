# 062/03/02 — The diagnostics commands

**Status:** ✔️ done · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** app/tauri

## What

- `diagnostics/commands.rs`: `get_diagnostics` (macOS from `macos_version`, the chip from the running slice's
  architecture, `engine.access_status()`, the overview's `LastScan`, `engine.recent_problems()`, the log's state);
  `prepare_report { paths }` (builds `ReportInput` from the same sources and `app_info`'s version and build, keeps
  the text under a new `ReportId`, answers `ReportPreview`); `save_report { id }` (an unknown or older id refused;
  `blocking_save_file` with the file name and a `txt` filter, a cancel answers `cancelled`, the text written with
  `std::fs::write` to the picked path, a failure refused as `Storage` with its warn line).
- `settings_commands::clear_scan_cache`: `engine.clear_scan_cache()` then the folder's new `OwnData`.
- All four in `handler()` and in `ACTIONS` (`save_report`, `clear_scan_cache`) or `READS` (`get_diagnostics`,
  `prepare_report`). The dialog's call stays one small function, like `pick_folder`.
- `docs/architecture/README.md`, "Permissions in the shell" and the commands: the six commands (the rest in 05/02).

## Interfaces

Produces: the commands the UI calls (04/*).

## Checks

- Negative first: `save_report` with an id never prepared, and with the id of an earlier preview, is refused and
  writes nothing; `clear_scan_cache` during a scan answers `busy`; `prepare_report` on a shell whose engine scanned a
  fixture home with a failing module holds the module's code and no path of the fixture, with either `paths`.
- Positive: `get_diagnostics` before any scan has no last scan and no problems; after one it has the stats;
  `prepare_report { in-home }` holds `~/…` of a logged home path; `clear_scan_cache` answers a smaller `OwnData`
  and the next scan has `NoCache` as its fallback; the writer of a saved report writes exactly the preview's text (tested on the function
  behind the dialog, with a temporary path).
- `cargo nextest run -p fresher-app` (the handler and bindings tests included); clippy, fmt.

## Conclusions

- `Session` keeps only the latest prepared report (`diagnostics/prepared.rs`): preparing again replaces it, so the id of
  an earlier preview is refused like an unknown one. Both are refused as `report-gone` (text `core.error.report-gone`), before
  the
  save dialog opens; the dialog's default name is the preview's own file name, kept with the text.
- The save dialog is `pick_save_path` (one small function); `write_report` writes the exact text and, on a failure,
  logs the io error's kind only (its message names the path) and refuses `storage`.
- The capability names in the report are the core dictionary's `core.access.<id>.name`; a tool has none and shows its id.
- `clear_scan_cache` is in `settings_commands` beside `get_own_data` and answers the folder's new `OwnData`.
- `get_diagnostics` and `prepare_report` read the macOS version and the chip when called (a plist read, no disk scan).
