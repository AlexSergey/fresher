# 045/02/05 — Twins on the row

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** core, engine, app/tauri, app/ui
(bindings only)

The twin marker, the carrier's shared parts and the older copy's row: its size is its own, its line says it is a
copy. The design: [`../00-design.md`](../00-design.md), section 5; agent's calls 7 and 12.

## Read first

02/04's commit; `crates/core/src/apps/{kinds.rs,view.rs}` (`KeptReason`, `AppSummary`, `FootprintItem`);
`crates/engine/src/apps/{footprint.rs,footprint_tests.rs,list.rs,list_tests.rs,fixture.rs}`;
`crates/engine/src/storage/attribution.rs:111-133`; `crates/core/locales/en.json` (`core.apps.kept.*`,
`core.apps.summary.*`).

## Files

- `crates/core/src/apps/kinds.rs` — `KeptReason::SharedWithCopy` (in `ALL`, id `shared-with-copy`).
- `crates/engine/src/apps/footprint.rs` — the copies of the app (the listed installed apps of its id at another
  path) and their carrier (`fresher_core::carrier`) are worked out once per listing and passed in `FootprintCx`;
  `kept` gives `SharedWithCopy` to a part only the copies share, as the design's section 5 says; `team_shared` no
  longer counts a copy as another app of the team. `FootprintCx` carries a per-id twins value (each twin id's carrier and whether its other copies are offered now), built
  once per listing; "offered" is filled by 02/06; until then `false` (the carrier keeps them too: fail closed).
- `crates/engine/src/apps/list.rs` — `summary` leaves a non-carrier's `SharedWithCopy` parts out of `sizes` and
  `parts`, and sets its `summary` text to `core.apps.summary.older-copy` or `.other-copy` with `app` and `version` (the copy's version, else its build; with neither, today's last-use summary stays).
- `crates/engine/src/storage/attribution.rs` — `ids` is unchanged (the footprint reads it, and `by_id` checks `owns`); `AppPlaces::of` re-points a twin
  id to the carrier among the copies in, or one level below, the apps folders located through `SystemFacts`.
- `crates/core/locales/en.json` — `core.apps.kept.shared-with-copy` "Another copy of this app uses it, so it
  stays.", `core.apps.summary.older-copy` "An older copy of {app} {version}. Its settings are shared and stay.",
  `core.apps.summary.other-copy` "Another copy of {app} {version}. Its settings are shared and stay."
- `app/tauri/tests/bindings.rs`, `bindings.generated.ts` — regenerated.

## Interfaces produced

- `KeptReason::SharedWithCopy`, the carrier and the "offered" flag per id in `FootprintCx`, the seam for 02/06.

## Tests (negatives first)

`crates/engine/src/apps/footprint_tests.rs` (`a_second_copy_keeps_the_data_shared` rewritten into these):
- `mod negative`: `a_part_another_app_also_names_stays_shared_not_shared_with_copy`,
  `an_incomplete_scan_keeps_a_twin_part_shared`, `the_older_copy_keeps_the_shared_data_as_shared_with_copy`,
  `the_carrier_keeps_it_too_while_a_copy_is_not_offered`, `a_group_container_another_app_of_the_team_uses_stays_team_shared`.
- `mod positive`: `a_copy_of_the_same_team_is_not_another_app_of_the_team`.

`crates/engine/src/apps/list_tests.rs`:
- `mod negative`: `an_older_copy_s_row_counts_its_bundle_only` (01/01's, its `ignore` removed),
  `an_older_copy_s_row_lists_no_shared_part`. When the copy has neither a version nor a build, the row keeps today's
  last-use summary.
- `mod positive`: `the_carrier_s_row_counts_the_shared_data_once`, `an_older_copy_says_it_is_an_older_copy`,
  `a_copy_of_the_same_version_says_it_is_another_copy`, `a_single_copy_s_row_is_unchanged`.

`crates/engine/src/storage/` (the attribution's tests): `mod positive`: `a_twin_id_goes_to_the_carrier` (`AppPlaces::of`).

## Checks

- `cargo nextest run -p fresher-core -p fresher-engine -p fresher-app`, `npm run sandbox:test` ("the user's copy of a
  twin goes alone" passes for the same reason)
- `cargo nextest run -p fresher-e2e` (`a_second_copy_keeps_the_data` still passes because the home copy (1.1) is the carrier and keeps the data while "offered" is false; 02/06 rewrites it)
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`, `npm run lint:ts`

## Docs

None yet (04/01).

Commit: `fix(engine): the shared data of two copies is counted once`.
