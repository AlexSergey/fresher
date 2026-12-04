# 056 — Points: each scan's totals, kept for later

**Status:** 📝 draft · **Version:** 0.3.0 · **Date:** 2026-12-04 · **Modules:** core, store, engine, docs

A one-file draft: the design in short, with the recommended decisions taken as agent's calls. Plans, steps and
`00-design.md` are written when the draft is approved.

## Intent

[`goal.md`](../../goal.md), section 5 ("who keeps growing") needs a past to compare with. The user (2026-12-04):
growth, charts and the analyzers move to 0.5.0 (plan [010](../010-history/readme.md)), 0.4.0 is Suggestions; 0.3.0
takes only the smallest part, so that by 0.5.0 the testers' Macs already hold weeks of points. The folder keeps its
old name ("growth since last scan") so links stay valid.

## Goals

1. Every scan of the full scope that the user started and that finished writes one **point**: totals by category,
   module, app and top-level folder, the volume's used and free space, the time, the app and catalogue versions.
2. Nothing is shown: no badge, no screen. The points are read by plan 010 in 0.5.0.
3. The points cost the disk almost nothing and stay inside the data folder's budget.

## Non-goals

- Any scan, read or write at start: a point is written only when a scan the user started finishes (goal.md,
  section 8).
- Growth, "cleaned by you", the timeline, charts, the leak detector: plan 010.
- Folder trees (states): plan 010.

## Design

- `fresher-core`: a `ScanPoint` with totals only, no path below the top-level folders of the home.
- `fresher-store`: `points.jsonl` in the data folder, private (`0600`), a header line with a format version, one line
  per point, appended like the cleanup journal (`journal/`); a size cap with rotation like the journal's, so the
  file never threatens the 50 MB budget (a point is a few KB: about a thousand scans per MB).
- `fresher-engine`: after a full-scope scan finishes, builds the point from the report it already holds and asks the
  store to append it. A failure to write is logged and never fails the scan.
- A narrower scope writes no point (its totals would not compare). Ignored categories and items are left out of the
  totals.
- Docs: `privacy.md` (what a point holds: names of categories, apps and top-level folders, sizes, a time — no deeper
  paths), `architecture/` (store, data flow), the changelog line ("Fresher now remembers each scan's totals, for the
  history coming later").
- Tests: store round-trip, rotation, `0600`, a broken line is skipped; engine: a full scan writes one point, a narrow
  one none, a write failure does not fail the scan; e2e on a fixture home.

## Plans (after approval)

| #   | Plan          | What                                                                   |
| --- | ------------- | ---------------------------------------------------------------------- |
| 01  | The point     | `ScanPoint`, `points.jsonl` in the store, the engine writes it         |
| 02  | Docs          | privacy, architecture, changelog, the plan's conclusions               |

## Ideas this touches

[Storage history](../../ideas/storage-history.md), the [storage leak detector](../../ideas/storage-leak-detector.md)
and the [cleanup guardian](../../ideas/cleanup-guardian.md): all read these points in plan 010.

## Decisions

- 2026-12-04, the user: only the point in 0.3.0; growth, charts and analyzers go to 0.5.0 (plan 010); 0.4.0 is
  Suggestions.

## Agent's calls (to check)

1. **Totals only, no folder trees**: categories, modules, apps, top-level folders, volume used and free.
2. **Only a finished full-scope scan writes a point**; a cancelled or narrower scan writes none.
3. **Nothing in the UI** in 0.3.0, not even a count of points.
4. **The file is the app's own data**: its size counts in the footprint, and clearing the app's own data (deferred
   `own-data-clearing`) removes it with the rest.
5. **Each point carries the catalogue version**, so 0.5.0 can refuse to compare a category whose rules changed.

## Conclusions

Not written yet.
