# An item an uninstall removed can still be counted in Review

**Status:** fixed (fix(ui): an item an uninstall removed leaves the selection) · **Updated:** 2026-12-15

## Symptom

The user ticks an item, such as a file under "Held back" on Suggestions that lies in an app's folder, and then uninstalls
that app on the Apps screen before going to Review. The item went with the app, but the selection bar and Review can still
count it, with its size. Pressing Move to the Trash is then refused with "Item <n> is no longer in the list. Scan again to
see what is there now."; nothing is removed. Unticking the item, Deselect all or a new scan clears it.

## Cause

At the end of a cleanup the engine drops every finding at or below a path that went, an uninstalled app's parts among them,
and tells their ids with `findings-removed`. `state/reduce.ts` marks the overview stale and drops the finding pages, but does
not take the ids out of `CoreState.selection`. After a cleanup from Review it does not show, because the whole selection is
emptied (`cleanupEnded`); an uninstall picked nothing from the selection, so it keeps it.

## What was tried

Nothing. Found by reading the code in the final review of plan 064, not seen in the app. The guard is the core's: a plan
naming an id the results no longer hold is refused (`UnknownFinding`), so a removed item is never acted on.

## How it was fixed

The reducer takes the ids of `findings-removed` out of every part of the selection (`withoutRemoved` in
`state/selection.ts`): the ticked and brought findings, and the exclusions inside a category ticked whole, which stays
ticked. The other option, clearing the selection, was not taken.

## Options that were weighed

- Take the ids of `findings-removed` out of every part of the selection in the reducer: the ticked and brought findings,
  and the findings ticked off inside a whole category.
- Clear the selection after an uninstall too. Simpler, but it loses picks that have nothing to do with the app.
