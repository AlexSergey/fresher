# 010/01/05 — What the user cleaned since a moment

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** core, store, engine, testing, e2e

Design: [`../00-design.md`](../00-design.md), section 6. The cleanup journal knows every item Fresher removed. This step
sums them by category from a moment on. Nothing calls it before step 06.

## Files and interfaces

- `crates/core/src/cleanup/journal.rs`, the port `CleanupJournal`:

  ```rust
  /// Every cleanup begun at or after `at`, with all its records, oldest first.
  fn since(&self, at: Timestamp) -> Result<Vec<RecordedCleanup>, JournalError>;
  ```

  and on `RecordedCleanup`:

  ```rust
  /// Whether item `index` left its place for good as far as the journal knows: it was moved, deleted, removed by its
  /// tool, or emptied with nothing kept, and was not put back.
  pub fn cleaned(&self, index: u32) -> bool;
  ```

- `crates/store/src/journal/`: one pass over the generations, as `cleanups` reads them, keeping only the cleanups that
  began at or after `at`. `MemoryCleanupJournal` (`crates/testing/src/cleanup_fakes.rs`) and `FullDisk`
  (`crates/e2e/tests/cleaning/mod.rs`) implement it.
- `crates/engine/src/cleanup/since.rs` (new):

  ```rust
  /// What the user cleaned: in all, and by category id.
  #[derive(Clone, Debug, Default, PartialEq, Eq)]
  pub(crate) struct CleanedSums { pub(crate) total: ByteSize, pub(crate) categories: BTreeMap<String, ByteSize> }

  /// The items cleaned from `since` to `now`, less what `ignored` hides. A journal that cannot be read gives nothing
  /// (logged without a path).
  pub(crate) fn cleaned_since(ports: &CleanupPorts, since: Timestamp, now: Timestamp, ignored: &Ignored) -> CleanedSums;
  ```

  `crates/engine/src/results.rs` already has a `Cleaned` (a path that went), so this one is
  `CleanedSums`.

## Rules

- `cleaned` by the recorded outcome: `Moved`, `Deleted`, `ToolDone`, `Emptied { skipped: 0, .. }` are true. `Emptied` with
  something skipped, `Skipped`, `Failed` (a partly done item too), `NotReached` and `Unknown` are false. Any
  `PutBackOutcome::PutBack` for the index makes it false.
- A size is the item's `sizes.allocated` in the `begin` record. Sums saturate.
- A cleanup that began after `now` (a clock that jumped) is left out.
- Left out of the total and of the categories alike: an item whose category is in `Ignored::categories`, whose module
  (the id before the first dot) is in `Ignored::hidden_modules`, or whose path is at or below one of `Ignored::paths`.
- The core's own categories (`core.own-file`, `core.uninstall-keep-data`, `core.uninstall-everything`) count like any.
- Whether an item still waits in the Trash is not asked: no item is looked up on the disk.

## Tests (negative first)

- core, `journal.rs`: negative `a_folder_emptied_in_part_did_not_go`; `an_unknown_or_failed_item_did_not_go`;
  `an_item_put_back_did_not_go`; `a_put_back_that_was_refused_changes_nothing`. Positive
  `a_moved_a_deleted_a_tools_and_an_emptied_item_went`.
- store, `journal/tests.rs`: negative `a_cleanup_begun_before_the_moment_is_not_given`;
  `a_journal_without_a_file_gives_none`. Positive `the_moment_itself_is_given`;
  `the_previous_generation_is_read_too`; `an_interrupted_cleanup_is_given_with_the_items_it_recorded`.
- engine, `cleanup/since.rs`: negative `a_journal_that_cannot_be_read_gives_nothing`;
  `a_cleanup_dated_after_now_is_not_counted`; `an_ignored_category_module_or_path_is_not_counted`;
  `an_item_put_back_is_not_counted`. Positive `two_cleanups_add_up_by_category`;
  `an_uninstall_counts_in_the_total`.

## Checks

`cargo nextest run -p fresher-core -p fresher-store -p fresher-testing -p fresher-engine`,
`cargo nextest run -p fresher-e2e --test cleanup`, `npm run lint:rust`.

Commit: `feat(engine): sum what the user cleaned since a moment`
