# 056 — Points: each scan's totals, kept for later

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-04 · **Modules:** core, store, engine, app/tauri
(composition only), e2e, docs

Drafted and approved on 2026-12-04; designed the same day from a read of the code on `feat/056-points`. The design,
its decisions and its new agent's calls: [`00-design.md`](./00-design.md). Below is the draft as approved.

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
  per point, appended like the cleanup journal (`journal/`); a hard limit of 1 MiB, the oldest points dropped first (rewritten
  atomically), so the file never threatens the 50 MB budget.
- `fresher-engine`: after a full-scope scan finishes, builds the point from the report it already holds and asks the
  store to append it. A failure to write is logged and never fails the scan.
- A narrower scope writes no point (its totals would not compare). Whatever is ignored is left out of the point
  entirely (the user): no line for an ignored category, item, app or folder, and its size is not in any total (a
  top-level folder's total excludes ignored paths inside it). Only the volume's used and free space, a fact of the
  disk, still includes it.
- Docs: `privacy.md` (what a point holds: names of categories, apps and top-level folders, sizes, a time — no deeper
  paths), `architecture/` (store, data flow), the changelog line ("Fresher now remembers each scan's totals, for the
  history coming later").
- Tests: store round-trip, rotation, `0600`, a broken line is skipped; engine: a full scan writes one point, a narrow
  one none, a write failure does not fail the scan; e2e on a fixture home.

## Plans

| #   | Plan                                 | Status      | Depends on | What                                                                         |
| --- | ------------------------------------ | ----------- | ---------- | ---------------------------------------------------------------------------- |
| 01  | [The point](./01-the-point/readme.md) | ✅ done | —          | `ScanPoint` and its port, `points.jsonl` in the store, the engine writes it, e2e |
| 02  | [Docs](./02-docs/readme.md)           | ✅ done | 01         | privacy, architecture, categories, changelog, the plan's conclusions         |

## Ideas this touches

[Storage history](../../ideas/storage-history.md), the [storage leak detector](../../ideas/storage-leak-detector.md)
and the [cleanup guardian](../../ideas/cleanup-guardian.md): all read these points in plan 010.

## Decisions

- 2026-12-04, the user: only the point in 0.3.0; growth, charts and analyzers go to 0.5.0 (plan 010); 0.4.0 is
  Suggestions.
- 2026-12-04, the user: the five agent's calls approved; call 4 with a hard limit, so the points never keep growing.
- 2026-12-04, the user: what is ignored is excluded from the analysis entirely.
- 2026-12-04, the user: in 0.5.0 growth has clearly understandable labels ("Claude is growing", "caches are
  growing"): every entry of a point keeps a stable id (category id, module id, an app's bundle id) with the plain name
  shown at the scan and its group, so a label survives an app's rename or a removed category; never a raw path as the
  only label.

## Agent's calls (to check)

1. **Totals only, no folder trees**: categories, modules, apps, top-level folders, volume used and free.
2. **Only a finished full-scope scan writes a point**; a cancelled or narrower scan writes none.
3. **Nothing in the UI** in 0.3.0, not even a count of points.
4. **The file is the app's own data, with a hard limit** (the user): it never grows past 1 MiB; when a new point
   would pass it, the oldest points are dropped first. Its size counts in the footprint, and clearing the app's own
   data (deferred `own-data-clearing`) removes it with the rest. A point keeps the largest apps and top-level folders
   only (a fixed count), so one point stays a few KB and the limit holds a long history.
5. **Each point carries the catalogue version**, so 0.5.0 can refuse to compare a category whose rules changed.

## Conclusions

**Built on 2026-12-04.** Four tasks of the point, then these docs. The commits: the scan point, its port and the
category revision (core); the error reason kept a fixed phrase (core); `points.jsonl`, private and trimmed atomically at 1 MiB (store);
the read-only view (store); the engine builds each full scan's point and appends it through the port; ignored parent
folders and other roots kept out of the totals (engine); a real scan keeps one point through the real store (e2e);
the no-point checks tell a stray point and bound their waits (e2e).

**Measured cost** on the reference tree of 3 million entries (the ignored test `point_of_the_large_tree_is_measured`
in `crates/e2e/tests/storage_budget.rs`): building the point takes about 4.1 ms, of which about 3.6 ms is the state's
shares that the first map query builds anyway and about 0.5 ms is new; it is built before `ScanFinished` (in memory; apps and ignore walk
not measured separately). The append takes about 9.6 ms, after `ScanFinished`.

**Risks checked by the reviews:** a path leaking into a point or an error (fixed phrase, no `/`); the file passing
1 MiB or losing a valid history to a newer or broken file; a failed append changing the scan or delaying
`ScanFinished`; a point from a narrower or stopped scan; something ignored reaching an entry or a total; the first
scan after a restart reading anything at start (nothing is read before the first append); the generated bindings
(unchanged).

**Known small leftovers** (none changes what a point holds):

- A file found over the limit loses its newest points past the limit at the trim; the store never writes one.
- A header swapped by another process between the check and the trim is overwritten, not renamed aside.
- Roots that are not canonical are compared by their raw prefix, so one could slip into the totals.
- Another scan can start while an append is pending (the engine is idle before it); the store's lock keeps the
  appends one after another.

**Done on 2026-12-05, after the user's look:** one full scan of a sandbox wrote its point to
`<sandbox>/.fresher-data/points.jsonl`, and nothing changed in the app. The user's word (translated): "items 1, 4, 5, 6 I checked, all good, these plans can be closed".

The rulings made while building are agent's calls 13 to 19 in [`00-design.md`](./00-design.md).
