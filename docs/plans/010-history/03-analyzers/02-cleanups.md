# 010/03/02 — What each cleanup removed, by category

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-15 · **Modules:** engine

Design: [`readme.md`](./readme.md), sections 3 and 7. "Came back" needs each cleanup on its own, with its time and what
it removed of each category. `cleaned_since` already sums the same items for a span; this step gives the same items one
cleanup at a time, with the same rules, and shares them. Nothing calls it before step 03.

## Files and interfaces

- `crates/engine/src/cleanup/since.rs`, beside `cleaned_since`:

  ```rust
  /// Each cleanup begun at or after `since`, oldest first, with what it removed of each category: the items that went
  /// and were not put back, less what `ignored` hides now. A cleanup that removed nothing so counted is left out. The
  /// journal unreadable: none, logged once without a path.
  pub(crate) fn cleanups_since(ports: &CleanupPorts, since: Timestamp, ignored: &Ignored) -> Vec<PastCleanup>;
  ```

  `PastCleanup` is `fresher_core::history::PastCleanup` (step 01): `at` is the cleanup's `begin.at`; `categories` each
  category once, in the order of its first item, with the sum of `sizes.allocated` (saturating), as `cleaned_since`
  sums them.

- The filter "went, not put back, not hidden" is written once: `cleaned_since` and `cleanups_since` share one private
  function (for example `cleaned_items(cleanup, ignored) -> impl Iterator<Item = &JournalItem>`) over the existing
  `hidden`. `cleaned_since`'s behaviour, signature and tests do not change.
- The warning on a journal that cannot be read: one `tracing::warn!` with the error and no path, worded for this use
  ("the cleanups for the history could not be read").

## Rules

- A cleanup begun before `since` is not read (`journal.since(since)` already answers only the later ones).
- An item skipped, failed, not reached, unknown, emptied with something skipped, or put back counts nothing
  (`RecordedCleanup::cleaned`).
- An item whose category, module or path is ignored now counts nothing (`hidden`).
- A cleanup with no item left is not in the answer; one with items of two categories lists both.
- No `now` bound: the history's newest scan bounds it in the core (a cleanup after it has no scan after it).

## Tests (negative first)

In the `tests` module of `since.rs` (or `since_tests.rs` beside it if the module passes about 350 lines), with
`MemoryCleanupJournal` and the helpers its `cleaned_since` tests use.

- negative:
  `a_cleanup_begun_before_the_time_is_not_read`;
  `an_item_put_back_skipped_or_failed_counts_nothing`;
  `an_item_ignored_now_counts_nothing`;
  `a_cleanup_with_nothing_left_is_not_listed`;
  `an_unreadable_journal_lists_no_cleanup`.
- positive:
  `each_cleanup_is_listed_oldest_first_with_its_time`;
  `a_cleanup_sums_each_of_its_categories_once`;
  `what_cleaned_since_counts_the_cleanups_count_alike` (the same journal through both: the sums of `cleanups_since`
  over the span equal `cleaned_since`'s total and per-category sums).

## Checks

`cargo nextest run -p fresher-engine`, `npm run lint:rust`.

Commit: `feat(engine): what each cleanup removed, by category and time`
