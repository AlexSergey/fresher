# 062/04 — The Advanced page, the report dialog and Clear the scan cache

**Status:** ✔️ done · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** app/ui

## Goal

Settings → Advanced, Save a report… with its preview, the notice after an unexpected exit, and the Clear row of
"Your Fresher data", as the design lays them out. Design: [`../00-design.md`](../00-design.md), "The UI".

## Steps

| #   | Step                                                                     | Status      | Modules | Runs                                                       |
| --- | ------------------------------------------------------------------------ | ----------- | ------- | ---------------------------------------------------------- |
| 01  | [The IPC calls and the Advanced page](./01-advanced-page.md)             | ✔️ done    | app/ui  | lane D, after 01/02 (the types); on the mock, parallel with 01/03, 02/02 and 03/* |
| 02  | [The report dialog and the notice after an unexpected exit](./02-report-dialog.md) | ✔️ done | app/ui | after 04/01; parallel with 04/03                  |
| 03  | [Clear the scan cache in "Your Fresher data"](./03-clear-cache-row.md)   | ✔️ done | app/ui  | after 04/01; parallel with 04/02                           |

04/01 adds every IPC call and mock answer, so 02 and 03 touch neither `ipc/index.ts` nor `ipc/mock.ts`. Each step
adds its own keys to `locales/en.json` in its own block; the two parallel steps merge that file by hand.

## Conclusions

Built on 2026-12-11 (`d71df30b`, `bf78ddee`, `d9fc5b51`), then one fix round (`a4bd655b`). The dialog's state lives
in a part mounted only while it is open, so each opening starts a fresh report session and the effect only fetches.
`report-gone` is a case of its own in the dialog: it prepares the report again. The Advanced page shows a scan's
fallback as its kind alone. The notice after an unexpected exit has Dismiss in its body. Clear the scan cache has no
confirming dialog (the design's call 11), and its row is refused with a message while a scan or a cleanup runs.
