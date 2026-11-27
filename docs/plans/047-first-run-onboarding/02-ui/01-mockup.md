# 047/02/01 — The mockup

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** docs

The first-run screen in its four states, drawn on the design canvas before anything is built. The user delegated and
was away, so 02/03 built from the drawn mockup with the tiles; the user approved the mockup on 2026-11-27 ("good"),
the tiles form stays (the design's "The user's decisions"). The design: [`../00-design.md`](../00-design.md), section 3; agent's calls 7 and 11; open question 5.

## Read first

[`../../../mockups/README.md`](../../../mockups/README.md); `docs/mockups/0.1.0/scan.dc.html` (the card, the
separator, the tiles, the logo's colours), `docs/mockups/0.2.0/largest.dc.html` (the latest 0.2.0 frames on this branch, dark and
light); `docs/mockups/0.1.0/logo.svg`; the access card as it is (`app/ui/src/product/permission-card/`, its stories);
the user's taste: data and beauty in balance, tiles with an icon and a tinted border, a separator, never a bare list,
headings that say what to do, short plain labels.

## Files

- `docs/mockups/0.2.0/first-run.dc.html` (new) — frames, dark (binding) and light (a sketch), the whole window with
  no sidebar, the build banner's place shown:
  1. **Asking**: the logo, the heading "Give Fresher Full Disk Access", the lead, a separator, the three tiles
     ("Only names and sizes", "Nothing leaves your Mac", "Nothing goes without you", each with its icon, tint and
     line), the two actions of equal weight (Open System Settings, Skip for now), the line "You can turn it on later
     in Settings, Permissions."
  2. **Asking without tiles** (open question 5): the same with the heading, the lead and the actions only, for the
     user to compare.
  3. **Waiting**: "Turn on Fresher in the list", the three numbered steps as a stepped row (not a bare list), Check
     again first, Open System Settings, Skip for now.
  4. **Not yet**: Waiting with "Not on yet. If you turned it on, Fresher sees it after it reopens." and Reopen Fresher.
  5. **On**: "Full Disk Access is on", its line, Continue; a tint of the success colour.
  The texts are the design's, word for word; no data (the screen has none).
- `docs/mockups/README.md` — the 0.2.0 section gains the file's row: "drawn on 2026-11-27 for plan 047; the user approves it at the walk (03/02)".

## Interfaces produced

- The drawn layout and texts 02/03 builds from (approved by the user on 2026-11-27); what the mockup changes of the design's section 3 (texts, the
  tiles' choice, the order of the actions) is written back into it in this step.

## Tests

None (a drawing).

## Checks

- The ledger's ruling recorded (the approval moves to the walk, 03/02, which records the approval or the switch to
  text only in the design's "The user's decisions"). The user approved it before the walk, on 2026-11-27, and plan
  03/01 recorded it.
- `npm run check:readme`, `npx prettier --check docs/mockups/README.md docs/plans/047-first-run-onboarding`

Commit: `docs(docs): the mockup of the first-run screen`.
