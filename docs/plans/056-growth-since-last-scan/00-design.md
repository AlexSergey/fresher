# 056 — Points: each scan's totals, kept for later: the design

**Status:** 🔨 in progress (built; closes after the user's look) · **Version:** 0.3.0 · **Date:** 2026-12-04 · **Modules:** core, store, engine, app/tauri
(composition only), e2e, docs

## Intent

[`goal.md`](../../goal.md), section 5 ("who keeps growing") needs a past to compare with. The user (2026-12-04):
growth, charts and the analyzers move to 0.5.0 (plan [010](../010-history/readme.md)); 0.3.0 takes only the smallest
part, so that by 0.5.0 the testers' Macs already hold weeks of points. In 0.5.0 every growth is told in plain words by
what grows ("Claude is growing", "caches are growing"), never by a bare path (the user, 2026-12-04), so a point keeps,
for every entry, a stable id and the plain name the scan showed. The draft ([`readme.md`](./readme.md)) was approved
with its five agent's calls; this design is written from a read of the code on `feat/056-points`.

## Goals

1. Every scan the user started over the full scope, that got through, writes one **point**: totals by category,
   module, app and top-level folder of the home, the home volume's used, free and capacity, the time, the app's
   version and each category's revision.
2. Every entry is attributable later in plain words: a stable id with the plain name shown at the scan, and the group
   it belongs to (a category's kind such as caches, a module's group).
3. Whatever is ignored is in no entry and no total; only the volume's space, a fact of the disk, still holds it.
4. Nothing is shown; nothing is read or written at the app's start.
5. `points.jsonl` never passes 1 MiB, never fails or delays a scan, and stays private to the user.

## Non-goals

- Growth, "cleaned by you", the timeline, charts, the analyzers, folder trees (states): plan 010.
- A reading API in the core or the UI: the store reads its own file (for its tests and for plan 010); no Tauri command.
- Points of a scan the app starts on its own: there is none (rule 10).

## What the code has today

- **The scan's end** (`crates/engine/src/session.rs`, `run`): the walk, the modules' `finish`, the commit of the state
  (`commit`, which keeps the state, its `AppPlaces`, the volumes of its roots and the other accounts in `Results`),
  then `Output::end(outcome)` publishes `ScanFinished` with `Completed`, `Partial` or `Stopped`. A cancelled walk, a
  stopped walk or a failed commit ends `Stopped` and commits nothing.
- **The totals the user sees** (`Results::totals`): one per category of the shown findings (ignored and withheld ones
  left out), each claimed path counted once; a category the scan's access limited is partial.
- **Apps by name** (`crates/engine/src/storage/meaning.rs`, `meaning`): the storage map's "by meaning" groups an app's
  findings and its data folders (found by bundle id under the known folders of app data, `storage/attribution.rs`)
  under the app's `AppRef` (bundle id, display name, installed or not). It takes the ignored findings too, as the
  app's data: the point does not.
- **Top-level folders**: the state's children of the home root, with their sizes; the map lists the largest eight.
- **The ignore lists** (`crates/engine/src/settings.rs`, `Ignored`): categories, paths, modules, groups; `hides` and
  `hides_place` say what a list leaves out. There is no "ignore an app": an app leaves the point when its data are
  ignored by path.
- **The volumes** (`storage/roots.rs`, `RootVolumes`): read at the commit; the home's first, each a `DiskSpace`
  (`used`, `free`, `capacity`).
- **The store** (`crates/store/src/`): the journal (`journal/`) is the model of an appended JSONL file with a header
  line, its forms separate from the core's types (`records.rs`), a torn last line closed on open, a broken file moved
  aside, a newer file never written; `atomic.rs` writes a whole file through a private temporary file (`0600`), a
  rename and a folder sync; `own_files.rs` names the atomically written files whose stale temporaries the shell
  removes; `footprint.rs` measures every file of the data folder.
- **The catalogue** has no version. A category is a `CategoryDescriptor` (id, danger, needs, icon) declared in code by
  its module; its plain title is the dictionary's `<category>.name`, a module's plain name is its dictionary label
  `<module>.enabled.label` (the module descriptor has no name).
- **The app's version**: every crate takes the workspace's version, so the engine's `CARGO_PKG_VERSION` is the app's.

## The design

### 1. The point (`fresher-core`, `crates/core/src/point.rs`)

Plain data, no serde (the store keeps its own file forms, like the journal):

```
ScanPoint {
    at: Timestamp,                 // the engine's clock at the scan's end
    app_version: String,           // "0.3.0"
    outcome: PointOutcome,         // Completed | Partial
    volume: Option<PointVolume>,   // the home's volume: used, free, capacity; None when it could not be read
    categories: Vec<PointCategory>,// every category with bytes, in the registry's order
    modules: Vec<PointModule>,     // every module the scan ran, zero totals too
    apps: Vec<PointApp>,           // the largest TOP_APPS, largest first
    folders: Vec<PointFolder>,     // the largest TOP_FOLDERS top-level folders of the home, largest first
    rest: PointRest,               // the bytes of the apps and folders past the top counts
}
PointCategory { id: CategoryId, revision: u32, name: String, kind: CategoryIcon, module: ModuleId, size: PointSize }
PointModule   { id: ModuleId, name: String, group: ModuleGroup, size: PointSize }
PointApp      { id: BundleId, name: String, installed: bool, size: PointSize }
PointFolder   { name: String, size: PointSize }   // one plain name, never a path
PointSize     { bytes: ByteSize, partial: bool }  // allocated bytes; partial when not completely known
PointVolume   { used: ByteSize, free: ByteSize, capacity: ByteSize }
PointRest     { apps: ByteSize, folders: ByteSize }
```

- `TOP_APPS = 30`, `TOP_FOLDERS = 20` (consts beside the type). A typical point is 5–10 KB; the limit of section 2
  then holds 100–200 points, months of scans.
- **Labels** (the user, 2026-12-04): every entry is a stable id plus the plain name the scan showed, the English text
  of the dictionary (a category's `name`, a module's name) or the app's display name. A renamed app or a removed
  category still has its label in the old points; a new name is matched by id. A top-level folder's label is its own
  name (`Library`, `Projects`, `.cache`).
- **Groups**: a category carries its `kind` (its icon: `cache`, `build`, `log`, …), so 0.5.0 can say "caches are
  growing" across modules; a module carries its group; an app's entry is the storage map's app group (its findings
  and its data folders under its name), so Claude's caches, support folder and VM image count under "Claude" wherever
  the scan already attributes them.
