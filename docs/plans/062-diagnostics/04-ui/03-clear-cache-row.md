# 062/04/03 — Clear the scan cache in "Your Fresher data"

**Status:** ✔️ done · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** app/ui

## What

- `screens/settings/own-data-group.tsx`: the row "Clear the scan cache" with its description and **Clear**, under the
  size line; disabled while a scan or a cleanup runs (from the store's state) and while its call runs; its answer
  replaces the size; then the row says "The scan cache is empty." A refusal goes to `command-failed` as Reset's does.
- The texts as `ui.screen.settings.own-data.clear-cache.*`.

## Interfaces

Produces: the row.

## Checks

- Negative first (`own-data-group.test.tsx`): disabled while scanning and while cleaning; a refused call shows the
  failure and keeps the size. Read-only settings do not disable it: the cache is not a setting.
- Positive: Clear calls `clearScanCache`, the size line shows the answer, the done line shows.
- `npx vitest run src/screens/settings/own-data-group.test.tsx`; lint; `check:texts`.
