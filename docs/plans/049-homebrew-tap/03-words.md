# 049/03 — The words

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** site, docs

## Files

- `README.md` — the brew line in the Install block.
- `site/index.html`, `site/styles.css` — the brew line loses its "soon" mark (and the mark's style).
- `docs/release.md` — "Homebrew": what the job does, the one-time setup, how to fix the tap by hand; the principle
  "one official place" names the tap; step 10 no longer points at the deferred README items.
- `docs/quality.md` — the workflow's rows; Homebrew on the runner as the second unpinned tool.
- `docs/dependencies.md` — Homebrew in CI, and the deploy key.
- `docs/deferred/readme-at-release.md` — removed, with its row: the package manager's line is written.

## Done when

`npm run check:readme` and the site's tests pass; prettier leaves the files unchanged.