- **The catalogue version** (call 5) is per category: `CategoryDescriptor` gets `revision: u32`, 1 unless a module
  says `with_revision(n)`, raised by the change that alters what the category claims. It is kept off the IPC types
  (`serde(skip)`, `ts(skip)`). 0.5.0 compares a category only between points of the same revision.
- **Never in a point**: a path, a part of a path below a top-level folder of the home, a file's content, a finding, an
  item's name, another account's name.

### 2. The file (`fresher-store`, `crates/store/src/points/`)

`points.jsonl` in the data folder, created `0600`:

```
{"format":"scan-points","version":1}
{"at":…,"app":"0.3.0","outcome":"completed","volume":{…},"categories":[…],"modules":[…],"apps":[…],"folders":[…],"rest":{…}}
```

- `FileScanPoints::new(folder)` reads nothing: the file is looked at only when a point is appended (nothing at
  start, rule 10).
- **Append**: the point becomes one compact line. If the file's length plus the line is at most `LIMIT` (1 MiB,
  1 048 576 bytes), the line is appended and synced (a torn last line is closed with a newline first, as the
  journal's `Appender` does).
- **Trim**: otherwise the file is read line by line (at most `LIMIT`), the valid points are kept in file order, the
  oldest are dropped until header + kept + the new line fit `LIMIT`, and the whole file is written by `write_atomic`
  (a private temporary file, `fsync`, a rename, a folder sync): a crash leaves the old file or the new one. Only as
  many points as needed are dropped. "Oldest" is the order in the file, never `at` (a clock can jump).
- **One point too large**: a line over `POINT_LIMIT` (64 KiB) is refused (`PointsError::TooLarge`) and nothing is
  written; the history stays. With the top counts of section 1 a point cannot reach it, so this only guards the limit.
- **The file as found** (call 7 of this design):
  - missing or empty: created with its header;
  - a first line that is not a points header: renamed to `points.broken.jsonl` (over an older one), then a new file
    is started; never deleted;
  - a newer version: never written, never renamed (a downgrade keeps the newer app's history); the point is not
    written, logged;
  - an older version (none yet): its points are migrated into the rewrite at the next append, through
    `migrate.rs`; a file never mixes versions;
  - unreadable: nothing written, logged;
  - a line that does not parse inside a good file: skipped on read and left out of the next rewrite.
- **Read**: `FileScanPoints::read() -> Result<PointsRead, PointsError>` gives the points, oldest first, and how many
  lines were skipped; for the store's tests and plan 010.
- The file is in the data folder, so the footprint counts it; `points.jsonl` joins `atomically_written_files`, so a
  temporary file a crash left mid-trim is removed when the folder opens; clearing the app's own data (deferred
  `own-data-clearing`) takes it with the rest.
- Errors (`PointsError`, `thiserror`) hold no path; a full disk is told apart.

### 3. The port and where it is written (`fresher-core`, `fresher-engine`)

- Port `ScanPoints: Send + Sync { fn append(&self, point: &ScanPoint) -> Result<(), PointsError>; }`, a new field
  `points: Arc<dyn ScanPoints>` of the engine's `Ports`; `app/tauri/src/compose.rs` gives it `FileScanPoints` on the
  data folder (the sandbox its own data folder); the engine's tests a recording fake; the bench a port that keeps
  nothing.
- **When**: in `session::run`, after the outcome is known. A point is built only when all hold:
  - the outcome is `Completed` or `Partial` (a cancelled, stopped or uncommitted scan is `Stopped`: no point);
  - the scan's roots include the home itself (the default scope); a scan of narrower roots writes none; other roots
    beside the home are in no entry;
  - the commit kept a state.
- **Built before, written after**: the point is built from what `Results` holds (shown findings and their totals,
  the committed state, its `AppPlaces`, the volumes) before `Output::end`; it is appended after `ScanFinished` is
  published, on the scan's thread, so the result is never delayed. A failed append is a `warn` line with the error's
  kind only; the scan's outcome does not change.
- **The builder** (`crates/engine/src/point.rs`):
  - categories: `Results::totals` (already without what is ignored or withheld), with each category's revision, name
    (dictionary), kind and module;
  - modules: the sum of their categories' totals, for every module the scan ran (a hidden module is not in the point);
  - apps: the storage map's app groups over the home root, built from the shown findings only, with every ignored
    path at or below an app's data folder taken out; an app with nothing left has no entry;
  - folders: each child of the home root, its size minus the topmost ignored paths inside it (an ignored folder
    itself has no entry);
  - the rest: the sums past `TOP_APPS` and `TOP_FOLDERS`;
  - the volume: the home's `DiskSpace` from the committed volumes (it includes ignored bytes: a fact of the disk).

### 4. Tests

- core: the point's consts; a category's revision defaults to 1.
- store (negative first): a newer file is never written or renamed; a broken header is renamed, never deleted; an
  unreadable file writes nothing; a point over `POINT_LIMIT` is refused and the file is unchanged; a broken line is
  skipped and dropped by the next rewrite; a write into a read-only folder fails with no path in the error and leaves
  the file as it was; after hundreds of appends of points of random sizes (proptest) the file is never over `LIMIT`
  and holds the newest points in order; a point that alone nearly fills `LIMIT` replaces the whole history; a trim
  keeps `0600`; a torn last line is closed; positive: round trip, header, append order, the footprint counts the file,
  `atomically_written_files` names it.
- engine (negative first): a cancelled scan, a stopped walk, a failed commit, a scan of narrower roots write no point;
  a failing port does not change the outcome and `ScanFinished` came first; an ignored category, module, finding path
  and folder are in no entry and no total; no string of the point holds a `/`; positive: a full scan writes one point
  with its categories, modules, apps (named, by bundle id), folders, volume, time and version; a partial scan writes
  one marked partial; the top counts and the rest add up.
- e2e (`crates/e2e`): a scan of a fixture home through the real store writes one line to `points.jsonl` with the
  fixture's categories and folders; a second scan appends a second.

### 5. Docs

`docs/restrictions/privacy.md` (what a point holds and never holds), `docs/architecture/README.md` (the store's file,
the port, the data flow at a scan's end), `docs/categories/README.md` (a category's revision: when to raise it),
`docs/changelog.md` Unreleased ("Fresher now remembers each scan's totals, for the history coming later"),
`docs/plans/README.md` (the status). No dependency changes.

## Open questions

None.

## Decisions

- 2026-12-04, the user: only the point in 0.3.0; growth, charts and analyzers go to 0.5.0 (plan 010); 0.4.0 is
  Suggestions.
- 2026-12-04, the user: the draft's five agent's calls approved; call 4 with a hard limit, so the points never keep
  growing (1 MiB).
- 2026-12-04, the user: what is ignored is excluded from the analysis entirely: no entry for an ignored category,
  item, app or folder, and its size is in no total; only the volume's used and free space still includes it.
- 2026-12-04, the user: every growth in 0.5.0 is labelled in plain words by what grows (an app such as Claude, caches,
  a category), never by a bare path; so every entry of a point keeps a stable id (category id, module id, an app's
  bundle id) with the plain name shown at the scan, and its group.

## Agent's calls (to check)

The draft's five calls are approved (above). New calls of this design:

1. **The catalogue version is per category**: a `revision` on each category, 1 by default, raised when what it claims
   changes; one number for the whole catalogue would forbid comparing every category after any change.
2. **"Full scope" means the roots include the home itself**; a scan of narrower roots writes no point, and roots
   beside the home are in no entry. A `Partial` scan (access missing, a folder unreadable) writes a point marked
   partial, each limited category partial too; a `Stopped` one writes none.
3. **The app and folder totals are whole**: an app's entry is everything the scan attributes to it in the home (its
   findings and its data folders); a top-level folder's is the folder's whole size; both minus what is ignored.
   Apps outside the top 30 and folders outside the top 20 are summed in `rest`, so the totals still add up.
