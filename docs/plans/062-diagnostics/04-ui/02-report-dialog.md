# 062/04/02 — The report dialog and the notice after an unexpected exit

**Status:** ✔️ done · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** app/ui

## What

- `screens/settings/advanced/report-dialog.tsx`: `Dialog` "Your report": the text in a scrolling monospace block
  (selectable, focusable for the keyboard), the switch "Include paths in your home folder" (off), **Cancel** and
  **Save…**. Opening and switching call `prepareReport`; Save calls `saveReport(id)` with the id of the text on
  screen; `saved` closes the dialog with the toast "Report saved."; `cancelled` keeps it open; a refusal shows its
  text in the dialog.
- `report-group.tsx` opens it.
- `screens/unexpected-exit-notice.tsx`: the app frame asks `getPreviousExit` once; for `unexpected`, a
  `design/feedback/notice` above the first screen with the design's sentence, **Save a report…** (the same dialog) and
  **Dismiss**; gone for the rest of the launch once dismissed.
- Gallery stories: the dialog with paths left out and in; the notice.

## Interfaces

Produces: the dialog and the notice.

## Checks

- Negative first: `first` and `clean` show no notice; Save before the preview arrived is disabled; a switch turned
  while a preview is coming shows only the last answer's text and saves its id; `cancelled` shows no toast.
- Positive: the dialog shows the mock's whole text; the switch asks `prepareReport('in-home')`; Save sends the shown
  id; the notice's Save opens the dialog; Dismiss hides it; focus returns to the button that opened the dialog.
- `npx vitest run src/screens/settings/advanced src/screens/unexpected-exit-notice.test.tsx`; lint; `check:texts`.
