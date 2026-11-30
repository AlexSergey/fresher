# 051/02/01 — The menu on Largest's rows

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** app/ui, e2e

`app/ui/src/screens/use-largest-row-menu.ts` (new, with its test); `product/own-item-row` and `product/folder-row` take `menu` in place of `onReveal` (stories and tests follow); `screens/largest/{largest-screen,folders-list,browse-view}.tsx` pass the menu; the mock answers the new target; the e2e of Largest opens the menu; the gallery baselines of the changed rows retaken. Checks: the affected vitest files, `tsc`, eslint, the e2e spec.
