# 032/03 — The screen

**Status:** ✔️ done · **Version:** 0.1.0 · **Date:** 2026-11-22 · **Modules:** app/ui

What the user sees of an insight: the section **Described, not cleaned** on the scan screen with one card per
insight, and the insight's own screen with each part's command and Copy. Generic: nothing in the UI names Docker. The
design: [`../00-design.md`](../00-design.md), section 7.

## Steps

| #   | Step                                                          | Status      | Shared files                                                                                       |
| --- | ------------------------------------------------------------- | ----------- | -------------------------------------------------------------------------------------------------- |
| 01  | [The card, the section and the insight screen](./01-card-and-screen.md) | ✔️ done                    | `app/ui/src/screens/scan/scan-screen.tsx`, `app/ui/src/state/navigation.ts`, `app/ui/src/screens/{screen-stack,app-frame,frame-sidebar}.tsx`, `app/ui/src/locales/en.json`, `app/ui/src/gallery/registry.ts` |

## Conclusions

Done with the plan on 2026-11-27: built, shipped in 0.1.0 and covered by its release run by hand. What was
built and what is still open: the plan's [conclusions](../readme.md#conclusions).
