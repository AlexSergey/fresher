# An older copy's row still counts a shared part kept for another reason

**Status:** open · **Updated:** 2026-11-27

## Symptom

With two copies of one app (the same bundle id at two paths), the row of the copy macOS does not open leaves the data
the copies share out of its size (plan [045](../plans/045-uninstall-everything/readme.md)). A shared part that is kept
for an earlier reason is still counted on that row too, so its size shows on both rows: a container or group
container while other apps' data is not allowed (`NeedsPermission`), a link, a part the scan did not read in full, an
ignored path, or every part while the installed list is incomplete (`Shared`). The page of that copy lists the part
with that reason, not "Another copy of this app uses it". Nothing is removed wrongly: a kept part never goes.

## Cause

`footprint::kept` (`crates/engine/src/apps/footprint.rs`) gives each part the first reason that holds, in the design's
order (`Shared`, `TeamShared`, `Link`, `NeedsPermission`, `NotScanned`, `Ignored`, then `SharedWithCopy`), and the row
(`list::summary`) and the page (`page.rs`) leave out only the parts whose reason is `SharedWithCopy`.

## What was tried

Nothing yet: the order was kept because the earlier reasons tell the user more (what to allow, what was not read),
and a kept part is safe whatever its reason.

## Options left

- Filter the older copy's row and page on "shared with a copy" whatever the reason: compute the twin share apart from
  the reason, and keep the reason for the text.
- Put `SharedWithCopy` before the reasons that do not stop the part from being the carrier's (`NeedsPermission`,
  `NotScanned`, `Ignored`) on a non-carrier only.
