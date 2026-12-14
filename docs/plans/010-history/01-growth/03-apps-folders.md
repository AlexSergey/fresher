# 010/01/03 — Apps and folders in a point: the data, what is ignored

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** core, store, engine, docs

Design: [`../00-design.md`](../00-design.md), section 1. Why: an app's size in a point is its data folders plus its
findings elsewhere, and those findings go when the app is open. `data` is the part that moves only with the disk.

Step 02 made `fingerprint` and `path_reason` in `crates/engine/src/fingerprint.rs`; this step uses them.

## Files and interfaces

- `crates/core/src/point.rs`:

  ```rust
  pub struct PointApp {
      // the fields of today; `size` stays as it is
      /// The app's data folders in the home, whole, less what is ignored inside them.
      pub data: PointSize,
      /// A number made from what is ignored inside its data folders; `None` when nothing is.
      pub without: Option<u32>,
      /// A number made from the names of its data folders; `None` when it has none.
      pub names: Option<u32>,
  }
  pub struct PointFolder {
      // the fields of today
      /// A number made from what is ignored inside it; `None` when nothing is.
      pub without: Option<u32>,
  }
  ```

- `crates/store/src/points/lines.rs`, `view.rs`: `data: Option<SizeForm>`, `without` and `names: Option<u32>` on `StoredApp`,
  `without` on `StoredFolder`, optional and skipped when `None`; getters of the same names. `VERSION` stays 1.
- `crates/core/src/disk_state.rs`: `DiskState::listed_in_full(id) -> bool`: the folder was entered, each entry of it was
  read and each folder in it is a node.
- `crates/engine/src/storage/attribution.rs`: `AppPlaces::folders()` (the data folders without the bundles) and
  `unlisted()` (a known folder of app data was not listed in full).
- `crates/engine/src/point_hidden.rs`: `Hidden`, the hidden places and the reasons, both sorted by path.
  `fn reasons(&self, path: &Path) -> BTreeSet<String>`: those of every hidden place at, below or above `path`.
- `crates/engine/src/point_home.rs`:
  - `home_parts` fills `data`, `without` and `names`.
  - `HomeParts` also carries, for step 06, where each app's data is:
    `pub(crate) places: HashMap<BundleId, Vec<PathBuf>>`.
- `crates/engine/src/point.rs`: `of_scan` answers
  `Option<BuiltPoint>`, `pub(crate) struct BuiltPoint { pub(crate) point: ScanPoint, pub(crate) places: HashMap<BundleId, Vec<PathBuf>> }`.
  `session::run` appends `built.point`.

## Rules

- **A hidden place** is the node of an ignored path, or of a claim of an ignored category, module or group. Only the
  topmost ones count, and each takes out its node's whole size, whatever is claimed in or around it. So a folder's
  `size` gets smaller, or stays; an app's `size` does not change.
- **Its reason** is its own: `path:<relative to the home>` for an ignored path, `category:<id>:<path relative to the home>`
  for a claim. A hidden place inside another gives its reason too. An ignored path with no node gives
  `unseen:<relative to the home>`: nothing is taken out for it, and its bytes may still be in the folder (inside one claimed
  whole or collapsed nothing is a node), so the number is another one than when it is a node.
- **An app's data folders** are the nodes `Committed.places.folders()` gives for the app's id that lie in the home, each
  once; the app's own bundle is none of them. `data` is the sum over them of the node's whole sizes less
  `Hidden::inside(path)`; a folder a hidden place covers adds nothing. The claims play no part: an offered cache inside a
  data folder is in `data`.
- `data.partial` is true when any of the nodes was not read in full, and for every app when a known folder of app data
  was not listed in full (not entered, on another volume, an entry failed, collapsed), or is missing from a folder that
  was not: no one knows whose folder is missing. One that does not exist is fine.
- Which apps are listed, their order, `size` and `rest` do not change. An app with findings only has `data` zero.
- `without` of an app is the `fingerprint` of the reasons of all its data folders; of a folder, of the folder's.
- `names` is the `fingerprint` of the last components of the app's data folders that are directories, those ending in
  `.savedState` left out.
- Building the point stays under 50 ms with 5 000 ignored claims and 500 data folders, on the large tree in release.

## Tests (negative first), `crates/engine/src/point_tests.rs` unless named

- negative: `an_app_open_or_closed_has_another_size_and_the_same_data` (what is left out has no claim in the state);
  `an_app_not_installed_has_no_data`; `one_of_two_ignored_claims_that_goes_changes_the_number`;
  `an_ignored_path_that_is_no_node_gives_another_number`; `an_apps_own_bundle_in_the_home_is_not_its_data`;
  `a_removed_apps_folder_that_falls_to_a_shorter_id_gives_another_number_of_the_names`;
  `a_known_folder_not_listed_in_full_makes_every_apps_data_partial`;
  `an_ignored_path_inside_a_data_folder_is_not_in_the_data_and_gives_a_number`;
  `a_category_ignored_inside_a_folder_gives_the_folder_a_number`;
  `a_folder_with_nothing_ignored_has_no_number`; `a_data_folder_not_read_in_full_makes_the_data_partial`.
- positive: `an_apps_data_is_its_folders_whole_with_the_claimed_caches`;
  `the_same_ignored_path_gives_the_same_number_in_two_scans`; `a_helpers_folder_is_the_apps_data`;
  `an_ignored_path_is_out_whether_a_claim_holds_it_or_not`;
  `the_names_are_those_of_the_folders_without_the_saved_state`.
- scanner, `state/query_tests.rs`: negative `a_folder_shut_or_read_in_part_is_not_listed_in_full`.
- store, `points/tests.rs`: negative `an_old_app_line_reads_without_data`; positive
  `the_data_and_the_numbers_round_trip`; `points_of_the_top_counts_stay_under_the_line_limit` (30 apps, 20 folders, 60
  categories and 60 empty ones with the longest ids of the catalogue: under 64 KiB).
- The existing test `a_full_scan_writes_one_point_with_its_totals` and the others get the new fields.

## Docs

`docs/restrictions/privacy.md`, the rule of `points.jsonl`: an entry may hold numbers, short hashes of the paths ignored
inside it or of the names of an app's data folders; never the paths or the names.

## Checks

`cargo nextest run -p fresher-core -p fresher-store -p fresher-engine`, `cargo nextest run -p fresher-e2e --test points`,
`npm run lint:rust`. By hand, in release, the numbers into this plan's conclusions:
`cargo nextest run -p fresher-e2e --release --run-ignored only --no-capture point_of`.

Commit: `feat(engine): a scan point keeps each app's whole data`
