# 045/01/01 — The red tests

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** system, engine

A test per cause that fails on today's code, committed ignored so the workspace stays green; each fixing step of plan
02 removes its `ignore`. The design: [`../00-design.md`](../00-design.md), "The findings".

## Read first

`NO_COMMIT/sdd/045-findings.md` (sections 1 and 2); `crates/system/src/bundle_facts/entry.rs` (its tests, the helpers
`mine` and `roots`); `crates/engine/src/apps/{list.rs,list_tests.rs,footprint_tests.rs,fixture.rs}` (the helpers
`editor`, `copy`, `of_folders`).

## Files

- `crates/system/src/bundle_facts/entry.rs` — in `mod positive`:
  `the_user_s_bundle_in_the_apps_folder_as_macos_makes_it_is_removable`, `#[ignore = "red until 045/02/01"]`:
  `entry_facts(mine(0o755), Access { uid: 0, gid: ADMIN, mode: 0o40775, flags: 0x0010_0000 }, ME, &[STAFF, ADMIN])
  == EntryFacts::REMOVABLE` (the parent `root:admin 0775 sunlnk`, the user 501 in `[20, 80]`, the bundle `501 0755`).
  The old `a_bundle_in_a_locked_folder_is_not_removable` is left as it is here (02/01 corrects it).
- `crates/engine/src/apps/list_tests.rs` — in `mod negative`: `an_older_copy_s_row_counts_its_bundle_only`,
  `#[ignore = "red until 045/02/05"]`: two copies of `com.example.Editor` (1.1 in `Applications`, 1.0 in
  `home/Applications`) sharing a 1 MiB `Caches/com.example.Editor` and a 1 MiB `Application Support/com.example.Editor`;
  the 1.0 row's `sizes` equal its bundle's, the 1.1 row's equal its bundle plus both parts. Written with today's API
  only (sizes and the row's order), so it compiles now.
- `crates/engine/src/apps/footprint_tests.rs` — nothing new: `a_second_copy_keeps_the_data_shared` is the twins'
  behaviour today and is rewritten by 02/05.

## Interfaces produced

None (tests only).

## Tests

The two above. Each is run red by hand and its failure kept for the plan's conclusions:
`cargo nextest run -p fresher-system --run-ignored only the_user_s_bundle_in_the_apps_folder` and
`cargo nextest run -p fresher-engine --run-ignored only an_older_copy_s_row`.

## Checks

- Both fail for the reason the design says (the parent's flag; the shared parts on the older row), not for a setup
  error: the assertion's left and right are read.
- `cargo nextest run -p fresher-system -p fresher-engine` green (the two ignored),
  `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`

Commit: `test(engine): the wrong administrator reason and the twins' size, red`.
