# 010/03/01 — The findings, in the core

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-15 · **Modules:** core

Design: [`readme.md`](./readme.md), sections 1 to 6. Pure logic, no clock, no disk, no registry, no journal: the caller
passes the points, the cleanups as times and sums, and what may be shown. Nothing calls it before step 03, and
`History` does not change in this step (its new field and the bindings are step 03's).

## Files and interfaces

- `crates/core/src/history/mod.rs`: `HistoryRules` gets four fields, documented, and `DEFAULT` their values:

  ```rust
  pub struct HistoryRules {
      pub gap: u64,
      pub tiles: usize,
      pub listed: usize,
      /// The fewest scans in a run that keeps growing.
      pub run: usize,
      /// The least time, in seconds, from the first scan a finding measures from to the newest: a rate needs time.
      pub span: u64,
      /// The least growth a finding tells, and the least cleanup that can come back.
      pub least: ByteSize,
      /// How many findings are told.
      pub findings: usize,
  }
  impl HistoryRules {
      /// 14 days, 12 tiles, 8 lines; a finding over 3 scans and 3 days, from 100 MB, at most 6.
      pub const DEFAULT: Self = Self {
          gap: 14 * 86_400, tiles: 12, listed: 8,
          run: 3, span: 3 * 86_400, least: ByteSize::new(100_000_000), findings: 6,
      };
  }
  ```

  Export `findings`, `PastCleanup`, `Finding`, `FindingSubject`, `Pattern` from `history`.

- `crates/core/src/history/view.rs`: the view types, with the derives of the file (`Clone, Debug, PartialEq, Eq,
  Serialize, TS`):

  ```rust
  /// A pattern History reads in the scans: what, how much and how fast. It never acts.
  #[serde(rename_all = "camelCase")]
  pub struct Finding {
      pub subject: FindingSubject,
      pub pattern: Pattern,
      /// How much it grew, from the first scan of the measure to the newest.
      pub by: ByteSize,
      /// The first scan of the measure.
      pub since: Timestamp,
      /// How many scans the measure spans, both ends counted.
      pub scans: u32,
      /// `by` over the days from `since` to the newest scan, rounded down.
      pub per_day: ByteSize,
  }

  /// What a finding is about.
  #[serde(tag = "kind", rename_all = "kebab-case", rename_all_fields = "camelCase")]
  pub enum FindingSubject {
      Category { category: CategoryId, icon: CategoryIcon, danger: DangerLevel },
      /// Its display name at the newest scan.
      App { name: String },
      /// The home's top-level folder, by its own single name.
      Folder { name: String },
  }

  /// Which pattern was found.
  #[serde(tag = "kind", rename_all = "kebab-case", rename_all_fields = "camelCase")]
  pub enum Pattern {
      /// It grew at every scan of the run.
      KeepsGrowing,
      /// It grew again after the user cleaned it with Fresher: `cleaned` bytes, the newest cleanup at `cleaned_at`.
      CameBack { cleaned: ByteSize, cleaned_at: Timestamp },
  }
  ```

  `crates/core/src/diagnostics.rs` uses the same `serde` attributes for a tagged enum: follow it.

- `crates/core/src/history/findings.rs` (new) and `findings_tests.rs` (`#[cfg(test)] #[path = "findings_tests.rs"]`):

  ```rust
  /// What one cleanup removed, by category: the engine's sum of the items that went and were not put back, less what
  /// is hidden now. Never a path.
  #[derive(Clone, Debug, PartialEq, Eq)]
  pub struct PastCleanup {
      /// When the cleanup began.
      pub at: Timestamp,
      /// Each category's id and the bytes removed of it; a category at most once.
      pub categories: Vec<(String, ByteSize)>,
  }

  /// What keeps growing and what came back after a cleanup, read from `past` (oldest first, as the file orders them)
  /// and `cleanups` (oldest first). `shown` as for the timeline; `folder_shown(name)` is false for a top-level folder
  /// hidden now. At most `rules.findings`, the largest growth first.
  pub fn findings(
      past: &[PastPoint],
      cleanups: &[PastCleanup],
      rules: &HistoryRules,
      shown: impl Fn(&str) -> Option<ShownCategory>,
      folder_shown: impl Fn(&str) -> bool,
  ) -> Vec<Finding>;
  ```

- `crates/core/src/growth/rules.rs`: the predicates stay as they are. If a field of `Known` or of a `PastApp` is
  needed outside `growth`, read it through what the predicates already answer; widen a visibility only to
  `pub(crate)`.

## Rules

- **The subjects** are those of the newest point `n = past.len() - 1`: its categories and empty categories for which
  `shown` answers, its apps, its folders for which `folder_shown` answers true. Fewer than two points: no finding.
- **A value**: a category's `whole` (an empty entry a complete zero), an app's `data`, a folder's `size`, read through
  `comparable_category`, `comparable_app` and `comparable_folder` (each called with an empty `between` for one step).
- **A step** `i - 1 → i` holds when the predicate answers, `past[i].at > past[i - 1].at`, and the value at `i` is
  strictly larger than at `i - 1`.
- **Keeps growing**: `k` is the smallest index such that every step from `k` to `n` holds. Told when `n - k + 1 >=
  rules.run`, `past[n].at - past[k].at >= rules.span` and `Moved::of(value[k], value[n], rules.least)` is `Grew`.
  `since = past[k].at`, `scans = n - k + 1`.
- **Came back**, for a category of `n` that `shown` answers for:
  - the newest cleanup listing the category (any bytes) gives the time `t`; none: nothing;
  - `b` is the first index with `past[b].at > t`; none or `b >= n`: nothing;
  - `cleaned` is the sum of the category over every cleanup with `at` after `past[b - 1].at` (any time when `b == 0`)
    and before `past[b].at`; `cleaned_at` is the newest of their times; `cleaned < rules.least`: nothing;
  - told when `comparable_category(id, &past[n], &past[b], &past[b + 1..n])` answers, every `past[i].at` from `b + 1`
    to `n` is later than `past[i - 1].at`, `past[n].at - past[b].at >= rules.span`, and `Moved::of(whole[b], whole[n],
    rules.least)` is `Grew`. `since = past[b].at`, `scans = n - b + 1`.
- **The rate**: `per_day = by * 86_400 / (past[n].at - since)` in `u128`, rounded down, saturating into `ByteSize`.
- **One finding per subject**: a category told as `CameBack` is not told as `KeepsGrowing`.
- **The order**: `by` descending, then the subject's key (a category's id as text, else the name) ascending, then
  category, app, folder; truncated to `rules.findings`.
