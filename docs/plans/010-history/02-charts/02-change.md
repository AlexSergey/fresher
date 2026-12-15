# 010/02/02 — The change between any two points

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-15 · **Modules:** core

Design: [`readme.md`](./readme.md), section 3. Part 01's `growth::compare` tells what grew between a scan just made and
its reference. This step pulls its rules of "may be compared" into one predicate per kind, and adds `growth::change`:
what moved, either way, between any two past points. Nothing calls `change` before step 03.

**The rules of part 01 do not change.** Every test of `crates/core/src/growth_tests.rs` and
`crates/engine/src/growth_tests.rs` passes as it is; none is edited to pass.

## Files and interfaces

- `crates/core/src/growth.rs` (split into `growth/` with `compare.rs`, `change.rs`, `rules.rs` if it passes about 350
  lines; the module's public paths stay `fresher_core::growth::*`):

  ```rust
  /// Which way a size moved.
  #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
  #[serde(rename_all = "kebab-case")]
  pub enum Direction { Grew, Shrank }

  /// How much a size moved, and which way.
  #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
  pub struct Moved { pub direction: Direction, pub by: ByteSize }

  impl Moved {
      /// How `to` moved from `from`; `None` when either is partial or the move is under `min`. Exactly `min` is told.
      pub fn between(from: PointSize, to: PointSize, min: ByteSize) -> Option<Self>;
  }

  /// What moved between two points, by at least the rules' `min`.
  #[derive(Clone, Debug, PartialEq, Eq)]
  pub struct Changed {
      /// The largest move first, whatever its direction, then by name.
      pub apps: Vec<ChangedApp>,
      /// The same order.
      pub folders: Vec<ChangedFolder>,
      /// The largest move first, then by id.
      pub categories: Vec<ChangedCategory>,
  }
  pub struct ChangedApp { pub id: String, pub name: String, pub moved: Moved }      // the name of `to`
  pub struct ChangedFolder { pub name: String, pub moved: Moved }
  pub struct ChangedCategory { pub id: String, pub moved: Moved }

  /// What moved from `from` to `to`. `between` are the points strictly between them; `by_status` says which
  /// categories are never compared. A category is measured by `whole`, an app by `data`, a folder by `size`.
  pub fn change(
      from: &PastPoint, to: &PastPoint, between: &[PastPoint], rules: &GrowthRules,
      by_status: impl Fn(&str) -> bool,
  ) -> Changed;
  ```

- Inside the module, not public: three predicates, used by both `compare` and `change`:

  ```rust
  /// The category `id` of `to` and `from`, when the two may be compared: both know it (listed or empty), the same
  /// revision, the same `without`, both `whole` there and complete, and every point of `between` knows it with the
  /// same `without` as `to`. `by_status` is the caller's.
  fn comparable_category<'a>(id: &str, to: &'a PastPoint, from: &'a PastPoint, between: &[PastPoint]) -> Option<(Known, Known)>;
  /// The app: both list it (the case of the id does not matter; `to`'s id must be a `BundleId` the core accepts),
  /// installed in both, equal `without`, `names` there and equal, both `data` there and complete, unbroken.
  fn comparable_app<'a>(...) -> Option<(&'a PastApp, &'a PastApp)>;
  /// The folder: not `Library`, `Applications` or a name with a leading dot; in both, equal `without`, both sizes
  /// complete, unbroken.
  fn comparable_folder<'a>(...) -> Option<(&'a PastFolder, &'a PastFolder)>;
  ```

  `compare(now: &ScanPoint, ..)` works on `PastPoint::from(now)` (step 01) and these predicates, keeps its own
  measure (a category grows by the smaller of the growth of `whole` and of `size`; only growth), and maps the results
  back to the `CategoryId` and `BundleId` of `now`. Its signature and its `Grew` stay as they are. If a predicate needs
  a field of `now` the conversion loses, say so in the report and keep `compare` on its own code; the predicates must
  still be shared.

## Rules

- `change` measures, for an entry the predicate accepts: a category `Moved::between(from.whole, to.whole, min)` (an
  `empty` entry is a complete zero); an app `between(from.data, to.data, min)`; a folder `between(from.size, to.size,
min)`.
- `by_status(id)` true: the category is not in `categories`.
- `from` and `to` the same point (equal content): nothing moved. `change` does not reorder the two: the caller passes
  the older one as `from`.
- Nothing about the time of the points: `change` does not read `at`.

## Tests (negative first)

`crates/core/src/growth_change_tests.rs` (or `growth/change_tests.rs`), with helpers that build `PastPoint`s from a few
numbers (reuse those of `growth_tests.rs`; move them to a shared `#[cfg(test)]` helper module rather than copy them).

- negative:
  `the_same_point_twice_changes_nothing`;
  `a_move_under_the_threshold_is_not_told_either_way`;
  `a_category_of_another_revision_is_not_told_shrinking`;
  `a_category_with_another_number_of_what_is_ignored_is_not_told`;
  `a_category_partial_in_either_point_is_not_told`;
  `a_category_by_status_is_not_told`;
  `a_category_of_an_older_point_is_not_told` (no `whole`);
  `an_app_closed_in_between_moves_no_category` (`size` up, `whole` equal);
  `a_category_missing_from_a_point_between_is_not_told`;
  `an_app_whose_folders_have_other_names_is_not_told_shrinking`;
  `an_app_not_installed_in_both_is_not_told`;
  `an_app_id_the_core_refuses_matches_nothing`;
  `library_applications_and_hidden_folders_are_never_told`;
  `a_folder_with_another_number_in_a_point_between_is_not_told`.
- positive:
  `a_folder_that_shrank_is_told_as_shrank`;
  `a_category_is_measured_by_the_space_it_takes` (`whole` up 2 GB, `size` up 0.5 GB: 2 GB);
  `a_category_empty_then_and_large_now_is_told_grown`;
  `an_apps_data_that_shrank_is_told_with_its_name_in_the_later_point`;
  `the_largest_move_comes_first_whatever_its_direction`;
  `the_threshold_itself_is_told_either_way`;
  `what_compare_tells_of_apps_and_folders_change_tells_alike` (the same fixtures through both: equal sets and sizes).

## Checks

`cargo nextest run -p fresher-core -p fresher-engine` (part 01's growth tests unchanged and green), `npm run lint:rust`.

Commit: `feat(core): the change between any two scan points, either way`
