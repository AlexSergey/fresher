# 010/02/03 — The timeline and the comparison, in the core

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-15 · **Modules:** core

Design: [`readme.md`](./readme.md), sections 4, 5, 6 and 8. Pure logic, no clock, no disk, no registry: the caller
says which categories may be shown. It builds what the History tab shows and what a comparison of two scans says.
Nothing calls it before step 04.

## Files and interfaces

- `crates/core/src/history.rs` (new; split into `history/` with `timeline.rs`, `compare.rs`, `view.rs` past about 350
  lines), exported as `fresher_core::history`. The view types derive `Clone, Debug, PartialEq, Eq, Serialize, TS` with
  `#[serde(rename_all = "camelCase")]`, enums `kebab-case`, as `growth.rs` does:

  ```rust
  /// When the timeline joins two scans, and how much it lists.
  #[derive(Clone, Copy, Debug, PartialEq, Eq)]
  pub struct HistoryRules {
      /// Two comparable scans further apart than this, in seconds, are joined by a dashed line.
      pub gap: u64,
      /// How many categories get a tile.
      pub tiles: usize,
      /// How many lines each list of a comparison holds.
      pub listed: usize,
  }
  impl HistoryRules {
      /// 14 days, 12 tiles, 8 lines.
      pub const DEFAULT: Self = Self { gap: 14 * 86_400, tiles: 12, listed: 8 };
  }

  /// What the caller knows of a category now: `None` from `shown` when it is not to be shown (unknown to the
  /// registry, hidden by the ignore lists now, or `by_status`).
  #[derive(Clone, Copy, Debug, PartialEq, Eq)]
  pub struct ShownCategory { pub id: CategoryId, pub icon: CategoryIcon, pub danger: DangerLevel }

  /// The answer of `get_history`.
  pub struct History {
      pub problem: Option<HistoryProblem>,
      /// Every scan kept, oldest first.
      pub scans: Vec<HistoryScan>,
      /// The used space of the disk at each scan, in the order of `scans`.
      pub used: Vec<SeriesValue>,
      /// The capacity of the newest scan with a volume.
      pub capacity: Option<ByteSize>,
      /// At most `tiles`, the largest at its newest value first, then by id.
      pub categories: Vec<CategorySeries>,
      /// The pair the comparison starts with; `None` with fewer than two scans.
      pub pair: Option<ScanPair>,
  }
  pub enum HistoryProblem { Newer, Unreadable }
  pub struct HistoryScan { pub at: Timestamp, pub partial: bool, pub macos: Option<String> }
  pub struct SeriesValue { pub bytes: Option<ByteSize>, pub partial: bool, pub link: Link }
  pub enum Link { None, Joined, Gap }
  pub struct CategorySeries {
      pub category: CategoryId, pub icon: CategoryIcon, pub danger: DangerLevel,
      pub values: Vec<SeriesValue>, pub latest: ByteSize, pub change: Option<SeriesChange>,
  }
  pub struct SeriesChange { pub direction: Direction, pub by: ByteSize, pub since: Timestamp }

  /// Two scans by their times; also the input of `compare_scans`.
  #[derive(.., Deserialize)] #[serde(deny_unknown_fields)]
  pub struct ScanPair { pub from: Timestamp, pub to: Timestamp }

  /// The answer of `compare_scans`.
  pub struct ScanComparison {
      pub from: Timestamp, pub to: Timestamp,
      pub disk: Option<DiskChange>,
      pub places: Vec<PlaceChange>, pub more_places: u32,
      pub categories: Vec<CategoryChange>, pub more_categories: u32,
      /// What the user cleaned with Fresher between the two scans.
      pub cleaned: ByteSize,
      /// The smallest move told: "Nothing … changed by {min} or more".
      pub min: ByteSize,
      /// The version of `to` when `from` ran another one, both known.
      pub macos: Option<String>,
      pub notes: Vec<ComparisonNote>,
  }
  pub struct DiskChange { pub from: ByteSize, pub to: ByteSize, pub moved: Option<Moved> }
  pub struct PlaceChange { pub kind: GrownKind, pub name: String, pub moved: Moved }
  pub struct CategoryChange { pub category: CategoryId, pub icon: CategoryIcon, pub moved: Moved }
  pub enum ComparisonNote { OlderScan, PartialScan, OtherDisk }

  impl History {
      /// A history that could not be read: the problem, nothing else.
      pub fn failed(problem: HistoryProblem) -> Self;
  }

  /// The timeline of `past` (oldest first, as the file orders them).
  pub fn timeline(
      past: &[PastPoint], rules: &HistoryRules, growth: &GrowthRules,
      shown: impl Fn(&str) -> Option<ShownCategory>,
  ) -> History;

  /// The indexes of the two scans `pair` names, older first: each time names the last point with it. `None` when a
  /// time is not in `past`, or both name the same point.
  pub fn resolve(past: &[PastPoint], pair: ScanPair) -> Option<(usize, usize)>;

  /// The comparison of `past[from]` and `past[to]` (`from < to`), the points between them breaking what they break.
  /// `shown` as above; `folder_shown(name)` is false for a top-level folder hidden now; `cleaned` is the caller's sum
  /// of the journal between the two.
  pub fn comparison(
      past: &[PastPoint], from: usize, to: usize, rules: &HistoryRules, growth: &GrowthRules,
      shown: impl Fn(&str) -> Option<ShownCategory>, folder_shown: impl Fn(&str) -> bool, cleaned: ByteSize,
  ) -> Option<ScanComparison>;
  ```

  `Direction`, `Moved` and `GrownKind` are those of `growth`. `by_status` is not a separate argument: `shown` answers
  `None` for such a category; `comparison` passes `|id| shown(id).is_none()` to `growth::change`.

