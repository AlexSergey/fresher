# 045/03 — The Apps screen and the confirmation

**Status:** ✅ approved · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** app/ui, e2e, docs

The UI of goals 1 and 3: the mockup first, then the uninstall dialog with the choice at its top, the row's
**Uninstall…** button and the older copy's row, and their e2e, axe and visual checks. The UI decides nothing: which
copy carries what, the choices, sizes and texts come from the core. The design: [`../00-design.md`](../00-design.md),
section 9; agent's call 10.

## Steps

| #   | Step                                                     | Status   | Shared files |
| --- | -------------------------------------------------------- | -------- | ------------ |
| 01  | [The mockup](./01-mockup.md)                             | ✔️ done | `docs/mockups/0.2.0/apps-uninstall.dc.html`, `docs/mockups/README.md` |
| 02  | [The uninstall dialog](./02-uninstall-dialog.md)         | ✔️ done | `app/ui/src/product/uninstall-dialog/`, `app/ui/src/screens/apps/app-screen.tsx`, `app/ui/src/state/cleanup-actions.ts`, `app/ui/src/locales/en.json`, `app/ui/src/test/app-detail.ts` |
| 03  | [The row's button and the older copy](./03-row-and-copy.md) | ✔️ done | `app/ui/src/product/app-row/`, `app/ui/src/screens/apps/apps-screen.tsx`, `app/ui/src/test/apps-list.ts`, `app/ui/src/locales/en.json` |
| 04  | [e2e, axe and visual](./04-e2e-axe-visual.md)            | ✔️ done | `app/ui/e2e/{apps,axe,visual,gallery,keyboard}.spec.ts`, `app/ui/e2e/support/` |

01, then 02, 03, 04, one at a time. 01 records the mockup as drawn; it was approved by the user on 2026-11-27; 02 builds
from it.

## Conclusions

- **Built as designed**: the mockup (approved by the user on 2026-11-27), the uninstall dialog with the choice at its
  top, its card, bar by kind and list, the row's **Uninstall…** and the older copy's line and dialog, the page's
  one **Uninstall…** (`UninstallChoices` and its texts removed), their e2e, axe, keyboard, visual and gallery checks.
- **Changed from the design, and why**:
  - Each uninstall prepare carries a request token, and a prepared plan, a refusal or a failure answering an older
    request is dropped; a refusal never replaces a running removal. A choice tag alone let a plan the core had already
    replaced (A, then B, then A) show and be confirmed (the review of 03/02).
  - `ChoiceView` carries its `danger` too, so the badge's level stays the core's.
  - The bar's rest segment ("{count} more") is summed in the UI from the core's sizes by kind, as the folders' summary
    does; the kinds drawn are the choice's, so a left-out kind is still drawn.
  - When every item is left out the dialog offers only Cancel (it opens from Apps, not Review).
  - The row's open action is a native button with no label of its own: its name is the row's text, which tells the
    two copies apart for a screen reader, instead of the mockup's "Open {app}".
  - The mockup's "Not used for" select is not a decision: the built segmented filter stays (not this plan's).
  - Cosmetic differences from the mockup: the badge's style, bold sizes, full paths in the confirmation.
- **Known edges and minors left**: both copies' buttons are named "Uninstall Twin…" (the version is not in the label);
  nothing shows while a row's press waits for its plan; the Apps list is not read again after a refused prepare; a
  refusal sent without a request (from a confirm) is applied from any state, as before this plan; two of the dialog's
  baselines clip its list (the e2e asserts the list and the other copy's order), and two show the same dialog.
