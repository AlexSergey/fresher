# 049/02 — The workflow

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** ci

## Files

- `.github/workflows/homebrew.yml` — on a published release and by hand with a version; jobs `cask` (macOS: the
  checks, the cask, `brew style` and `brew audit --cask --online`) and `publish` (Linux, environment `homebrew`: the
  push to `AlexSergey/homebrew-tap` with the deploy key `HOMEBREW_TAP_KEY`). See
  [`00-design.md`](./00-design.md), "How it is built".

## Done when

`actionlint` passes; the first real run is step 04.
