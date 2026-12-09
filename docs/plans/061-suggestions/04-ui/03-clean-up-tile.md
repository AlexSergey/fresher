# 061/04/03 — Clean up keeps only what can be cleaned

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-09 · **Modules:** app/ui

## What

- Clean up drops the left-out, cannot-remove and described sections; under the groups, "Not for Fresher to tick" and the tile "{n} suggestions" with its bar and "Open Suggestions".
- The partial-scan notice stays one line; the folders macOS kept closed become a step tile.

## Interfaces

Produces: the slimmer screen.

## Checks

Scan screen unit tests; e2e of the tile and its link.
