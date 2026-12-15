# 010 — History: growth, the timeline and the analyzers

**Status:** 🔨 in progress · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** core, store, engine, modules,
app/tauri, app/ui, testing, sandbox, e2e, docs

Approved by the user on 2026-12-14. Below is the draft of the whole plan as approved. The parts are designed one at a
time, in the order of the 0.5.0 roadmap ([`../README.md`](../README.md)): [`00-design.md`](./00-design.md) holds part 01,
growth, in full, and where the two differ the design wins.

## Intent

[`goal.md`](../../goal.md), section 5: every scan is remembered, and the next one shows which apps and categories grew,
by how much and since when — "an app that keeps accumulating junk is named, not guessed". The plan itself can wait for
the first modules, but its data shape constrains the cache of plan [004](../004-fast-scan/readme.md), so it is drafted
now.

The user (2026-12-04): this plan is the 0.5.0 stage, "growth brought to a finish, with charts and analyzers". Plan
[056](../056-growth-since-last-scan/readme.md) writes the points from 0.3.0 on, so the history starts before this
plan ships; 0.4.0 is Suggestions.

## Goals

1. After every scan: what grew and what shrank since the last one, by category and by app.
2. A timeline of the disk over weeks and months.
3. Any two remembered states can be compared, down to folders where the detail is still kept.
4. History costs the disk almost nothing.
5. **Charts**: the disk and each category over time, from the points.
6. **Analyzers** read the history: what keeps growing scan after scan ([storage leak
   detector](../../ideas/storage-leak-detector.md)), what came back after a cleanup ([cleanup
   guardian](../../ideas/cleanup-guardian.md)); each finding says what and how fast, never acts.

## Non-goals

- Scans in the background: history has points only where the user scanned, and the timeline says so.

## Design

### Two kinds of memory

| Kept        | What                                                                                             | Size     | How long                                                                                                 |
| ----------- | ------------------------------------------------------------------------------------------------ | -------- | -------------------------------------------------------------------------------------------------------- |
| A **point** | per scan: totals by category, module, app and top-level folder; the volume's used and free space | a few KB | every scan, for years                                                                                    |
| A **state** | the folder tree of a scan (the cache file of plan 004)                                           | a few MB | thinned: the last two, then one a week for a month, one a month for a year — inside the footprint budget |

Timelines and "who grew" need only points, so they work for the whole history. Folder-level comparison needs two
states, so it works for the dates where a state is still kept; elsewhere the comparison stops at categories and says so.

### Comparing

- Two states are stored in the same depth-first order, so comparing them is one merge pass: added, removed, changed,
  with the change rolled up to every folder above. No database is needed for it.
- Growth is attributed through the claims of the scan: the answer is "this app grew by 6 GB since 3 November", not
  "this folder grew".
- With the [cleanup journal](../008-safe-removal/readme.md): "cleaned on 3 November, 4 GB came back since" — the
  clearest sign of an app that keeps accumulating junk.
- The journal names every item a cleanup moved, so the comparison reports their space as cleaned by Fresher, and the
  growth of the Trash folders is attributed to no app ([plan 037](../037-trash/00-design.md), section 6).
- Ignored sections and items are not tracked ([ignore list](../005-settings/readme.md)); restoring one starts its
  history again.

### What this asks of plan 004

- The cache file records, per folder, the category that claimed it — so an old state stays attributable after rules
  change.
- How many states are kept is a policy of the store, not "two" fixed in the format.
- Each scan emits the totals a point needs.

### In the UI

Growth next to each category and app on the overview; a history screen with the timeline and its gaps; a comparison of
two dates.

## Plans

| #   | Plan                                          | Status         | What                                                                                         |
| --- | --------------------------------------------- | -------------- | -------------------------------------------------------------------------------------------- |
| 01  | [Growth](./01-growth/readme.md)               | 🔨 in progress | what grew since an earlier scan, and what the user cleaned, on Clean up and Apps; not walked |
| 02  | [Charts and two dates](./02-charts/readme.md) | 🔨 in progress | the disk and the categories over time on History, and two scans compared; built, not walked  |
| 03  | [Analyzers](./03-analyzers/readme.md)         | 🔨 in progress | "keeps growing" and "came back after a cleanup", with their rates; built, not walked         |
| 04  | States and folder comparison                  | ⏸ hold         | not in 0.5.0: folder trees, their retention, the merge pass, the comparison down to folders  |

Depends on plans 002, 003, 004 and, for "what came back", 008.

## Ideas this touches