- The subjects' names are the point's own; the function reads no `macos` and no `volume`.

## Tests (negative first)

`crates/core/src/history/findings_tests.rs`, with the helpers of `history/test_scans.rs` and `growth/test_points.rs`
(extend them there, for example a folder or an app at a given age and size; do not copy them).

- negative:
  `no_scan_or_one_scan_finds_nothing`;
  `two_growing_scans_are_not_a_trend`;
  `a_step_that_stayed_the_same_ends_the_run`;
  `a_step_that_shrank_ends_the_run`;
  `a_run_over_less_than_three_days_is_not_told`;
  `a_run_that_grew_under_the_least_is_not_told`;
  `a_run_that_does_not_reach_the_newest_scan_is_not_told`;
  `a_partial_value_ends_the_run`;
  `a_category_of_another_revision_ends_the_run`;
  `another_number_of_what_is_ignored_ends_the_run`;
  `a_scan_dated_before_the_one_before_ends_the_run`;
  `an_older_point_ends_a_category_run`;
  `an_app_not_installed_in_both_ends_the_run`;
  `a_category_not_shown_now_is_never_found`;
  `a_folder_hidden_now_or_named_library_is_never_found`;
  `nothing_came_back_without_a_cleanup_of_the_category`;
  `a_cleanup_under_the_least_finds_nothing_came_back`;
  `a_cleanup_after_the_newest_scan_finds_nothing_came_back`;
  `a_cleanup_with_one_scan_after_it_finds_nothing_came_back`;
  `a_category_that_did_not_grow_since_the_scan_after_the_cleanup_did_not_come_back`;
  `a_category_missing_from_a_scan_after_the_cleanup_did_not_come_back`;
  `came_back_over_less_than_three_days_is_not_told`.
- positive:
  `a_folder_that_grew_at_each_of_three_scans_keeps_growing`;
  `the_run_is_the_newest_one_and_counts_its_scans`;
  `an_apps_data_that_grew_at_each_scan_keeps_growing_with_its_newest_name`;
  `a_category_empty_then_growing_keeps_growing`;
  `a_gap_of_weeks_does_not_end_a_run`;
  `a_macos_update_does_not_end_a_run`;
  `an_older_point_does_not_end_a_folder_run`;
  `the_rate_is_the_growth_over_the_days_of_the_measure`;
  `a_category_grown_again_after_a_cleanup_came_back_with_what_was_cleaned_and_when`;
  `the_cleanups_between_the_scan_before_and_the_base_are_summed`;
  `came_back_wins_over_keeps_growing_for_one_category`;
  `the_largest_growth_comes_first_and_at_most_six_are_told`;
  `exactly_the_least_and_exactly_three_days_are_told`.

The existing tests of the timeline and the comparison pass unchanged (they use `HistoryRules::DEFAULT` or a struct
update from it).

## Checks

`cargo nextest run -p fresher-core`, `npm run lint:rust`.

Commit: `feat(core): what keeps growing and what came back after a cleanup, read from the scans`
