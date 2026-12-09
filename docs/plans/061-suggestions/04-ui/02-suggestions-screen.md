# 061/04/02 — The Suggestions screen

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-09 · **Modules:** app/ui

## What

- `screens/suggestions/`: the summary card (the ring with the sections' parts, the legend), the separator, one section component, the tiles per kind, the one-section and empty states.
- The five section colours as semantic tokens.
- `left-out-only`, `cannot-remove` and `described-only` move here as sections; Docker's card gains Check again (step 03 of plan 03).

## Interfaces

Produces: the screen.

## Checks

Unit tests per component (negative first); stories in the gallery; contrast checks of the new tokens.
