# 056 — What grew since the last scan

**Status:** 📝 draft · **Version:** 0.3.0 · **Date:** 2026-11-30 · **Modules:** core, store, engine, app/tauri,
app/ui, sandbox, e2e, docs

A one-file draft: the design in short, with the recommended decisions taken as agent's calls. Plans, steps and
`00-design.md` are written when the draft is approved.

## Intent

[`goal.md`](../../goal.md), section 5 ("who keeps growing"), in its smallest useful form for 0.3.0 (the user,
2026-11-30). It is the first plan of draft [010](../010-history/readme.md) ("Points" and growth since the last scan);
010 keeps the timeline, the states and the comparison of any two dates.

## Goals

1. Every scan the user finishes writes one **point**: totals by category, module, app and top-level folder, and the
   volume's used and free space.
2. After a scan, the overview and each module show what grew and what shrank since the previous point: "+4.2 GB since
   3 Dec".
3. Space freed by Fresher's own cleanups between the two scans is not shown as shrinking by itself: "cleaned by you".

## Non-goals

- Any scan, read or restore at start: a point is read only when a scan the user started finishes (goal.md, section 8:
  it does only what the user asks).
- The timeline, the thinning of states and folder-level comparison: plan 010.
- Notifications or a growth alert outside the app.

## Design

- `fresher-store`: `points.jsonl` in the data folder, private (`0600`), a header line with a format version, one line
  per finished scan of the full scope; rotated at a size cap like the cleanup journal. A scan of a narrower scope
  writes no point (its totals would not compare).
- `fresher-core`: a `ScanPoint` (totals only, no paths below the top-level folders) and a `Growth` (the difference of
  two points per key, with the date of the older one); computed by the engine after a scan from the last point and
  the cleanup journal's entries between them.
- The UI shows a small "+4.2 GB since 3 Dec" beside a category's and a module's size, nothing below a threshold
  (100 MB) to keep the screen calm; a first scan shows nothing.
- A category whose rules changed between the versions of the two points shows no growth (its key carries the
  catalogue version).
- Ignored categories and items write no totals; restoring one starts them again.
- Sandbox: a world scanned twice with growth in between; e2e on the badges.

## Plans (after approval)

| #   | Plan          | What                                                                     |
| --- | ------------- | ------------------------------------------------------------------------ |
| 01  | The point     | `ScanPoint`, `points.jsonl` in the store, written after a full scan      |
| 02  | The growth    | the difference, the journal's cleaned part, the engine's answer          |
| 03  | The screen    | the badges on the overview and the modules, e2e, gallery                 |
| 04  | Docs and walk | architecture (store, data flow), privacy restriction, test cases, walk   |

## Ideas this touches

[Storage history](../../ideas/storage-history.md) (its first step), the
[storage leak detector](../../ideas/storage-leak-detector.md) and the
[cleanup guardian](../../ideas/cleanup-guardian.md) (both read these points later).

## Decisions

None yet.

## Agent's calls (to check)

1. **Points only, no folder trees**: a few kilobytes per scan; the comparison stops at categories, apps and top-level
   folders.
2. **Only full-scope scans write a point.**
3. **A threshold of 100 MB** before a growth is shown.
4. **The "cleaned by you" part comes from the cleanup journal**, so a cleanup never looks like the disk shrinking.
5. **Plan 010 stays a draft** for the rest, its plan 01 taken by this plan.

## Conclusions

Not written yet.
