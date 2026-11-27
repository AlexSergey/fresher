# 045/03/04 — e2e, axe and visual

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** app/ui, e2e

The flows of the row's uninstall, the dialog's choice and the two copies, in the browser against the mock; their
accessibility and their baselines. The design: [`../00-design.md`](../00-design.md), sections 9 and 10.

## Read first

03/02 and 03/03's commits; `app/ui/e2e/apps.spec.ts` (negatives 50-141, positives 153-323: High withheld, the High
tick, "uninstall everything lists the files in the confirmation", "an app that needs an administrator offers Show in
Finder"); `app/ui/e2e/{axe,visual,gallery,keyboard}.spec.ts`; `app/ui/e2e/support/` (the apps mock).

## Files

- `app/ui/e2e/support/` — the apps mock answers the twins (`TWIN_CARRIER`, `TWIN_OLDER`, their details and plans)
  and a plan with a left-out part.
- `app/ui/e2e/apps.spec.ts` — negatives: `a not-offered row has no Uninstall button`, `the older copy offers no
  everything`, `cancelling the dialog prepares nothing more and removes nothing`; positives: `Uninstall on a row
  confirms keep-data and lands on Review`, `switching to everything lists every file and asks the High tick`, `the
  carrier's everything lists the other copy`, `the older copy removes only this copy`, `a refused part is named`.
  The page's old choice flows move to the dialog.
- `app/ui/e2e/axe.spec.ts` — the Apps list with the buttons, the dialog with two choices and with one.
- `app/ui/e2e/keyboard.spec.ts` — Tab reaches the row's Uninstall… after its open action; the dialog's choice is
  reached and switched by keys; Escape cancels.
- `app/ui/e2e/visual.spec.ts` — `apps-uninstall-row.png`, `uninstall-dialog-everything.png`,
  `uninstall-dialog-this-copy.png` (chromium and webkit); the Apps baselines that changed re-photographed, each diff
  looked at.
- `app/ui/e2e/gallery.spec.ts` — the new stories.

## Interfaces produced

- None (checks).

## Tests (negatives first)

As listed, negatives first in each spec.

## Checks

- `npx playwright test e2e/apps.spec.ts e2e/axe.spec.ts e2e/keyboard.spec.ts e2e/visual.spec.ts e2e/gallery.spec.ts`
- `npm run lint:ts`

Commit: `test(e2e): the uninstall from the Apps list and two copies of an app`.
