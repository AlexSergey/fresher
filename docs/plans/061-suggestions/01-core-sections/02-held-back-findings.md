# 061/01/02 — Held-back items become findings with a hold

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-09 · **Modules:** core, engine, cleaner, modules, testing

## What

- `Finding` gains `hold: Option<Hold>` (`Hold::Recent`); the modules that hold back by time report such a finding instead of a `Recent` left-out.
- The engine keeps held findings out of `Results::offered`, totals, `found`, the map's "can be freed" and every whole-category plan; `FindingSet::HeldBack` lists them; a pick by id plans one.
- The cleanup view shows a held finding at High with the line "Changed lately"; the cleaner checks it again like any finding.

## Interfaces

Produces: `Hold`, `FindingSet::HeldBack`.

## Checks

Engine tests: no total counts a held finding, a category plan skips it, a pick by id plans it at High; module tests per moved reason; the goldens updated.
