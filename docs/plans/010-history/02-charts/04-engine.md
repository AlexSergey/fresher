# 010/02/04 — The history in the engine, read when asked

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-15 · **Modules:** engine

Design: [`readme.md`](./readme.md), sections 5 and 7. The engine reads the points (and, for a comparison, the journal)
only when the interface asks, and gives the core what it knows now: the registry and the ignore lists.

## Files and interfaces

- `crates/engine/src/history.rs` (new), and two methods on `Engine` (`crates/engine/src/engine.rs`), next to
  `cleanups`:

  ```rust
  /// Every scan kept, the used space and the categories over time, and the pair to compare first. Reads the points
  /// file now: called only when the user opens History's tab Disk over time, never at start. A history that cannot
  /// be read answers its problem, logged without a path.
  pub fn history(&self) -> History;

  /// The two scans of `pair` compared, with what the user cleaned between them. Reads the points file and the journal
  /// now. `None` when a scan of the pair is no longer kept, or both are the same.
  pub fn compare_scans(&self, pair: ScanPair) -> Option<ScanComparison>;
  ```

- `history.rs` holds the two functions over `&Shared`: read `shared.ports.points.past()`; build the `shown` closure from
  the registry (`category(id)` gives the descriptor: `id()`, `icon()`, `danger()`, `by_status()`) and the ignore lists
  **now** (the settings' `ignored(&registry)`: `hides_category`, and the hidden modules); `folder_shown` from the
  home (`shared.home()`) and the ignored paths now (a folder whose path is at or below an ignored path is hidden; no
  home known: every folder hidden); call `history::timeline` / `history::resolve` and `history::comparison`.
- `cleaned`: `cleanup::cleaned_since(ports, from.at, to.at, &ignored_now).total`; no cleanup ports (a build without
  them): zero.
- `PointsError::NewerVersion` gives `HistoryProblem::Newer`; any other error `Unreadable`, logged once with
  `tracing::warn!` and no path.
- Neither function takes the results' lock while reading a file, and neither is refused while a scan or a cleanup runs.

## Rules

- **Nothing reads the history but these two methods** and part 01's `at_end`. Not `Engine::new`, not `overview`, not a
  setting's change, not an event.
- What is hidden is decided with the lists at the moment of the call. `by_status` categories are never `shown`.
- The rules' values are `HistoryRules::DEFAULT` and `GrowthRules::DEFAULT`.
- Measure by hand in release, like part 01: `history()` on a full 1 MiB file and `compare_scans` with a 4 MiB journal,
  the quickest of ten in each of three runs; the limit is 100 ms each. Write the numbers into the report (step 09 puts
  them in the conclusions). Do not commit the measuring code unless it is a `#[ignore]`d test like part 01's.

## Tests (negative first)

`crates/engine/src/history_tests.rs`, with `RecordingPoints::with_past` / `failing_past` and the journal fakes part 01's
`cleaned_since` tests use.

- negative:
  `nothing_reads_the_history_until_it_is_asked` (an engine made, its overview, settings and modules asked: no read);
  `a_history_of_a_newer_version_is_a_problem_with_no_scan`;
  `an_unreadable_history_is_a_problem_with_no_scan`;
  `a_category_ignored_now_is_in_neither_the_tiles_nor_the_comparison`;
  `a_category_of_a_module_ignored_now_is_not_shown`;
  `a_folder_ignored_now_is_not_compared`;
  `a_category_counted_by_status_has_no_tile_and_is_not_compared`;
  `a_pair_no_longer_kept_answers_none`;
  `what_was_cleaned_before_or_after_the_two_scans_is_not_counted`;
  `what_was_put_back_is_not_counted_as_cleaned`.
- positive:
  `the_history_lists_every_kept_scan_with_its_used_space`;
  `two_scans_are_compared_with_what_was_cleaned_between_them`;
  `the_history_is_read_anew_at_each_ask` (two calls, two reads);
  `the_history_is_read_while_a_scan_runs`.

## Checks

`cargo nextest run -p fresher-engine`, `npm run lint:rust`.

Commit: `feat(engine): the history of scans and two scans compared, read when asked`
