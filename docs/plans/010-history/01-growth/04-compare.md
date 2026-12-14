# 010/01/04 — The past points and the comparison

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** core, store, engine, testing

Design: [`../00-design.md`](../00-design.md), sections 3, 4 and 5. The engine cannot read the history today: the port
`ScanPoints` only appends. This step lets the core read it, and compares two points in pure functions. Nothing calls
the comparison before step 06.

## Files and interfaces

- `crates/core/src/point.rs`, or `crates/core/src/past.rs` when the file gets long: a point read back. Its ids are
  texts, because the core's `CategoryId` is made of the registry's static strings:

  ```rust
  pub struct PastPoint {
      pub at: Timestamp,
      pub macos: Option<SystemVersion>,
      pub categories: Vec<PastCategory>,
      pub empty: Vec<PastEmpty>,
      pub apps: Vec<PastApp>,
      pub folders: Vec<PastFolder>,
  }
  pub struct PastCategory {
      pub id: String, pub revision: u32, pub size: PointSize, pub whole: Option<PointSize>, pub without: Option<u32>,
  }
  pub struct PastEmpty { pub id: String, pub revision: u32 }
  pub struct PastApp {
      pub id: String, pub installed: bool, pub size: PointSize, pub data: Option<PointSize>, pub without: Option<u32>,
      pub names: Option<u32>,
  }
  pub struct PastFolder { pub name: String, pub size: PointSize, pub without: Option<u32> }

  pub trait ScanPoints: Send + Sync {
      fn append(&self, point: &ScanPoint) -> Result<(), PointsError>;
      /// The points kept, oldest first; none when there is no history yet. Read only at the end of a scan the user
      /// started, or for a screen the user opened.
      fn past(&self) -> Result<Vec<PastPoint>, PointsError>;
  }
  ```

- `crates/store/src/points/mod.rs`: `past` over the existing `read`; a skipped line is left out.
- The other ports: `bench::NoPoints` answers none; `RecordingPoints` (`crates/engine/src/testing.rs`) gets
  `with_past(Vec<PastPoint>)` and `failing_past(PointsError)`, and counts the reads.
- `crates/core/src/growth.rs` (new, pure, no clock, no disk):

  ```rust
  pub struct GrowthRules {
      /// The smallest growth told.
      pub min: ByteSize,
      /// The youngest and the oldest a reference may be, in seconds before the scan.
      pub youngest: u64,
      pub oldest: u64,
      /// How many lines the card lists.
      pub listed: usize,
  }
  impl GrowthRules {
      pub const DEFAULT: Self; // 100_000_000 bytes; 20 * 3_600; 730 * 86_400; 5
      /// The point a scan made at `now` compares with, the newest by the file's order whose age is in the limits, and
      /// the points after it in the file.
      pub fn reference<'a>(&self, now: Timestamp, past: &'a [PastPoint]) -> Option<(&'a PastPoint, &'a [PastPoint])>;
  }

  pub struct Grew {
      pub since: Timestamp,
      /// The scan's version when the reference has another one; `None` when either is unknown.
      pub macos: Option<SystemVersion>,
      pub apps: Vec<GrownApp>,                   // largest growth first, then by name
      pub folders: Vec<GrownFolder>,             // the same
      pub categories: Vec<(CategoryId, ByteSize)>, // in the point's order
  }
  pub struct GrownApp { pub id: BundleId, pub name: String, pub by: ByteSize }
  pub struct GrownFolder { pub name: String, pub by: ByteSize }

  /// What grew from `then` to `now` by at least `rules.min`. `between` are the points after `then`; `by_status` says
  /// which categories are never compared.
  pub fn compare(
      now: &ScanPoint, then: &PastPoint, between: &[PastPoint], rules: &GrowthRules,
      by_status: impl Fn(CategoryId) -> bool,
  ) -> Grew;
  ```

## Rules

- **The reference**: walk `past` from the end; skip a point with `at > now`, younger than `youngest` or older than
  `oldest`; take the first left. Exactly 20 hours and exactly 730 days are inside.