[Storage history](../../ideas/storage-history.md) (becomes this plan),
[snapshots and watch mode](../../ideas/architecture/snapshots-and-watch-mode.md) (proposed decision 10), the
[storage leak detector](../../ideas/storage-leak-detector.md) and the
[cleanup guardian](../../ideas/cleanup-guardian.md) (both read this history later), the
[external drive analyzer](../../ideas/external-drive-analyzer.md) (history per volume).

## Decisions

- 2026-12-04, the user: 0.5.0, with charts and analyzers; the points are written from 0.3.0 by plan 056.
- 2026-12-04, the user: every growth is labelled in plain words by what grows (an app such as Claude, caches, a
  category), never by a bare path.
- 2026-12-14, the user: the scope of 0.5.0. Growth, the charts, the comparison of two dates and the analyzers read the
  **points** only: categories, modules, apps and top-level folders. **States (folder trees) and the comparison down to
  folders are out of 0.5.0**: a state of the user's home takes 6 MB, so the about 18 states of "Two kinds of memory" would take
  about 108 MB against the 50 MB budget of the app's data. The sections above that need states wait for a later plan.
- 2026-12-14, the user: each point also keeps the **macOS version**, so growth across a system update can be named.
- 2026-12-14, the user (translated): "start the implementation, work autonomously, take the recommended decisions".
- 2026-12-15, the user (translated): "start the implementation, work autonomously, take the recommended decisions":
  part 02 is designed in [`02-charts/readme.md`](./02-charts/readme.md) without a mockup round, its variant chosen by
  the agent (its call 1).

## Agent's calls (to check)

Those of part 01 are in [`00-design.md`](./00-design.md). Of the draft:

1. **Points for ever, states thinned**: the full detail of old scans is given up to keep the disk clean.
2. **Files, not SQLite** (see plan 002, call 1); revisited only if the queries outgrow a merge pass.
3. **Claims are stored in the state**, so old states stay attributable.
4. **This plan is built after the first real modules**; its three requirements go into plan 004 now.
5. **Target version 0.5.0** (the user, 2026-12-04).
6. **Analyzers need at least three points** before they call anything a trend; their thresholds are data (rule 5).

## Conclusions

Part 01, growth, is built (2026-12-14, on `feat/010-history`); its conclusions are in
[`01-growth/readme.md`](./01-growth/readme.md#conclusions). It was merged into `main` before the user's walk, at the
user's word (2026-12-14); the walk is below. Part 02, the charts and two dates, is built
(2026-12-15, on `feat/010-charts`, conclusions in [`02-charts/readme.md`](./02-charts/readme.md#conclusions)) and was
merged into `main` before the user's walk, at the user's word (2026-12-15). Both walks are deferred to one sitting
before the 0.5.0 release ([deferred](../../deferred/walks-before-0.5.0.md)). The analyzers (part 03) are built
(2026-12-15, on `feat/010-analyzers`, conclusions in [`03-analyzers/readme.md`](./03-analyzers/readme.md#conclusions))
and were merged into `main` before the user's walk, at the user's word (2026-12-15); their walk joins the others, so the
plan stays in progress.

### The walk of growth

1. `rm -rf sandbox/growth && npm run dev:sandbox -- growth`, with `EXPECTED.md`:
   [GR-01 to GR-04](../../test-cases/growth.md).
2. A real scan, and another a day later: GR-05. Is each line true? Is 100 MB the right threshold?
3. The agent's calls of [`00-design.md`](./00-design.md#agents-calls-to-check), to confirm or overrule.

### The walk of the charts

1. `rm -rf sandbox/history && npm run dev:sandbox -- history`, with `EXPECTED.md`:
   [HI-01 to HI-04](../../test-cases/history.md).
2. A real scan on a home with older points: HI-05. Is each dot and line true? Is 14 days the right gap, are 12 tiles
   enough?
3. The agent's calls of [`02-charts/readme.md`](./02-charts/readme.md#agents-calls-to-check), to confirm or overrule; the
   ones made while building (18 to 21) are new.

### The walk of the analyzers

1. `rm -rf sandbox/history && npm run dev:sandbox -- history`, with `EXPECTED.md`:
   [HI-06 and HI-07](../../test-cases/history.md); HI-02 and HI-03 now also say what the sandbox's own cleanup adds.
2. A real Mac with three scans a few days apart: HI-08. Is each finding true? Are 3 scans, 3 days, 100 MB and 6
   findings right?
3. The agent's calls of [`03-analyzers/readme.md`](./03-analyzers/readme.md#agents-calls-to-check), to confirm or
   overrule; 19 to 21 were made while building.
