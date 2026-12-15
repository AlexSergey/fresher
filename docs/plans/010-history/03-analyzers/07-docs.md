# 010/03/07 — The docs and the test cases

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-15 · **Modules:** docs

Design: [`readme.md`](./readme.md). Read the code as built, not the design, where they differ, and say so in the
conclusions. English only, plain words ([`../../../writing.md`](../../../writing.md)), lines of about 120, no product
named as an inspiration.

## What

- `docs/architecture/README.md`, "### History": a paragraph on the findings: `history::findings` (`findings.rs`), the
  two patterns and their rules (the run of at least 3 scans over 3 days, every step grown, ending at the newest scan;
  came back from the first scan after the cleanup), one finding per subject, the order and the limit, the numbers of
  `HistoryRules::DEFAULT` (`run`, `span`, `least`, `findings`); the engine's `cleanups_since`; that `get_history` now
  reads the journal's cleanups since the oldest kept scan, and that no path crosses the IPC.
- `docs/restrictions/privacy.md`: where the journal's reading is listed (or beside the rule of `points.jsonl`): it is
  read when History's tab Disk over time opens, and only times, category ids and sizes leave it for the history.
- `docs/goal.md`, section 5: one sentence: History names what keeps growing scan after scan and what came back after a
  cleanup, with how fast, and acts on neither.
- `docs/changelog.md`, Unreleased, in "### Your disk over time": a bullet "**What keeps growing**": an app, a folder or a
  category that grew at each of your last scans (three at least, over three days at least) is named, with how much
  more and about how much a day; a category you cleaned with Fresher that takes more room again is named with what you
  cleaned and when; Fresher only tells, it removes nothing; a change it cannot compare is never a finding.
- `docs/test-cases/history.md`: HI-06, HI-07 and HI-08 as the design's section 11 words them; HI-02 amended ("You
  cleaned 2 GB with Fresher between these scans"); HI-03 notes that the sandbox already has one cleanup, so History
  shows two after it. `docs/test-cases/README.md`: their rows in the results table (`—` for the past releases) and the
  file's line in the list of files if its words name what History covers.
- `docs/ideas/storage-leak-detector.md`, `docs/ideas/cleanup-guardian.md`: "Built (plan 010, analyzers)": what is built
  now, and what stays the idea (file counts, temp folders whose process is gone, a maintenance list, suggestions);
  their rows in `docs/ideas/README.md` if they say "not designed yet".
- `docs/plans/010-history/03-analyzers/`: the step statuses (✔️ done) and the readme's status line; a "## Conclusions" in
  `readme.md` (built, measured: `get_history` with the journal from step 03; where the code differs from the design;
  what the reviews found; left for the walk); the agent's calls made while building, numbered after 18.
- `docs/plans/010-history/readme.md`: row 03's status and words; the "Conclusions" say part 03 is built and merged
  before the walk; a walk section "### The walk of the analyzers" (HI-06 to HI-08 with the sandbox command, and the
  agent's calls of `03-analyzers/readme.md` to confirm or overrule).
- `docs/deferred/walks-before-0.5.0.md`: the walk of part 03 joins those of 064 and parts 01 and 02.
- `docs/plans/README.md`: the 0.5.0 roadmap's line 4 says the analyzers are built (autonomous mode).

## Checks

`npx prettier --check` on the touched files, `npm run check:readme`, `npm run check:typos`, `npm run check:texts`;
every link resolves.

Commit: `docs(docs): what keeps growing and what came back after a cleanup`
