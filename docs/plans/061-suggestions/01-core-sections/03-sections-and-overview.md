# 061/01/03 — Insights say their section; the overview sums Suggestions

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-09 · **Modules:** core, engine, modules

## What

- `Insight` gains `section: InsightSection` (`Tool`, `Holder`) and `place: Option<Text>`; Docker's insights are `Tool`.
- `Overview.suggestions`: per section (`Step`, `Tool`, `HeldBack`, `OnlyYou`, `Holder`) the number of lines and their size, from the left-outs, the held and unremovable findings and the insights; hidden modules and ignored items left out.

## Interfaces

Produces: `InsightSection`, `SuggestionSection`, `Overview.suggestions`; the TypeScript bindings regenerated.

## Checks

Engine tests of the sums per section; bindings check.