## Rules

- **Scans**: one per point, in the file's order. `partial` is `outcome == Partial`. `macos` is the point's version as
  text when it differs from the version of the nearest earlier point that has one; `None` for the first known.
- **A link** is always to the point just before. `none` for the first point; when either value is `None` or partial;
  when the point's `at` is not after the one before; when the pair is not comparable. Otherwise `gap` when
  `at - before.at > rules.gap`, else `joined` (exactly 14 days is `joined`).
- **Used**: `bytes = volume.used`, `partial = false`; comparable when both have a volume and equal `capacity`.
- **A category's value** at a point: `whole` when listed and `whole` is there (its `partial` kept), zero and complete
  when in `empty`, `None` otherwise (also for a point of the older form). Comparable with the point before by
  `growth`'s `comparable_category` with an empty `between` (make it `pub(crate)`).
- **Tiles**: every id any point lists or has empty, for which `shown` answers; at least one link not `none`; `latest`
  is the newest known value; ordered by `latest` descending then id; the first `rules.tiles`.
- **A tile's change**: take the newest known value; walk back while each value's link is not `none`; the run is from
  the first of those to the newest. `Moved::between(first, newest, growth.min)`; `since` is the run's first scan's `at`.
  A run of one value has no change.
- **The pair**: `to` is the last point; `from` is `growth.reference(to.at, &past[..last])`'s point (its index), else the
  point just before. One point or none: `None`.
- **`resolve`**: for each time, the last index with that `at`; `None` when missing or equal; swapped when reversed.
- **`comparison`**: `between = &past[from + 1..to]`. `disk`: when both volumes are there with equal capacity:
  `from.used`, `to.used`, `Moved::between` with `growth.min`; else `None` and the note `OtherDisk`. Places: the apps and
  the folders of `growth::change`, the folders filtered by `folder_shown`, merged, the largest move first then by name;
  the first `rules.listed`, `more_places` the rest. Categories: the changed categories `shown` answers for, the largest
  first then by id; `rules.listed` and the rest counted. Notes in the order `OlderScan` (either point
  `is_older_form`), `PartialScan` (either partial), `OtherDisk`. `min = growth.min`. `macos` as in part 01.
- No text, no path: names are the points' own (an app's display name, a folder's single name).

## Tests (negative first)

`crates/core/src/history_tests.rs` (or `history/tests.rs`), helpers shared with step 02's.

- timeline, negative:
  `no_points_have_no_scans_and_no_pair`; `one_scan_has_no_pair`; `the_first_value_is_never_linked`;
  `two_scans_on_disks_of_other_sizes_are_not_linked`; `a_scan_without_a_volume_breaks_the_used_line`;
  `a_scan_dated_before_the_one_before_is_not_linked`;
  `a_category_missing_from_a_scan_between_breaks_its_line`; `a_category_of_another_revision_is_not_linked`;
  `a_partial_value_is_kept_partial_and_not_linked`; `a_category_by_status_or_hidden_now_has_no_tile` (`shown` None);
  `a_category_known_in_one_scan_only_has_no_tile`; `an_older_point_gives_no_category_value`;
  `a_change_under_the_threshold_is_not_told`; `an_unchanged_or_unknown_macos_gives_no_mark`.
- timeline, positive:
  `the_used_space_of_each_scan_is_listed_oldest_first`; `two_scans_more_than_fourteen_days_apart_are_a_gap`;
  `exactly_fourteen_days_is_joined`; `the_tiles_are_the_largest_categories_at_most_twelve`;
  `an_empty_category_counts_as_a_complete_zero_and_links`; `the_change_is_measured_over_the_newest_unbroken_run`;
  `a_macos_update_marks_the_first_scan_on_the_new_version`; `the_capacity_is_that_of_the_newest_scan_with_a_volume`;
  `the_default_pair_is_the_newest_and_its_reference`; `the_default_pair_falls_back_to_the_scan_just_before`.
- comparison, negative:
  `the_same_scan_twice_resolves_to_nothing`; `a_time_no_longer_kept_resolves_to_nothing`;
  `a_category_hidden_now_is_not_compared`; `a_folder_hidden_now_is_not_compared`;
  `two_disks_of_other_sizes_give_no_disk_change_and_a_note`; `a_used_space_moved_under_the_threshold_is_about_the_same`.
- comparison, positive:
  `a_reversed_pair_is_compared_older_first`; `two_scans_with_the_same_time_resolve_to_the_last`;
  `the_disk_change_has_both_values_and_its_move`; `apps_and_folders_share_one_list_the_largest_move_first`;
  `the_lists_hold_eight_lines_and_count_the_rest`; `the_notes_come_in_their_order` (older, partial, other disk);
  `the_cleaned_sum_and_the_threshold_are_passed_on`; `a_macos_update_between_is_named`.

## Checks

`cargo nextest run -p fresher-core`, `npm run lint:rust`. The bindings are step 05's.

Commit: `feat(core): the timeline of the disk and its categories, and two scans compared`
