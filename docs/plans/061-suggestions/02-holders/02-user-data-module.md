# 061/02/02 — The module user-data: Photos, Mail, Messages

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-09 · **Modules:** modules, core, testing, sandbox, docs

## What

- A module `fresher-module-user-data` (group: your files): the Photos library, Mail's attachments, Messages' attachments, each over 1 GB, as `Holder` insights with their places; never a finding.
- Needs Full Disk Access; without it nothing is shown and coverage says why.
- Its rows in the categories' catalogue; a sandbox case file of its own; the paths and the places' wording checked on the user's Mac first.

## Interfaces

Produces: the module and its case file.

## Checks

Module tests on fixture trees (under the floor, over it, no access); the contract test; `npm run dev:sandbox -- user-data`.
