# 010/01/06 — The growth of a scan, in the overview

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** core, engine, app/tauri, app/ui, e2e

Design: [`../00-design.md`](../00-design.md), sections 6 to 9. The parts exist: `point::of_scan` gives `BuiltPoint`
(the point, and each app's data folders), `ScanPoints::past` the history, `growth::compare` the comparison,
`cleaned_since` the cleaned sums. This step joins them at a scan's end and gives them to the interface. Nothing is
drawn yet.

## Files and interfaces

- `crates/core/src/growth.rs`, the IPC types (camelCase, `ts-rs`, listed in `app/tauri/tests/bindings.rs`):

  ```rust
  pub struct Growth {
      pub since: Timestamp,
      /// macOS's version now, `27.2`, when the earlier scan ran on another one.
      pub macos: Option<String>,
      /// The apps and folders that grew the most, at most five.
      pub largest: Vec<GrownItem>,
      /// How many more grew.
      pub more: u32,
      /// The categories that grew, or of which the user cleaned something, in the registry's order.
      pub categories: Vec<CategoryGrowth>,
      /// What the user cleaned with Fresher since then, put back items left out.
      pub cleaned: ByteSize,
  }
  pub struct GrownItem { pub kind: GrownKind, pub name: String, pub by: ByteSize }
  pub enum GrownKind { App, Folder }                  // "app" | "folder"
  pub struct CategoryGrowth { pub category: CategoryId, pub by: ByteSize, pub cleaned: ByteSize }
  pub struct GrownSince { pub by: ByteSize, pub since: Timestamp }
  ```

- `crates/core/src/command.rs`: `Overview.growth: Option<Growth>`, last, documented.
- `crates/core/src/apps/view.rs`: `AppSummary.grew: Option<GrownSince>`: "How much its data grew, and since when;
  `None` when that is not known or too little to tell."
- `crates/engine/src/growth.rs` (new):

  ```rust
  /// The growth of the last scan, kept in memory with its result.
  pub(crate) struct KeptGrowth { /* Grew, each app's data folders, each folder's path, the cleaned sums */ }

  /// Compares the point of the scan that just ended with the history; `None` without a reference.
  pub(crate) fn at_end(shared: &Shared, built: &BuiltPoint) -> Option<KeptGrowth>;

  impl KeptGrowth {
      pub(crate) fn since(&self) -> Timestamp;
      pub(crate) fn set_cleaned(&mut self, cleaned: CleanedSums);
      /// Drops what is about `categories`, or whose place holds or lies in one of `paths`.
      pub(crate) fn forget(&mut self, paths: &[PathBuf], categories: &BTreeSet<CategoryId>);
      /// `None` when nothing grew and nothing was cleaned.
      pub(crate) fn view(&self, order: impl Iterator<Item = CategoryId>) -> Option<Growth>;
      pub(crate) fn of_app(&self, id: &BundleId) -> Option<GrownSince>;
  }
  ```

- `crates/engine/src/results.rs`: `growth: Option<KeptGrowth>` (in `Debug` as a flag), `keep_growth`, `growth`.
- `crates/engine/src/session.rs`: in `run`, after the point is built and **before** `output.end(outcome)`:
  `keep_growth(point.as_ref().and_then(|built| growth::at_end(shared, built)))`. The append stays after `end`.
- `crates/engine/src/cleanup/operation.rs`, `cleanup/history.rs`, `apps/mod.rs`, `apps/list.rs`, `engine.rs`: below.
- The interface: regenerate the bindings (`UPDATE_BINDINGS=1 cargo nextest run -p fresher-app --test bindings`); give
  `growth: null` to every `Overview` and `grew: null` to every `AppSummary` of the test data, stories and the e2e
  mock (`rg -l suggestionsMinSize app/ui/src app/ui/e2e`, `rg -l copyOf app/ui/src`).

## Rules

- **At the end**: `past()`, `GrowthRules::DEFAULT.reference(point.at, ..)`, `compare` with the points after the
  reference as `between` and the registry's `by_status`, then `cleaned_since(reference.at, point.at)` when the engine has
  cleanup ports. `past()` failing is one `warn` line with the error's text (it holds no path) and no growth. The scan's
  outcome, its events and their order never change. No results' lock is held while a file is read.
- **No reference: the journal is not read.** No point built (a stopped scan, narrower roots): the history is not read.
- **A new scan** (`Results::begin`) clears the growth.
- **A cleanup's end** (`Run::end`), before the removed findings leave the results:
  - touched paths: every path of an item whose outcome is not `Skipped` and not `NotReached`;
  - touched categories: those of the removed findings, and of every current finding at, above or below a touched path;
  - `forget(paths, categories)`; then `cleaned_since` again, after the journal's `end`, kept before
    `CleanupFinished` is published.
- **After `put_back`**: `cleaned_since` again when at least one item came back.
- **`set_ignored`**: the findings the new lists hide and the old ones did not, with the ignored paths that are new:
  `forget` their paths and categories, and every category now hidden. The cleaned sums leave out the ignored on the
  next reading; a category now hidden is left out of `view` at once. A restore brings nothing back.
- **`view`**: the apps and folders together, largest growth first, then by name; the first five are `largest`, the
  number of the others is `more`. `categories` joins the growth and the cleaned sums of the registry's categories; one
  with both zero is left out. `cleaned` is the total.
- **An Apps row**: `grew` is `of_app` of its bundle id, for the copy macOS opens and for an app listed once; another
  copy has `None`. The app's page (`get_app`) carries the same.
- `get_overview` reads no file.

## Tests (negative first), `crates/engine/src/growth_tests.rs`

Over `Fixture` with `RecordingPoints::with_past`, the clock and the home of `point_tests.rs` (sizes over 100 MB).

- negative:
  - `a_history_that_cannot_be_read_gives_no_growth_and_the_same_events` (`NewerVersion`, `Unreadable`);
  - `without_a_reference_the_journal_is_not_read`; `a_stopped_scan_reads_no_history`;
    `a_scan_of_narrower_roots_reads_no_history`;
  - `an_unchanged_home_has_no_growth`; `a_new_scan_clears_the_growth_at_its_start`;
  - `an_app_closed_since_the_reference_has_no_growth`; `a_category_restored_since_the_reference_has_no_growth`;
    `an_access_given_since_the_reference_has_no_growth`;
  - `a_cleanup_drops_the_growth_of_what_it_touched_and_keeps_the_rest`;
    `ignoring_a_path_drops_the_growth_of_the_folder_that_holds_it`; `restoring_it_does_not_bring_it_back`;
  - `another_copy_of_an_app_has_no_growth`; `a_serialized_growth_holds_no_path`.
- positive:
  - `an_app_a_folder_and_a_category_that_grew_are_in_the_first_overview_after_the_scan`;
  - `the_point_is_compared_before_it_is_appended` (the reads happen before the append);
  - `past_five_the_rest_are_counted`; `the_macos_update_in_between_is_named`;
  - `a_cleanup_since_the_reference_is_summed_by_category`; `a_cleanup_after_the_scan_adds_to_the_sums`;
    `a_put_back_takes_its_item_out_of_the_sums`; `nothing_grown_and_something_cleaned_is_told`;
  - `an_apps_row_says_how_much_its_data_grew_and_since_when`.

`crates/e2e/tests/storage_budget.rs`: `the_history_of_a_full_file_is_read_within_its_budget`, ignored, by hand in
release: `past()` on a `points.jsonl` of 1 MiB and `since()` on a journal of 4 MiB, together at most 100 ms.

## Checks

`cargo nextest run -p fresher-core -p fresher-engine`, `cargo nextest run -p fresher-app --test bindings`,
`cargo nextest run -p fresher-e2e --test points --test cleanup`, `npm run lint`, `npm run test:ui`; the budget test once
by hand, its number into the plan's conclusions.

Commit: `feat(engine): the overview says what grew and what was cleaned since an earlier scan`
