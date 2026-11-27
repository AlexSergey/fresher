# The user's review of 2026-11-27

**Agreed:** 2026-11-27, by the user ("work autonomously with subagents, take the recommended decisions"; the walks
of 043 and 044 were already deferred) · **Due at:** the user's next session

## What is postponed

The walk of plan [045](../plans/045-uninstall-everything/readme.md), step
[04/02](../plans/045-uninstall-everything/04-docs-and-walk/02-walk.md). Steps 01/01 to 04/01 are built on
`feat/045-uninstall-everything`, each reviewed, the whole branch reviewed and its fix wave reviewed. The branch is
merged after the walk passes and the conclusions are written. When the user has looked at it, this file and its row
go.

## The walk

The step's four parts, in order: the sandbox (`npm run dev:sandbox -- uninstall`, EV-01 to EV-04 of
[`../test-cases/uninstall-everything.md`](../test-cases/uninstall-everything.md)); a development run on the real home
(the newer copy in `/Applications` is offered; both rows' sizes; the older copy's line); a local release build with the
two real copies (EV-05, EV-06: everything on the newer copy, Put back, then "Remove this copy" on the older one, Put
back — the app's data in a backup first); `ls -ldO /Applications` and `id -G` noted before and after.

## Rulings worth a second look

Taken while building, without the user; the full list is in the plan's conclusions.

- The parent's `sunlnk` flag no longer counts as a lock; the entry's own `sunlnk` still protects it. Whether macOS
  lets an app out of `/Applications` with that flag is proved only by this walk (the sandbox cannot make a root-owned
  folder).
- The carrier's Everything takes the shared data, the other copy's bundle and that copy's launch agent, all in one
  item, listed and put back together. While another copy cannot be removed, the shared data stays.
- A part kept for another reason (a link, an incomplete scan) still counts on the older copy's row: a known issue.
- The row's open action is a button named by the row's text, not "Open {app}"; both copies' buttons read "Uninstall
  {app}…".
- The bar of the dialog sums its "more" segment in the UI; it shows the choice's kinds, also those left out.
- The scan keeps an app's small Library files: the first scan after updating reads the whole disk once. The peak
  memory of the budget run was over the bar on a busy machine, before and after the change.
- The mockup's "Not used for" filter is not a decision; the built filter stays.
