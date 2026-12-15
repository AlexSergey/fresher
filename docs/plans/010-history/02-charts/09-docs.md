# 010/02/09 — The docs and the test cases

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-15 · **Modules:** docs

Design: [`readme.md`](./readme.md). Read the code as built, not the design, where they differ, and say so in the
conclusions. English only, plain words ([`../../../writing.md`](../../../writing.md)), lines of about 120.

## What

- `docs/architecture/README.md`:
  - "Data", "Scan points": `PastPoint` now carries the outcome, the volume and the apps' names; the file is read at a
    scan's end (part 01) and when History's tab Disk over time opens or a pair is chosen; nothing else reads it.
  - "### Growth": `growth::change` and the shared predicates; "### History" after it: the timeline (links, tiles, the
    newest unbroken run), the pair, the comparison and its notes, what is hidden now, `get_history`, `compare_scans`.
  - "UI": the tabs of History, `TimelineChart` in the design system (hand-made SVG, no library), the `moment` argument.
- `docs/restrictions/privacy.md`: the rule of `points.jsonl` says when it is read (a scan's end, History's tab, a
  chosen pair) and that no path crosses the IPC.
- `docs/goal.md`, section 5: one sentence: History shows the used space and the categories over time, and compares any
  two scans, joining only scans it can compare.
- `docs/changelog.md`, Unreleased, a part "### Your disk over time" for the people who use the app: the tab, the chart
  and what a dot, a line and a dashed line mean, the category tiles, comparing two scans (more and less, what was
  cleaned in between), that scans of 0.4 and older give the used space and folders only, that Fresher never draws a
  value it did not measure.
- `docs/test-cases/history.md`, its row in `docs/test-cases/README.md` and its cases in the results table (`—` for the
  past releases):
  - **HI-01 The disk over time in a sandbox**: `rm -rf sandbox/history && npm run dev:sandbox -- history`; open History
    before scanning: four dots, the dashed line, the mark; scan; open History again: five dots, the tile of App caches.
  - **HI-02 Two scans compared**: the default pair (the newest and its reference); choose the oldest as From:
    Recordings grew, Archive shrank, App caches grew; Drafts and Interviews are not there; the notes.
  - **HI-03 The cleanups tab**: switch to Cleanups, open a cleanup, go back: the Cleanups tab is shown.
  - **HI-04 Ignore and restore**: ignore the folder Archive (Largest, or Settings); open History: Archive is not in the
    comparison. Restore it; open History again: it is back.
  - **HI-05 A real Mac**: History on a home with points of 0.4 and 0.5: is each dot and line true, does the comparison
    of a week ago say what you remember doing, is 14 days the right gap, are 12 tiles enough?
- `docs/ideas/storage-history.md`, `storage-leak-detector.md`, `cleanup-guardian.md`: what is built now.
- `docs/plans/010-history/`: the step statuses and `02-charts/readme.md`'s status line; a "## Conclusions" in
  `02-charts/readme.md` (built, measured: the reading and comparing times of step 04; where the code differs from the
  design; what the reviews found; left for the walk); in `readme.md` the plan's row and a walk section "### The walk of
  the charts" (HI-01 to HI-05, and the agent's calls of `02-charts/readme.md` to confirm or overrule).
- `docs/plans/README.md`: the 0.5.0 roadmap's line 3 says the mockup round was skipped in autonomous mode.

## Checks

`npx prettier --check` on the touched files, `npm run check:readme`, `npm run check:typos`, `npm run check:texts`;
every link resolves; no product is named as an inspiration.

Commit: `docs(docs): the disk over time and two scans compared`
