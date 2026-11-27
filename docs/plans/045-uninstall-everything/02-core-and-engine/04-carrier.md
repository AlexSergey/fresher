# 045/02/04 — The copy macOS opens

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** core

The version comparator and the choice of the carrier among the copies of one bundle id: pure, in the core. The
design: [`../00-design.md`](../00-design.md), section 4; agent's calls 5 and 6.

## Read first

`crates/core/src/system/{apps.rs,mod.rs}` (`InstalledApp`: `version`, `build`, `path`); `crates/core/src/known_folder.rs`
(`KnownFolder::Applications`); `crates/engine/src/apps/list.rs` (`is_listed`).

## Files

- `crates/core/src/system/version.rs` (new) — `pub fn compare_versions(a: Option<&str>, b: Option<&str>) ->
  std::cmp::Ordering` (the design's rule) and `pub fn carrier(copies: &[&InstalledApp], applications: &Path) ->
  Option<usize>` (`None` for an empty list; the index into `copies`). No allocation per segment (iterators over
  `split('.')`).
- `crates/core/src/system/mod.rs`, `lib.rs` — export both.

## Interfaces produced

- `fresher_core::{compare_versions, carrier}`: 02/05 and 02/06 call `carrier` over the listed copies of an id.

## Tests (negatives first)

`crates/core/src/system/version.rs`:
- `mod negative`: `an_unreadable_version_is_older_than_any_readable_one` (`None`, `""`, `"beta"`),
  `two_unreadable_versions_are_equal`, `a_segment_too_long_is_unreadable`, `a_pre_release_tail_is_older`
  (`26.2b1 < 26.2`), `an_empty_list_has_no_carrier`.
- `mod positive`: `numbers_compare_as_numbers` (`26.10 > 26.9`), `missing_segments_are_zero` (`26.2 == 26.2.0`),
  `the_newest_version_carries`, `at_equal_versions_the_build_decides`, `at_equal_builds_the_apps_folder_copy_carries`,
  `then_the_shorter_path_carries`, `the_same_copies_in_any_order_give_the_same_carrier`.

## Checks

- `cargo nextest run -p fresher-core`
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`

## Docs

None yet (04/01).

Commit: `feat(core): the copy of an app macOS opens`.
