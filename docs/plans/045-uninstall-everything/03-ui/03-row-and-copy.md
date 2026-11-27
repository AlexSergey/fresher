# 045/03/03 — The row's button and the older copy

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** app/ui

An offered row gains **Uninstall…**, which opens 03/02's dialog in place; the older copy's row reads as the core
says. The design: [`../00-design.md`](../00-design.md), section 9; the approved mockup.

## Read first

03/02's commit; `app/ui/src/product/app-row/{app-row.tsx,app-row.stories.tsx,app-row.test.tsx}`;
`app/ui/src/screens/apps/{apps-screen.tsx,use-apps.ts}`; `app/ui/src/test/apps-list.ts`.

## Files

- `app/ui/src/product/app-row/app-row.tsx` — `onUninstall?: () => void`; an offered row shows a secondary button
  **Uninstall…** (`ui.product.app-row.uninstall`, accessible name `ui.product.app-row.uninstall-label` "Uninstall
  {app}…") beside the row's open action, not nested in it; a not-offered row has none. The row's line is the core's
  `summary`, so the older copy's line needs no code. Stories: `offeredWithUninstall`, `olderCopy`, `carrierCopy`.
- `app/ui/src/screens/apps/apps-screen.tsx` — the button reads the app's detail (`get_app`) for its choices and opens
  `UninstallDialog` through `useUninstall`; confirming goes to Review, as from the page.
- `app/ui/src/test/apps-list.ts` — uses 03/02's `TWIN_CARRIER`, `TWIN_OLDER` (made there).
- `app/ui/src/locales/en.json` — the two row keys.

## Interfaces produced

- The Apps list's uninstall: 03/04's e2e drives it.

## Tests (negatives first)

`app-row.test.tsx`:
- `negative cases`: `a not-offered row has no Uninstall button`, `pressing Uninstall does not open the app's page`.
- `positive cases`: `an offered row has an Uninstall button that names the app`, `an older copy shows the core's
  line and its own size`.

`apps-screen.test.tsx`:
- `negative cases`: `a refused detail opens no dialog and shows the refusal`.
- `positive cases`: `Uninstall on a row opens the dialog with the app's choices`, `the older copy's dialog offers
  only Remove this copy`.

## Checks

- `npx vitest run app/ui/src/product/app-row app/ui/src/screens/apps`
- `npm run lint:ts`

Commit: `feat(ui): Uninstall on an app's row, and the older copy's line`.
