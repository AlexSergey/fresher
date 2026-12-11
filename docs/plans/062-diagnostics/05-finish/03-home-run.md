# 062/05/03 — The fast scan on the developer's home

**Status:** ✅ approved · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** docs

The user's run by hand with the release build, read-only. It does not block the squash-merge: its numbers are written
on `main` when it is done (`docs/workflow.md`, "a plan whose only open step is the user's run by hand").

## What

The checklist of [`fast-scan-home-run`](../../../deferred/fast-scan-home-run.md), with the Advanced page as the
source of most numbers (entries, phase timings, kind, fallback) and the report saved with paths left out as the
record:

1. `npm run build`; the first scan of the home: the Advanced page's numbers, peak memory from Activity Monitor, the
   two cache files' sizes and the data folder's size ("Your Fresher data").
2. Optionally the same at two threads per core.
3. A rescan after a minute and after a day of ordinary use: time, changed folders, fallback.
4. Quit and restart: a scan right after is a rescan of the cache, with its time.
5. Clones: the scan's allocated total against `du -sk` of the same roots.
6. Once after a reboot: a cold first scan, recorded with no target.
7. Clear the scan cache, then a scan: it reads every folder (a check of 062 itself).
8. Confirm or overrule the decisions of 2026-11-16 (the 10 s warm target, one thread per core, the tree-heap bar) and
   say whether a cold-scan target is wanted.

## Interfaces

Produces: the numbers in plan 004's conclusions (`docs/plans/004-fast-scan/readme.md`); the deferred item removed.

## Checks

The numbers written, no path among them; `fast-scan-home-run.md` and its row removed in the same change.
