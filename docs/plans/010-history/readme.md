# 010 — History: growth, the timeline and the analyzers

**Status:** 📝 draft · **Version:** 0.5.0 · **Date:** 2026-12-04 · **Modules:** core, store, engine, app/tauri, app/ui, sandbox,
e2e, docs

A one-file draft: the design in short, with the recommended decisions taken as agent's calls. Plans, steps and
`00-design.md` are written when the draft is approved.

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

| Kept              | What                                                                       | Size             | How long                         |
| ----------------- | -------------------------------------------------------------------------- | ---------------- | -------------------------------- |
| A **point**       | per scan: totals by category, module, app and top-level folder; the volume's used and free space | a few KB | every scan, for years |
| A **state**       | the folder tree of a scan (the cache file of plan 004)                     | a few MB         | thinned: the last two, then one a week for a month, one a month for a year — inside the footprint budget |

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

## Plans (after approval)

| #   | Plan              | What                                                            |
| --- | ----------------- | --------------------------------------------------------------- |
| 01  | Growth            | growth since the last point and "cleaned by you", on the badges (the points: plan 056) |
| 02  | States and thinning | not in 0.5.0: the retention policy inside the budget          |
| 03  | Comparing         | the merge pass, roll-up, attribution, "what came back"          |
| 04  | History screen    | the timeline charts, the comparison                             |
| 05  | Analyzers         | steady growth and "came back after a cleanup", with their rates |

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

## Agent's calls (to check)

1. **Points for ever, states thinned**: the full detail of old scans is given up to keep the disk clean.
2. **Files, not SQLite** (see plan 002, call 1); revisited only if the queries outgrow a merge pass.
3. **Claims are stored in the state**, so old states stay attributable.
4. **This plan is built after the first real modules**; its three requirements go into plan 004 now.
5. **Target version 0.5.0** (the user, 2026-12-04).
6. **Analyzers need at least three points** before they call anything a trend; their thresholds are data (rule 5).

## Conclusions

Not written yet.
