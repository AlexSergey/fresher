# 064/02/01 — The tabs, the legend and the counts

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** app/ui

Design: [`../00-design.md`](../00-design.md), "The screen": the counts, the tabs and the legend.

## What

- `screens/suggestions/suggestions-screen.tsx`: `design/layout/tabs` over the sections; the panel holds the open tab's
  `Section` unchanged. Tab labels are new texts `ui.suggestions.section.<section>.tab` in `locales/en.json`, named in
  `sections.ts`. One section: no tabs.
- The open tab is the screen's state: `Screen.suggestions.fromInsight` opens `tool`, otherwise the first section; a section
  that is gone falls back to the first. The focus returned to a tool's card (`fromInsight`, see `screen-stack.tsx`) still
  works.
- `summary-card.tsx`: the legend's rows are buttons (a list of buttons, keyboard and VoiceOver) that open a tab; hovering or
  focusing one highlights its arc as today. Pressing a row moves the focus to the opened tab. Single-section card: no legend, as today.
- `notable` in the sidebar's badge, the summary's title, the Clean up tile's title and the tabs' counts; the "Only small
  things" texts when `notable` is 0 and `lines` is not (the tile is still drawn, with its size bar).
- The tabs fit the narrowest window the app allows with all five labels and three-digit counts: let the row wrap or scroll
  within itself, never the page. Change `tabs.module.css` only so that Largest and Settings look the same.
- Stories for the new states, and the light checks the neighbouring components have.

## Checks

- negative: one section draws no tab list; no line draws no summary; `notable` 0 with `lines` above 0 shows no badge
  and the "only small" texts; a tab whose section is gone falls back to the first.
- positive: the tabs are in the core's order with their counts; only the open tab's section is in the page; arrows move
  between the tabs; a press on a legend row opens its tab and focuses it; coming back from a tool opens Your tools with the
  focus on its card.
- `npx vitest run` on the touched files (from `app/ui`), `npm run lint:ts`, `npm run lint:code`, `npm run check:texts`. The
  Playwright specs are updated in 03/01.
