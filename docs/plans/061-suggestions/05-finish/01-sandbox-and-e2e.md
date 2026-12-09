# 061/05/01 — The case file suggestions.toml and the e2e

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-09 · **Modules:** sandbox, e2e, fixtures

## What

- `fixtures/sandboxes/suggestions.toml` with every section: an open app, a download running, a held-back item, a locked and an administrator's item, Docker described, swap and a pending update mocked, the user-data holders.
- `EXPECTED.md` for the walk; the e2e of the whole screen; the visual baselines.

## Interfaces

Produces: the case file and its walk list.

## Checks

`npm run dev:sandbox -- suggestions`; the e2e suite; `npm run pre-push`.
