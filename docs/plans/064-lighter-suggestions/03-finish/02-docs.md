# 064/03/02 — The docs

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** docs

## What

- `docs/architecture/README.md`: "Suggestions" (the zero lines, `notable`, the threshold) and the screen's entry (tabs, legend, fold).
- `docs/test-cases/suggestions.md`: SU-01 to SU-06 walk the tabs; the fold, the threshold's setting and a zero line join the case they belong to or a new SU-07.
- `docs/testing.md`: the flows and `suggestions.toml`. `docs/changelog.md`, Unreleased: for the people who use the app.
- `docs/ideas/simpler-words-and-screens.md` and the plan's readme: what was built; the conclusions.

## What was changed

- `docs/architecture/README.md`: "Suggestions" (the zero lines, the notable lines, the threshold) and the screen's entry
  (the tabs, the legend, the fold); after the final review, what a new scan forgets, which tab stays open, the settings
  asked for when a category is ignored, and where a left-out count shows.
- `docs/test-cases/suggestions.md`: SU-01 walks the tabs, and SU-07 is new (the fold, the threshold, the download that takes
  nothing); after the final review, the two switches in the setup, SU-02 and SU-03 corrected and SU-07 as numbered steps.
  `docs/test-cases/README.md`: the file's row and SU-07's.
- `docs/testing.md`: the flows, `suggestions.toml` and the case key `line`. `docs/changelog.md`, Unreleased.
- `docs/known-issues/`: a flaky WebKit test, and a removed finding that stays in the selection after an uninstall.
- `docs/ideas/simpler-words-and-screens.md`, `docs/plans/README.md`, `00-design.md` and the readmes of the plan.

## Checks

- `npx prettier --check` on the touched files, `npm run check:readme`, `npm run check:typos`.
