# 045/03/01 — The mockup

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** docs

The Apps list with its new button, the two copies, and the uninstall confirmation with its choice, drawn on the
design canvas before anything is built, and approved by the user on 2026-11-27. The design: [`../00-design.md`](../00-design.md),
section 9.

## Read first

[`../../../mockups/README.md`](../../../mockups/README.md); `docs/mockups/0.2.0/largest.dc.html` and the 0.1.0
mockups (`scan.dc.html` for the bar, the separator and the tiles; `review.dc.html` for the confirmation); the Apps
screen and an app's page as they are (`npm run dev:sandbox -- uninstall`, or `visual.spec.ts`'s Apps baselines); the
user's taste: a coloured chart, a separator and tiles, never a bare list, headings that say what to do.

## Files

- `docs/mockups/0.2.0/apps-uninstall.dc.html` (new) — frames, dark (binding) and light (a sketch):
  1. **Apps**: rows largest first; an offered row with **Uninstall…** beside its open action (where it sits, how it
     reads with the size and the last-used line); a not-offered row (its reason, no button); the two copies of one
     app: the carrier with the shared data in its size, the older copy with "An older copy of {app} {version}. Its
     settings are shared and stay." and its bundle's size.
  2. **The confirmation, from the carrier**: the heading "Choose what goes, then confirm"; the choice ("Remove the
     app, keep its settings and data" / "Remove the app and everything it left", the second with its High mark), each
     with its description and size; a coloured bar of what goes by kind, a separator, then the list of files (the other
     copy among them on Everything); the High tick; Move to Trash.
  3. **The confirmation, from the older copy**: its one choice "Remove this copy" as the heading's subject, its list
     (the bundle).
  4. **States**: the list being read after a switch ("Reading the list.", Confirm disabled); a left-out part named.
  The texts are the design's, word for word; the data made up (names, paths, sizes).
- `docs/mockups/README.md` — the 0.2.0 section gains the file's row, "drawn on 2026-11-27 for plan 045, approved by the user on 2026-11-27".

## Interfaces produced

- The approved layout 03/02 and 03/03 build from; what the mockup changes of the design's section 9 is written back
  into it in this step.

## Tests

None (a drawing).

## Checks

- The mockup recorded as "drawn on 2026-11-27 for plan 045, approved by the user on 2026-11-27" in `docs/mockups/README.md`;
  03/02 builds from it at once.
- `npm run check:readme`, `npx prettier --check docs/mockups/README.md`

Commit: `docs(docs): the mockup of the uninstall from the Apps list`.
