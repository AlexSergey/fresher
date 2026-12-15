# 010/02/01 — A past point keeps its volume, outcome and app names

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-15 · **Modules:** core, store, engine

Design: [`readme.md`](./readme.md), section 2. The store reads the volume, the outcome and each app's name of a line
already, and drops them when it makes a `PastPoint`. This step keeps them, and lets a point just built be seen as a
past one. Nothing new is written to `points.jsonl`; nothing calls the new fields before step 02.

## Files and interfaces

- `crates/core/src/past.rs`:

  ```rust
  pub struct PastPoint {
      pub at: Timestamp,
      pub macos: Option<SystemVersion>,
      /// How the scan ended.
      pub outcome: PointOutcome,
      /// The home's volume; `None` when the scan could not read it.
      pub volume: Option<PointVolume>,
      pub categories: Vec<PastCategory>,
      pub empty: Vec<PastEmpty>,
      pub apps: Vec<PastApp>,
      pub folders: Vec<PastFolder>,
  }
  pub struct PastApp {
      pub id: String,
      /// Its display name at that scan.
      pub name: String,
      pub installed: bool, pub size: PointSize, pub data: Option<PointSize>, pub without: Option<u32>,
      pub names: Option<u32>,
  }

  impl PastPoint {
      /// Whether the point was written by 0.3 or 0.4: it lists a category or an app, and none of its categories has a
      /// `whole` and none of its apps a `data`. Such a point serves the used space and the folders only.
      pub fn is_older_form(&self) -> bool;
  }

  /// A point just built, seen as a past one: ids become texts, every field a comparison reads is kept.
  impl From<&ScanPoint> for PastPoint { ... }
  ```

  `PointCategory.whole` is always there in a `ScanPoint`, so it becomes `Some`; `PointApp.data` likewise.

- `crates/store/src/points/past.rs`: fill `outcome` (`point.outcome()`), `volume` (`point.volume()`) and the app's
  `name` (`stored.name`).
- Every place that builds a `PastPoint` or a `PastApp` by hand gets the new fields: the helpers of
  `crates/core/src/growth_tests.rs`, the users of `RecordingPoints` in `crates/engine/src/testing.rs`, the engine's
  `growth_tests.rs`, `bench.rs` if it builds any, and the sandbox if it does. The workspace's check of all targets
  finds them. A test helper's default is `PointOutcome::Completed`, `volume: None` and the app's name equal to the
  last segment of its id.

## Rules

- No change to `StoredPoint`, to the file's version or to what `append` writes.
- `is_older_form` of a point with no category and no app is false: there is nothing to tell.
- `From<&ScanPoint>`: `categories` keep their order and their `id.as_str()`; `empty` likewise; `apps` keep `id` as the
  bundle id's text as written (`BundleId::as_str` or what the point line writes: the same text the store writes for
  it), `name`, `installed`, `size`, `data: Some(..)`, `without`, `names`; `folders` as they are.

## Tests (negative first)

- `crates/core/src/past.rs`, a `tests` module:
  - negative: `an_empty_point_is_not_of_the_older_form`; `a_point_with_a_whole_is_not_of_the_older_form`;
    `a_point_with_an_apps_data_is_not_of_the_older_form`.
  - positive: `a_point_without_whole_or_data_is_of_the_older_form`;
    `a_scan_point_seen_as_past_keeps_every_field_a_comparison_reads` (a `ScanPoint` with a category, an empty one, an
    app with `without` and `names`, a folder, a volume and a partial outcome: each field equal after the conversion).
- `crates/store/src/points/tests.rs`:
  - negative: `a_line_without_a_volume_is_a_past_point_without_one` (a line of the 0.2 form, or one with
    `volume` absent).
  - positive: `past_gives_the_volume_the_outcome_and_the_apps_names`;
    `a_line_of_the_older_form_is_of_the_older_form_once_read` (a 0.4.0 line read back: `is_older_form` is true).

## Checks

`cargo nextest run -p fresher-core -p fresher-store -p fresher-engine`, `cargo nextest run -p fresher-sandbox` if it
changed, `npm run lint:rust`. Part 01's growth tests pass unchanged.

Commit: `feat(store): a past point keeps its volume, its outcome and the apps' names`
