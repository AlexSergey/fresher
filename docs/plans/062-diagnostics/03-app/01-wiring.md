# 062/03/01 — The log, the panic hook and the marker at start and exit

**Status:** ✔️ done · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** app/tauri, app/ui (ipc)

## What

- `app/tauri/src/diagnostics/mod.rs` (new folder): `Session` managed as state: the `Arc<SessionLog>`, the marker
  (`Mutex<Option<FileSessionMarker>>`), the previous exit (the store's `LastSession` mapped to `PreviousExit`), the
  previous session's log lines, whether the log is recorded (the `FileSessionLog` itself sits in the log's sink). The
  prepared reports come with 03/02.
- `lib.rs` `run()`: `SessionLog` set as the global default before the builder (a failure to set it is ignored: a
  test harness may hold one), the panic hook (location and thread name, never the message), then the builder.
- `start()`: `set_home` right after the home lookup; `FileSessionMarker::begin` right after the instance lock; on
  `Running { recorded_log: true }`, `FileSessionLog::read_last(1000)`, kept as the file holds it (the report masks it).
- `shell::on_exit`: `end()` on the marker after the engine's shutdown, so a relaunch and every quit write `ended`.
- `diagnostics/commands.rs`: `record_session_log { on }` (on: `FileSessionLog::start`, `set_log(true)`, the sink set;
  off: the sink dropped, the file kept) answering `SessionLogState`; `get_previous_exit`. In `handler()` and in
  `dev_runs::commands`' `ACTIONS` / `READS`.

## Interfaces

Produces: the managed `Session`, `record_session_log`, `get_previous_exit`, for 03/02 and the UI.

## Checks

- Negative first (`diagnostics/tests.rs`, on `testing::Shell`): a shell started after a clean end answers `clean`;
  a failed start writes no marker; turning recording off twice is no error and keeps the file; the recorded file
  holds no path outside the fixture home; the panic hook's line holds no panic message.
- Positive: two shells on one data folder, the first never exiting: the second answers `unexpected`; after
  `on_exit` the next answers `clean`; recording on writes the ring's lines then new ones to `session.log`; a
  crashed session's recorded lines come back in the previous log; the handler test still matches `ACTIONS` and
  `READS`.
- `cargo nextest run -p fresher-app`; clippy, fmt.

## Conclusions

- The marker and `session.log` live in the identifier's data folder (the one the instance lock holds), also in sandbox
  mode and with `FRESHER_DATA_DIR`: only one process of an identifier runs, so the marker always means this app.
- The log's home is the home as the disk spells it (`compose::disk_home`), set right after the one home lookup.
- The previous session's lines are kept as `session.log` holds them: the report masks them with its paths choice
  (the crate's `previous_line`), so no second pass runs at start.
- Turning recording off keeps the marker's `log: true`: the kept `session.log` still holds this session's lines. Asking
  for what already is (on twice, off twice) changes nothing.
- The config test keeps the UI's `COMMANDS` equal to the handler, so the two names are added to `ipc/index.ts`'s
  `COMMANDS` here; their typed calls come with 04/01. The prepared reports are added to `Session` by 03/02.
- A start refused after `begin` writes `running`, then `ended` through the start-failure dialog's exit, so a refused
  start is not reported as a crash at the next launch.
- Turning recording on starts the file, then sets the marker's `log` flag, then sets the sink: a marker that cannot be
  written leaves the fresh file unused and answers `storage`, so the marker never names an older session's file.
