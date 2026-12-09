# 061/02/01 — Swap in use and a pending macOS update

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-09 · **Modules:** core, system, engine, testing

## What

- `fresher-system` reads swap in use (`vm.swapusage`) behind a port, mocked in tests.
- A pending update from the Update volume's and Preboot's sizes the map already measures (plan 012), over a threshold.
- An engine source turns both into `Holder` insights with their place texts; no network, no root.

## Interfaces

Produces: the swap port, the two insights.

## Checks

Unit tests with a mocked port and map figures; checked on the user's Mac by hand (`sysctl vm.swapusage`, Storage settings).
