# 062/01/04 — The clean-exit marker and the log file

**Status:** ✔️ done · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** store

## What

- `crates/store/src/session/` (new): `marker.rs`, `log_file.rs`, `tests.rs`.
- `FileSessionMarker`: `begin(&DataFolder) -> Result<(Self, LastSession), StoreError>` reads `session.json`
  (`{ format: "session", version: 1, state, log }`) and writes `running`; `set_log(true)`; `end()` writes
  `ended`. The store's own `LastSession`: no file is `First`, `ended` is `Ended`, `running` is
  `Running { recorded_log: log }`, a broken or newer file is `Ended` (logged). Written with `write_atomic`. The app
  maps it to the core's `PreviousExit` (03/01), so this step needs nothing of lane A.
- `FileSessionLog`: `start(&DataFolder, cap) -> Result<Self, StoreError>` renames `session.log` to
  `session.previous.log` if there is one, then opens a new `session.log` (mode 0600); `append(&self, line: &str)`
  adds one line, and past `cap` (1 MiB) writes one last line "the log reached its limit" and nothing more;
  `read_last(&DataFolder, lines) -> Result<Vec<String>, StoreError>` reads at most the last `lines` of
  `session.log`, bounded by the cap.
- `atomically_written_files` names `session.json` (its stale temporary files are cleared at start); exports in
  `lib.rs`.

## Interfaces

Produces: `FileSessionMarker`, `LastSession`, `FileSessionLog`, `SESSION_LOG_CAP` for 03/01.

## Checks

- Negative first: a broken, empty or newer `session.json` is `Ended` and is overwritten with `running`; the log stops
  at its cap with one last line; `read_last` of no file is empty; a `session.log` that is a link is refused (as
  `DataFolder::file` refuses names); `session.json` holds no path.
- Positive: `begin` on a new folder is `First`; `begin` then `end` then `begin` is `Ended`; `begin` then `begin`
  (no `end`) is `Running`, with `recorded_log` after `set_log`; a second `start` keeps the first file as
  `session.previous.log`; `read_last(3)` answers the last three lines in order; `atomically_written_files`'s test
  names `session.json`.
- `cargo nextest run -p fresher-store`; clippy, fmt.

## Conclusions

- `FileSessionMarker` takes `&self` (its log flag is behind a mutex), so the app can share it; `set_log` and `end`
  return `Result`. `FileSessionLog::append(&self, line)` returns nothing: a line that cannot be written is dropped, and
  a poisoned lock is recovered, so the logging sink never fails or panics.
- A line is one line: newlines inside it become spaces. `start` refuses a `session.log` that is not a plain file and
  opens the new one with `create_new`, so a link planted after the check is not followed.
- `read_last` reads the last `SESSION_LOG_CAP` bytes at most and starts at a whole line.
