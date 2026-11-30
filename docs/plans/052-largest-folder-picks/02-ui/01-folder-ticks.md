# 052/02/01 — The Folders row ticks

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** app/ui, e2e

`FolderRow` takes `checked` and `onToggle` (`product/folder-row/`), a withheld row says why; `FoldersList` ticks
through the screen's `useOwnPick`; the selection's summary counts a pick inside another pick once
(`state/selection-summary.ts`); the rule line's words. Tests first, negative first (a withheld row has no checkbox and
says why; a pick inside a pick adds nothing), then the tick, the selection bar, Review. The e2e mock and the Largest
flows, the gallery baselines of the Folders rows retaken. Checks: the affected vitest files, `npm run test:e2e` of
Largest, the gallery.
