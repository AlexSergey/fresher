# 045/02/06 — Twins on the page and in the uninstall

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** core, engine, app/tauri, app/ui
(bindings only)

The older copy's page and its one choice, "Remove this copy"; the carrier's Everything with the shared data and the
other copy's bundle in one item; both judged again at confirm. The design: [`../00-design.md`](../00-design.md),
section 6 and open question 1; agent's calls 8 and 9.

## Read first

02/05's commit; `crates/engine/src/apps/{page.rs,page_tests.rs,uninstall.rs,uninstall_tests.rs,management.rs}`;
`crates/engine/src/cleanup/operation.rs:41-80` (`Purpose::Uninstall`, `management::guards`);
`crates/core/src/apps/{kinds.rs,view.rs}` (`FootprintKind`, `UninstallChoice`, `ChoiceView`, `NotOffered`);
`crates/engine/src/apps/places.rs` (its kinds test).

## Files

- `crates/core/src/apps/kinds.rs` — `FootprintKind::OtherCopy` (in `ALL` right after `Bundle`, id `other-copy`,
  danger Medium, `goes_with` Everything only); `NotOffered::OtherCopy` (id `other-copy`).
- `crates/core/src/apps/view.rs` — `ChoiceView::this_copy(sizes, items)`: `KeepData` with the labels
  `core.uninstall.choice.this-copy.{label,description}`.
- `crates/engine/src/apps/footprint.rs` — the twins value's "offered" filled: every other copy's row offered now (its offer
  judged with the running apps), so the carrier's twin parts go with Everything.
- `crates/engine/src/apps/page.rs` — on the carrier, an `OtherCopy` item per other copy (path, sizes from its own
  bundle facts) after the bundle, only when `copies_offered`; on a non-carrier, the `SharedWithCopy` items are left out
  and the choices are `[ChoiceView::this_copy(..)]`. `FootprintItem.keep_data` is false for every carrier part only
  the copies share.
- `crates/engine/src/apps/uninstall.rs` — `prepare` refuses `Everything` for a non-carrier (`UninstallRefused {
  reason: NotOffered::OtherCopy }`); `paths` puts the bundle, the other copies, then the parts; each other copy is
  checked as `offered` checks the app (offered now, on disk as listed); `roots` adds each other copy's apps folder;
  `judge_again` re-chooses the carrier and refuses with `PlanGone` when it changed, or when an other copy of the plan
  is gone or not offered.
- `crates/engine/src/cleanup/pending.rs` — `Purpose::Uninstall` gains `copies: Vec<PathBuf>` (the other copies'
  bundles), read by `judge_again` and the App Management guard.
- `fixtures/sandboxes/uninstall.toml` — the case "the user's copy of a twin goes alone" is rewritten: Twin 1.1 in
  `Applications`, 1.0 in `home/Applications`, `choice = "keep-data"` on the older copy, `trashed` = its bundle;
  `crates/e2e/tests/uninstall.rs` — `a_second_copy_keeps_the_data` is rewritten the same way (the older copy's
  this-copy keeps the data). 02/09 extends both.
- `crates/engine/src/cleanup/operation.rs` — the App Management guard is asked for every bundle of the item
  (the bundle and the other copies).
- `crates/engine/src/apps/places.rs` — the kinds test leaves `OtherCopy` out with `Bundle`.
- `crates/core/locales/en.json` — `core.apps.part.other-copy` "Another copy of the app",
  `core.uninstall.choice.this-copy.label` "Remove this copy", `.description` "Moves only this copy to the Trash. The
  other copy and the settings they share stay.", `core.apps.not-offered.other-copy` "Remove the other copy's settings
  from the copy macOS opens."
- `app/tauri/tests/bindings.rs`, `bindings.generated.ts` — regenerated.

## Interfaces produced

- The carrier's page with `OtherCopy` items and the non-carrier's one choice: 03/02 and 03/03 render them.

## Tests (negatives first)

`crates/engine/src/apps/uninstall_tests.rs`:
- `mod negative`: `everything_on_an_older_copy_is_refused`, `the_carrier_s_everything_keeps_the_shared_data_while_a_copy_is_running`,
  `the_carrier_s_everything_keeps_it_while_a_copy_needs_an_administrator`,
  `a_carrier_changed_before_the_confirmation_is_plan_gone`, `an_other_copy_gone_before_the_confirmation_is_plan_gone`,
  `too_many_parts_with_the_other_copies_are_refused`.
- `mod positive`: `this_copy_moves_the_older_bundle_alone`, `the_carrier_s_everything_moves_both_bundles_and_the_shared_data_together`
  (the paths in order: bundle, other copy, parts), `the_carrier_s_keep_data_leaves_the_shared_data_and_the_other_copy`,
  `the_plan_s_roots_hold_both_apps_folders`.

`crates/engine/src/apps/page_tests.rs`:
- `mod negative`: `an_older_copy_s_page_lists_no_shared_part`, `an_older_copy_offers_no_everything`.
- `mod positive`: `an_older_copy_offers_remove_this_copy`, `the_carrier_s_page_lists_the_other_copy_after_its_bundle`,
  `the_carrier_s_everything_counts_the_other_copy`.

`crates/engine/src/cleanup/` (operation's tests): `mod positive`: `app_management_is_asked_for_every_bundle`.

## Checks

- `cargo nextest run -p fresher-core -p fresher-engine -p fresher-app -p fresher-e2e`, `npm run sandbox:test`
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`, `npm run lint:ts`

## Docs

None yet (04/01: the categories' `core-uninstall-everything.md` and `core-uninstall-keep-data.md`).

Commit: `feat(engine): an older copy goes alone, everything takes both copies`.
