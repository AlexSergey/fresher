# 010/03/03 — The findings in `get_history`, and their bindings

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-15 · **Modules:** core, engine, testing, app/tauri, app/ui

Design: [`readme.md`](./readme.md), sections 7 and 8. `History` gets its `findings`; the engine fills them when the
user opens the tab Disk over time, from the points and the journal's cleanups; the TypeScript types follow. No screen
shows them yet: every History of the interface's test data gets `findings: []`, so nothing on screen changes.

## Files and interfaces

- `crates/core/src/history/view.rs`: `History` gets, after `pair`:

  ```rust
  /// What keeps growing and what came back after a cleanup: at most `findings`, the largest growth first.
  pub findings: Vec<Finding>,
  ```

  `History::failed` and `timeline` set it empty: the timeline does not read the journal; the engine fills it. Every
  struct literal of `History` in the workspace's tests gets `findings: Vec::new()` (the compiler lists them).

- `crates/engine/src/history.rs`, `history(shared)`:

  ```rust
  let now = Now::of(shared);
  let history = history::timeline(&past, &HistoryRules::DEFAULT, &GrowthRules::DEFAULT, |id| now.shown(id));
  let cleanups = match (shared.cleanup.as_ref(), past.first()) {
      (Some(ports), Some(oldest)) => cleanups_since(ports, oldest.at, &now.ignored),
      _ => Vec::new(),
  };
  let findings = history::findings(&past, &cleanups, &HistoryRules::DEFAULT, |id| now.shown(id),
      |name| now.folder_shown(name));
  History { findings, ..history }
  ```

  The module's doc comment says that the history now reads the journal's cleanups since the oldest kept scan, for
  "came back". `compare` does not change.

- `app/tauri/tests/bindings.rs`: the declarations of `Finding` (in TypeScript `HistoryFinding`, by `#[ts(rename)]`, since a scan's `Finding` exists), `FindingSubject` and `Pattern`, after `History`'s.
  Regenerate with `UPDATE_BINDINGS=1 cargo nextest run -p fresher-app --test bindings` and read the diff: only these
  three types and the `findings` field of `History` change.
- `app/ui/src/test/history.ts`: `findings: []` in `HISTORY`, `HISTORY_ONE_SCAN` and `HISTORY_EMPTY` (and so in
  `HISTORY_NEWER`). Any other literal of `History` in `app/ui` (tests, `e2e/core-mock.ts`) gets it too; `npm run
  lint:ts` lists them.

## Rules

- The journal is read **only** inside `history()`, and only when the points could be read and hold at least 3 scans (`CAME_BACK_SCANS`, what a came-back needs: a base after the cleanup and a newer scan; as built);
  a history with a problem answers `History::failed` as today, without reading the journal.
- No cleanup ports (a build without them): no `came-back`, `keeps-growing` still told.
- The ignore lists are those of the moment of the call, for both the points and the cleanups.
- Measure by hand in release, as part 02 did: `history()` on a full 1 MiB points file with a 4 MiB journal, the quickest
  of ten in each of three runs; the limit is 100 ms. Write the numbers into the report (step 07 puts them in the
  conclusions). Do not commit the measuring code unless it is an `#[ignore]`d test like part 02's.

## Tests (negative first)

`crates/engine/src/history_tests.rs`, with `RecordingPoints::with_past` / `failing_past` and `MemoryCleanupJournal`.

- negative:
  `nothing_reads_the_history_until_it_is_asked` (existing): also asserts that the journal's `since` was not called (add
  a call counter to the fake if it has none, in `fresher-testing`);
  `a_history_that_cannot_be_read_reads_no_journal_and_finds_nothing`;
  `a_history_of_two_scans_finds_nothing`;
  `a_category_ignored_now_has_no_finding`;
  `a_folder_ignored_now_has_no_finding`;
  `a_category_counted_by_status_has_no_finding`;
  `a_cleanup_put_back_does_not_come_back`;
  `an_unreadable_journal_still_finds_what_keeps_growing`.
- positive:
  `a_folder_that_grew_at_three_scans_keeps_growing`;
  `a_category_cleaned_and_grown_again_came_back_with_its_cleanup`;
  `the_journal_is_read_anew_at_each_ask`.

## Checks

`cargo nextest run -p fresher-core -p fresher-engine -p fresher-app`, the bindings test, `npm run lint:rust`,
`npm run lint:ts`, `npm run test:ui` (nothing on screen changes; every UI test passes as it is).

Commit: `feat(engine): the findings of the history, read when History opens`
