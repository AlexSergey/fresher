# An uninstall after a stopped clean of the app's folder shows too little

**Status:** open · **Updated:** 2026-12-23

## Symptom

A cleanup stopped part way through an app's folder (its caches, say), and the app is uninstalled before the next scan:
the folder counts as nothing, the app's size is a lower bound ("1 GB+", "Not all of it is counted, so the real size may
be bigger."), and the uninstall can move more to the Trash than it shows. The lists and the uninstall's reason print
that lower bound as they print any partial size. A scan gives the true size.

After a stop in an item of several paths, its untouched parts are held back from a cleanup too until a new scan, with
the reason "It was written to after the scan", though nothing wrote to them.

## Cause

The size of the folder is not known after a partial removal, and only the app's bundle is measured again for the list and
the plan: the other parts take their sizes from the last scan's state. Such a part counts as zero with
`Completeness::Partial`, too small rather than too large. So that the uninstall is not skipped as `Grown`, the cleaner
tells growth from the size before (`PlanItem::growth_base`): up to that size and the margin can go, more than is shown.

## What was tried

Refusing the whole uninstall until a scan: a user who stopped a cache delete could not uninstall the app.

## Options left

- Measure those parts again when the uninstall is prepared: the true size, and no `growth_base`. Agreed and
  postponed: [`../deferred/uninstall-measures-parts-again.md`](../deferred/uninstall-measures-parts-again.md).