4. **One number per entry**: the allocated bytes and a partial mark; no logical or reclaimable size. Growth is about
   space taken; this keeps a point small.
5. **The volume is the home's only**, with its capacity besides used and free (on APFS the capacity is the
   container's and cannot be derived).
6. **The file's own forms**, separate from the core's types, as in the journal; the core's point has no serde.
7. **The file as found**: a newer version is never written or renamed (no point while it is there, logged); a broken
   file is renamed aside, never deleted; an unreadable one writes nothing. A valid history is never lost to a
   downgrade or a stray file.
8. **Trim as little as needed**: at the limit, each scan drops only the oldest points the new one needs room for and
   rewrites at most 1 MiB atomically (milliseconds); no low-water mark that would throw away more history.
9. **A point over 64 KiB is refused**, the history kept; with the top counts it cannot happen, and the file can never
   pass 1 MiB even then.
10. **Built before `ScanFinished`, written after it**, on the scan's thread; nothing is read before the first append.
11. **The engine's composition gets the port** (`app/tauri/src/compose.rs`): the only change outside core, store,
    engine, e2e and docs; no Tauri command, nothing in the UI.
12. **The time is the engine's clock** (`Ports.clock`), the version the engine's `CARGO_PKG_VERSION` (the workspace's,
    the app's).

Rulings made while building (2026-12-04, the user: build it with the recommended decisions taken):

13. **`PointsError::Failed.reason` is a fixed phrase** (`&'static str`), never an io text, so an error cannot carry a
    path.
14. **The store's read gives a public read-only view** (`StoredPoint` and its getters), because the core's ids are
    static strings and the core has no stored point; plan 010 reads through it.
15. **Category and module totals leave out findings under roots beside the home** but keep the places a default scan
    walks outside its roots, which are part of the default scope.
16. **An ignored folder above an app's data folder takes that data out of the app**, like an ignored data folder.
17. **A `/` in a name becomes `-`**, so no string of a point holds a path separator.
18. **Only the top-level folders of the home are listed, not its files.**
19. **No migration code until a version 2 exists**: a version below 1 reads as broken.

## Conclusions

**Built on 2026-12-04.** Four tasks of the point (core, store, engine, e2e), then these docs. The commits: the scan
point, its port and the category revision (core); the error reason kept a fixed phrase (core); `points.jsonl`, private and trimmed atomically at 1 MiB (store);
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

**Waiting on the user:** to look at the result. Nothing is shown in the app by design; the file is in the data
folder. Then the plan is closed here.
