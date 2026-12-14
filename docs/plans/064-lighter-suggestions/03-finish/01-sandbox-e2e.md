# 064/03/01 — The sandbox and the end-to-end tests

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** sandbox, e2e, app/ui

## What

- `fixtures/sandboxes/suggestions.toml`: a threshold of 10 MB in its `[settings]`, so the files stay small on the disk; at least six
  held or left-out lines over it in one folding section and two or more small ones; a small and a large step; a zero line (a file that
  takes no blocks) that must not show. Files that were written with no `fill` take no blocks and would vanish now: give those
  that must show real bytes. The whole sandbox stays under about 200 MB on the disk. Regenerate the golden
  (`fixtures/golden/sandbox-suggestions.json`) the repository's way and read its diff.
- `crates/sandbox/src/expected.rs`: `EXPECTED.md` names the tab where a line shows, and says which lines are folded or not
  shown, when the case states them; keep it simple.
- Every other sandbox, golden or e2e test that relied on a zero line or on all the sections being on one page: fix the test's
  data or its steps, never weaken what it checks.
- `app/ui/e2e/`: the Suggestions helpers open a section's tab; the flows for tabs, legend, fold, the setting changing the
  fold with no scan, the keyboard and axe; the visual baselines of Suggestions, the sidebar, Clean up and Settings where they changed,
  each looked at as an image before it is kept. Only the intended images change.

## Checks

- `npm run sandbox:test`, `cargo nextest run -p fresher-sandbox -p fresher-e2e`, `npm run test:e2e:ui`.