- **A category** is compared when: `by_status` is false; `then` lists it, or has it in `empty` (then both its sizes are
  zero and its `without` is `None`); the revisions are equal; `then.whole` is there; no size of the four is partial;
  the two `without` are equal. `by = min(now.whole - then.whole, now.size - then.size)`, each difference at least 0.
- **An app** is compared when: both points list it (`BundleId` equality, so the case of the id does not matter; an id
  the core refuses matches nothing); it is installed in both; the two `without` are equal; `then.data` is there;
  `names` is there in both and equal; both `data` are complete. So an older point, which has neither, compares no app.
- **A folder** is compared when: both points list its name, its sizes are complete, the two `without` are equal, and
  the name is not `Library`, not `Applications` and does not start with a dot. An older point has no `without`, so a
  folder with something ignored inside it now is not compared with it.
- **Unbroken**, for all three: the entry is also in every point of `between`, with the same `without` as now (a category
  in `categories` or in `empty`, which has none). So a scan made while the thing was ignored breaks its history. The
  sizes of `between` play no part.
- Nothing is told under `min`; exactly `min` is told. A shrinkage is nothing.
- The app's and the folder's name are the ones of `now`.
- `PointOutcome` plays no part.

## Tests (negative first)

`crates/core/src/growth.rs`, one behaviour each; helpers build a `ScanPoint` and a `PastPoint` from a few numbers.

- the reference, negative: `no_history_has_no_reference`; `a_point_of_ten_minutes_ago_is_no_reference`;
  `a_point_from_the_future_is_passed_over`; `a_point_dated_decades_ago_is_passed_over`.
  Positive: `the_newest_old_enough_point_is_taken_in_the_files_order`; `twenty_hours_exactly_is_old_enough`;
  `two_scans_ten_minutes_apart_have_the_same_reference`.
- categories, negative: `an_app_closed_since_then_grows_nothing` (`size` up, `whole` equal);
  `a_cache_of_an_open_app_grows_nothing_on_the_tile` (`whole` up, `size` equal); `another_revision_is_not_compared`;
  `a_category_by_status_is_not_compared`; `a_category_unknown_then_is_not_compared`;
  `an_older_point_without_a_whole_is_not_compared`; `a_partial_size_on_either_side_is_not_compared` (the four);
  `another_number_of_what_is_ignored_is_not_compared`; `an_empty_category_of_another_revision_is_not_compared`;
  `a_growth_under_the_threshold_is_not_told`; `what_shrank_is_not_told`.
  Positive: `the_smaller_of_the_two_growths_is_told`; `a_category_that_was_empty_then_is_told`;
  `the_threshold_itself_is_told`.
- apps, negative: `an_app_not_in_both_points_is_not_compared`; `an_app_installed_since_then_is_not_compared`;
  `an_app_of_an_older_point_is_not_compared`; `an_app_whose_folders_have_other_names_is_not_compared`;
  `partial_data_is_not_compared`;
  `an_ignored_path_restored_inside_an_app_grows_nothing`.
  Positive: `an_apps_data_that_grew_is_told_with_its_name_now`; `an_id_in_another_case_is_the_same_app`.
- folders, negative: `library_applications_and_hidden_folders_are_never_told`; `a_folder_partial_then_is_not_compared`;
  `a_new_folder_is_not_told`; `an_older_folder_is_not_compared_when_something_in_it_is_ignored_now`. Positive: `a_folder_that_grew_is_told`; `the_largest_growth_comes_first`.
- unbroken, negative: `a_category_ignored_in_a_scan_between_is_not_compared`;
  `a_folder_with_another_number_in_a_scan_between_is_not_compared`. Positive:
  `an_entry_in_every_scan_between_is_compared_with_the_reference`.
- macOS: negative `an_unknown_version_names_no_update`; positive `another_version_is_named`.
- store: negative `the_past_of_a_newer_file_is_an_error_and_the_file_is_untouched`; `no_file_has_no_past`; positive
  `past_gives_every_field_of_a_point_oldest_first`; `a_line_of_the_older_form_is_a_past_point_without_the_new_fields`.

## Checks

`cargo nextest run -p fresher-core -p fresher-store -p fresher-engine`, `cargo nextest run -p fresher-e2e --test points`,
`npm run lint:rust`, the bindings' test (no change).

Commit: `feat(core): compare a scan with an earlier point`
