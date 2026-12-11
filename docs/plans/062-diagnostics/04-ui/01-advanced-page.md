# 062/04/01 — The IPC calls and the Advanced page

**Status:** ✔️ done · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** app/ui

## What

- `ipc/index.ts`: `COMMANDS` and the typed calls `getDiagnostics`, `recordSessionLog(on)`, `prepareReport(paths)`,
  `saveReport(id)`, `getPreviousExit`, `clearScanCache`; `ipc/mock.ts` and `e2e/core-mock.ts` answer them.
- `state/navigation.ts`: `SettingsPage` kind `advanced`; the sidebar lists it after Updates; `settings-page.tsx`
  its title and part.
- `screens/settings/advanced/`: `advanced-group.tsx` (the page's line and its groups), `this-mac-group.tsx`,
  `access-group.tsx` (the capability rows, linking to the Permissions page), `last-scan-group.tsx` (the outcome
  line, the counts, the phase tiles and the walk's share bar from `design/data`), `problems-group.tsx` (rows through
  `product/problem-text`, the code muted, the dropped line), `session-log-group.tsx` (the switch and the lines
  count), `report-group.tsx` (the text and the **Save a report…** button; the dialog comes in 04/02).
  `use-diagnostics.ts` reads `getDiagnostics` when the page opens and after the switch; the page reads only memory.
- The texts of the design as `ui.screen.settings.advanced.*` keys; the search of Settings finds the page by them.
- Gallery stories: the page before a scan, after one with problems, recording.

## Interfaces

Produces: the page and the IPC calls for 04/02 and 04/03.

## Checks

- Negative first (`*.test.tsx`): no scan shows "No scan yet in this session." and no tiles; no problems shows its
  line; a refused `getDiagnostics` shows the error state, not a blank page; the switch is disabled while its call
  runs.
- Positive: the stats render as the design's tiles with seconds; a problem shows its text and code; the switch calls
  `recordSessionLog(true)` and shows the new count; the sidebar opens the page; `ipc/index.test.ts` covers each call.
- `npx vitest run src/screens/settings src/ipc`; `npm run lint --workspace app/ui`; `npm run check:texts`.
