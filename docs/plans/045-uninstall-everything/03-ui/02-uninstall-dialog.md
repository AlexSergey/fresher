# 045/03/02 — The uninstall dialog

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** core, engine, app/ui

The confirmation of an uninstall with the choice at its top; the app's page opens it with one **Uninstall…** button.
The design: [`../00-design.md`](../00-design.md), sections 3 and 9; the approved mockup; agent's call 10.

## Read first

03/01's approved mockup; `app/ui/src/product/{confirm-dialog,uninstall-choices,left-out-lines}/`;
`app/ui/src/screens/apps/app-screen.tsx`; `app/ui/src/state/cleanup-actions.ts` (`prepareUninstallPlan`,
`startUninstall`, the agreement's `next`); `app/ui/src/ipc/index.ts`; `app/ui/src/test/app-detail.ts`.

## Files

- `crates/core/src/apps/view.rs` — `ChoiceView` gains `parts: Vec<PartSizes>`: the sizes by kind of what the choice
  takes, largest first, as `AppSummary.parts` gives the row's; `ChoiceView::new` and `::this_copy` take them.
- `crates/engine/src/apps/page.rs` — `going` gives the parts by kind beside the sizes and the count, from the same
  items `goes` picks (the other copy's bundle under `other-copy` on everything; no kept part), so the bar's kinds add
  up to the choice's size; `page_tests.rs` tests it.
- `crates/sandbox/src/expected.rs`, `crates/engine/src/apps/uninstall_tests.rs` — the new field where a `ChoiceView`
  is built.
- `app/tauri/tests/bindings.rs`, `bindings.generated.ts` — regenerated.
- `app/ui/src/product/uninstall-dialog/uninstall-dialog.tsx` (new, presentational) — props: the `choices`
  (`ChoiceView[]`), the chosen one, the `plan` or `null` while it is read, `onChoose`, `onConfirm`, `onCancel`. One
  choice: no control, its label is the subject of the heading. The plan's list, danger, High tick and left-out lines
  as `ConfirmDialog` draws them (reused, not copied); a left-out line with `part` adds `ui.confirm.refused-part`. Above
  the list, the mockup's card: "In all", the danger badge, the bar of the chosen choice's `parts` and its legend (five
  kinds and "{count} more", the existing `ui.screen.largest.folders.legend-more`), the separator "What goes". Every
  item left out: the heading and the choice stay, "Nothing here can be removed", the left-out list, and only Cancel
  (`ui.confirm.cancel`, not `ui.confirm.back`: the dialog opens from Apps). With its
  `.module.css`, `.stories.tsx` (keep data, everything, older copy, reading, a part left out) and `.test.tsx`.
- `app/ui/src/screens/apps/use-uninstall.ts` (new) — the dialog's state over the store: open prepares `keep-data`
  (or the only choice), a switch prepares the other again, confirm sends the plan shown; leaving the page discards it
  (today's rule).
- `app/ui/src/screens/apps/app-screen.tsx` — `UninstallChoices` replaced by one **Uninstall…** button that opens the
  dialog; the refused notice stays.
- `app/ui/src/state/cleanup.ts`, `app/ui/src/state/cleanup-actions.ts` — the preparing state carries the requested
  choice; a `cleanup-prepared` for any other choice is dropped, so the shown plan is the confirmed one.
- `app/ui/src/product/uninstall-choices/` — removed with its stories and tests (nothing else uses it); its keys
  `ui.product.uninstall-choices.{button,label}` are removed from `en.json`.
- `app/ui/src/locales/en.json` — `ui.uninstall-dialog.heading` "Choose what goes, then confirm",
  `ui.uninstall-dialog.reading` "Reading the list.", `ui.confirm.refused-part` "{reason} ({part})", and the page's button
  `ui.screen.app.uninstall` "Uninstall…".
- `app/ui/src/test/apps-list.ts` — `TWIN_CARRIER`, `TWIN_OLDER` (the older copy's summary text and bundle-only
  sizes), which the details below need as `AppDetail.summary`.
- `app/ui/src/test/app-detail.ts` — `TWIN_CARRIER_DETAIL` (an `other-copy` item, two choices),
  `TWIN_OLDER_DETAIL` (one `keep-data` choice with the this-copy labels), `uninstallPlanOf` for both.

## Interfaces produced

- `UninstallDialog` and `useUninstall`: 03/03 opens them from a row.
- `ChoiceView.parts`: the choice's sizes by kind, for the dialog's bar.

## Tests (negatives first)

`crates/engine/src/apps/page_tests.rs`:
- `mod negative`: `a_kept_part_is_not_in_the_choice_parts` (a part another copy shares stays out of keep-data's and
  the older copy's parts).
- `mod positive`: `the_choice_parts_add_up_to_its_size` (keep-data and everything of the carrier, the other copy
  under `other-copy` in everything's).

`uninstall-dialog.test.tsx`:
- `negative cases`: `shows no choice control for one choice`, `disables Confirm while the list is read`,
  `sends nothing when cancelled`, `never confirms a plan of another choice than the one shown`,
  `drops a prepared plan of a choice not asked for` (the store's test beside `state/cleanup.ts`).
- `positive cases`: `shows both choices with the High mark on everything`, `lists the other copy among the files of
  everything`, `names the refused part of a left-out item`, `prepares the other choice on a switch`, `draws the bar
  of the chosen choice's parts`, `offers only Cancel when every item is left out`.

`app-screen.test.tsx`: `negative cases`: `a not-offered app has no Uninstall button`; `positive cases`: `Uninstall
opens the dialog with keep-data prepared`.

## Checks

- `cargo nextest run -p fresher-core -p fresher-engine`, the bindings test
- `npx vitest run app/ui/src/product/uninstall-dialog app/ui/src/screens/apps`
- `npm run lint:ts`

Commit: `feat(ui): the choice of an uninstall is made in its confirmation`.
