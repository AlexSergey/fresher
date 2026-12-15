# 010/02/05 — The commands, the bindings and the moment

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-15 · **Modules:** core, store, engine, diagnostics, app/tauri, app/ui

Design: [`readme.md`](./readme.md), section 8. Two thin read commands over step 04's methods, their TypeScript types,
the typed IPC functions, the mock, and a text argument that names a scan by its date and time. No screen yet.

## Files and interfaces

- `app/tauri/src/commands.rs` (or a new `history_commands.rs` beside `apps_commands.rs`, if `commands.rs` is long):

  ```rust
  /// Every scan kept, the disk and the categories over time; read now, when History's tab opens.
  #[tauri::command(async)]
  pub(crate) fn get_history(engine: State<'_, Engine>) -> History { engine.history() }

  /// Two scans compared; `null` when the history no longer has one of them.
  #[tauri::command(async)]
  pub(crate) fn compare_scans(engine: State<'_, Engine>, pair: ScanPair) -> Option<ScanComparison> {
      engine.compare_scans(pair)
  }
  ```

  Registered in `app/tauri/src/lib.rs`'s handler, and added to `READS` in `app/tauri/src/dev_runs/commands.rs` (the
  array's length changes; the classification test must pass).

- `crates/core/src/text.rs`: `TextArg::Moment(Timestamp)`, serialised `{ "kind": "moment", "value": … }`. Every
  exhaustive `match` on `TextArg` in the workspace gets its arm (the texts check, diagnostics); a moment is formatted
  like a date wherever Rust formats one.
- `app/tauri/tests/bindings.rs`: the declarations of `History`, `HistoryProblem`, `HistoryScan`, `SeriesValue`, `Link`,
  `CategorySeries`, `SeriesChange`, `Direction`, `Moved`, `ScanPair`, `ScanComparison`, `DiskChange`, `PlaceChange`,
  `CategoryChange`, `ComparisonNote`, after part 01's growth types. Regenerate with
  `UPDATE_BINDINGS=1 cargo nextest run -p fresher-app --test bindings` and read the diff: only these types and the
  `TextArg` union change.
- `app/ui/src/ipc/index.ts`: `getHistory: 'get_history'`, `compareScans: 'compare_scans'` in `COMMANDS`;
  `export const getHistory = (): Promise<History> => call('getHistory', {});`
  `export const compareScans = (pair: ScanPair): Promise<ScanComparison | null> => call('compareScans', { pair });`
- `app/ui/src/ipc/mock.ts`: answers from `app/ui/src/test/history.ts` (new): `HISTORY` (six scans over 45 days, one
  gap, one macOS mark, one partial scan, three category series with a change each way and none), `HISTORY_ONE_SCAN`,
  `HISTORY_EMPTY`, `HISTORY_NEWER`, and `COMPARISON` (a disk change, three places and three categories in both
  directions, a cleaned sum, the three notes, macOS), `COMPARISON_NOTHING` (both lists empty). Plain data, typed with
  the generated types, shared by tests, stories and the e2e mock later.
- `app/ui/src/i18n/translate.ts`: `case 'moment'`, formatted with
  `new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' })`.

## Tests (negative first)

- `app/tauri/src/commands.rs` tests: negative `get_history_without_a_points_file_has_no_scan_and_no_problem`;
  `compare_scans_of_times_not_kept_answers_null`. Positive `get_history_lists_the_scans_of_the_points_file` (a shell
  with a points file of two lines written by `FileScanPoints::append`).
- `app/tauri/src/dev_runs/commands.rs`: the existing classification test covers the two names.
- `crates/core/src/text.rs`: positive `a_moment_is_serialised_with_its_kind`.
- `app/ui/src/i18n/translate.test.ts`: positive `formats a moment with its date and time`.
- `app/ui/src/ipc/index.test.ts`: the two calls pass their names and arguments (follow the file's pattern).

## Checks

`cargo nextest run -p fresher-app -p fresher-core`, the bindings test, `npm run lint:rust`, `npm run lint:ts`,
`npx vitest run src/i18n/translate.test.ts src/ipc/index.test.ts` (from `app/ui`), `npm run knip` (the new test data
is used by the mock).

Commit: `feat(app): the commands of the history and of two scans compared`
