# 064/02/02 — The fold

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** app/ui

Design: [`../00-design.md`](../00-design.md), "The fold" and "A zero line".

## What

- `screens/suggestions/fold.ts`: pure functions, no React: whether a line is a zero line (the same rule as the core's), the split
  of sized lines into `shown` and `folded` (sort by allocated, the threshold, `AT_MOST = 5`, lines pinned in view), and the
  folded size (a path at or below another line's path counted once; incomplete when not every line is listed).
- A small `FoldToggle` component: "Show 12 more · 340 MB" / "Show less", `aria-expanded` and `aria-controls`, and the sentence
  "Nothing here takes 100 MB or more." with the threshold of `Overview.suggestionsMinSize`. Texts in `locales/en.json`.
- `step-tiles.tsx`: coverage steps first, then the shown counts, then the toggle and the folded ones in the same grid shape.
- `held-rows.tsx`: findings and recent counts share the five places; ticked findings are pinned in view and take no place;
  rows first, then the counts; the "N more items" line of what the page does not list is inside the unfolded part; the note about what a ticked
  line goes through stays when a row is in view.
- `cannot-remove.tsx`: a reason whose sum is a zero line is not drawn, as the core does not count it.

## Checks

- negative, `fold.test.ts` first: nothing to fold gives no toggle; a complete zero is dropped, an incomplete zero is
  folded; every line under the threshold shows the sentence and the toggle; a nested path's bytes are not added twice.
- positive: six large lines show five and fold one; a line exactly at the threshold is in view; a ticked small row
  stays in view after folding, beside five others; unfolding shows the rest and "Show less"; a coverage step is first and
  never folded; more held findings than listed: the number counts them all and the size is marked incomplete.
- `npx vitest run` on the touched files, `npm run lint:ts`, `npm run lint:code`, `npm run check:texts`.
