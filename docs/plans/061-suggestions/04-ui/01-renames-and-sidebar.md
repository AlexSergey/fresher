# 061/04/01 — Clean up, History and the sidebar's order

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-09 · **Modules:** app/ui, e2e, docs

## What

- The labels: Scan → Clean up (entry and screen title), Cleanups → History; ids, routes and files keep their names.
- The order: Clean up, Suggestions, Largest, Apps | Review, History | Settings; Suggestions' count from `overview.suggestions`.
- Every e2e locator and test case that reads the old words.

## Interfaces

Produces: the nav entry `suggestions` (an empty screen until step 02).

## Checks

Frame unit tests; e2e of the sidebar; the gallery baselines.
