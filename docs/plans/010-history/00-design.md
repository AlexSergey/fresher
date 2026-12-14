# 010 — Design, part 01: what grew since the last scan, and what Fresher cleaned

**Status:** 🔨 in progress · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** core, store, engine, modules,
app/tauri, app/ui, testing, sandbox, e2e, docs

The draft is [`readme.md`](./readme.md). This file designs the first part in full. The charts, the comparison of two
dates and the analyzers get their own design later; the section "What the later parts take" says what they find here.

## Intent

The user (2026-12-04, 2026-12-14, translated): after a scan Fresher says what grew since the last one, by how much and
since when, each thing named in plain words (an app such as Claude, caches), never by a bare path; and what Fresher
itself cleaned in between. Only the points are read. Each point also keeps the macOS version.

## Goals

1. Clean up shows "What grew since Dec 6, 2026": at most five apps and folders, the largest growth first.
2. A category's tile says by how much it grew, and how much of it the user cleaned since then.
3. An app's row on Apps says by how much its data grew.
4. **No false growth.** When Fresher cannot tell, it says nothing. A growth missed once is far better than a wrong one.
5. Every new point holds what a comparison needs, the macOS version among it, in the same 1 MiB file.
6. A scan never fails for its history, and waits for it no longer than 100 ms at the file's limit.

## Non-goals

- A new screen, a new setting, a new dependency, anything at the app's start or in the background.
- Charts, the comparison of two dates, "keeps growing" and "came back after a cleanup": later parts.
- Folder trees, or growth below a top-level folder.
- What shrank, and the change of the whole disk.

## What the code has today

- `ScanPoint` (`crates/core/src/point.rs`) is built in `point::of_scan` (`crates/engine/src/point.rs`) before
  `ScanFinished`, and appended after it through the port `ScanPoints`, whose only method is `append`. The store reads
  its file back as `StoredPoint` (`FileScanPoints::read`), which the engine cannot see: it depends on the core alone.
- **A category's size in a point is what Clean up offers**, not what is on the disk (`Results::totals_of` sums only
  `offered()`). An open app's cache is left out, so it is in no total; with the app closed the total is 2 GB larger
  and nothing grew. A project that turned old moves from "held back" into the total. A model of Ollama frees more
  once another model sharing its layers is gone.
- **An app's size mixes two things** (`point_home::app`): its data folders, whole, and its findings elsewhere, which
  come and go as above.
- **A top-level folder's size is the whole folder** less what is ignored in it. It is the one steady number.
- `AppPlaces` gives data folders to **installed** apps only: an app removed and installed again gets its old data back.
- An entry with no byte is dropped, so a folder the scan could not enter looks the same as an empty one.
- The journal records each item of a cleanup with its category, sizes and outcome, and each put back
  (`RecordedCleanup`). The port reads a page of summaries or one cleanup, not "everything since a moment".
- macOS's version is already behind a port: `InstallRecords::system_version`, through `SystemFacts::system_version`.
- The interface asks `get_overview` whenever its state turns stale (`state/refresh.ts`), so a field of `Overview`
  needs no new command.

## The design

### 1. What a new point holds more

All new fields are optional in the file, so the version stays 1.

| Where    | Field     | What                                                                                           |
| -------- | --------- | ---------------------------------------------------------------------------------------------- |
| point    | `macos`   | macOS's version, `27.2`; absent when it cannot be read                                         |
| category | `whole`   | everything the scan saw of the category: offered, held back, left out, not Fresher's to remove |
| category | `without` | a number made from the ignored paths that took findings out of it, the items its module could not judge, and the places passed over for lack of access that may hold some; absent when there is none |
| point    | `empty`   | the categories that were looked for in full and hold nothing: id and revision only             |
| app      | `data`    | its data folders, whole, whatever is offered or open                                           |
| app      | `without` | a number made from each ignored path and each ignored claim inside its data folders            |
| app      | `names`   | a number made from the names of its data folders, those of saved window states left out        |
| folder   | `without` | as for an app, from what is ignored inside it                                                  |

- A category with `whole` above zero and nothing offered is listed too, its `size` zero.
- `without` is 32 bits of `stable_hash` over the sorted reasons:
  - `path:<relative to the home>` for an ignored path, `unseen:<the same>` when the scan's tree holds no node of it;
  - `category:<id>:<path relative to the home>` for each claim of an ignored category, module or group;
  - `unjudged:<path relative to the home>` for an item of the category its module could not judge;
  - `access:<path relative to the home>` for a place passed over for lack of access, in the categories of a module that
    cannot tell what it missed there: one that finds by name anywhere, or by a path with a `*` on the way that may
    match in that place.

  What is taken out of an app or a folder is the whole of each topmost ignored place, whatever is claimed around it, so
  a change of what is taken out changes the number. The number is no path and holds none; it only tells "the same was
  ignored" from "something else was".
- **A zero is told from an unknown** by `empty`: a category in neither list was not looked at, or not in full. Only a
  completed scan writes `empty`: a partial one may have missed a folder, so it proves no category empty.
- **A module says which item it could not judge** (`FindingSink::not_judged`: a folder not read in full, a cache no app
  of an incomplete list owns). Its bytes are in neither `whole` nor `size`, so it goes into `without`: the same items in
  both scans compare, a change of them is silent once, and the category is never in `empty`. One app that cannot be read
  does not silence the caches of all the others for ever.
- **A category known only in part** (`FindingSink::known_in_part`) has a partial `whole`: a Rust `target` left out less
  the caches offered from it, whose bytes change sides at the same path, and every category of old projects when no
  project is known. So has each category of a module with a place not read. Nothing is shown for either.
- A point grows by about 3 KB, to 8 to 13 KB (an estimate): 1 MiB still holds 80 to 130 scans. A point with sixty
  categories and full lists of apps and folders takes about 21 KB, and 49 of them fit.
- **0.4.0 with a file of 0.5.0**: the header is the same, so it appends its own points and keeps ours when it trims (it
  copies lines as they are, and serde skips the unknown fields). Its points read here as points of the older form.

### 2. Categories that never say "grew"

Some categories fill up when an item's **status** changes, with no byte added to the disk. `CategoryDescriptor` gets
`by_status()`, set by the module beside its other facts; such a category is kept in the points and never compared:

| Category                                                                  | What moves items in                                  |
| ------------------------------------------------------------------------- | ---------------------------------------------------- |
| `app-leftovers.caches`, `app-leftovers.settings`, `app-leftovers.data`    | an app is removed                                    |
| `jetbrains.uninstalled`                                                   | an IDE is removed                                    |
| `unused-toolchains.node`, `unused-toolchains.rust`                        | a version falls out of use, or a setting is turned on |
| `ai-assistants.sessions`                                                  | an assistant stops working in a project              |
| `downloads.installers`                                                    | the app of an installer gets installed               |
| `local-ai-models.ollama`                                                  | another model that shared its files is removed       |
| `stale-projects.rust-build-cache`                                         | a Rust project turns active: its `target`, no longer offered, held its old caches |

### 3. The point to compare with

One reference for the whole result, so every number on the screen has the same "since".

- Walk the points from the newest to the oldest, in the file's order. Take the first one made **at least 20 hours**
  and **at most 730 days** before this scan's time. None: no growth is shown.
- Normally that is the last scan. Of two scans ten minutes apart, the second compares with the same point as the first,
  so the numbers stay instead of falling to zero, and "since" is never the same evening.
- A clock that jumped: a point dated in the future, or decades ago, is passed over by the same two limits.

### 4. The comparison

Pure logic in the core (`crates/core/src/growth.rs`). An entry is compared only when every line below holds:

|                        | Category                                             | App                               | Folder                              |
| ---------------------- | ---------------------------------------------------- | --------------------------------- | ----------------------------------- |
| In both points         | by id; `empty` then counts as zero                   | by bundle id, installed in both   | by name                             |
| Known in full, in both | `size` and `whole`                                   | `data`                            | `size`                              |
| The same ignored       | equal `without`                                      | equal `without`                   | equal `without`                     |
| Unbroken               | in every point between, with the same `without`      | the same                          | the same                            |
| Besides                | the same revision; not `by_status`                   | equal `names`                     | not `Library`, `Applications`, `.*` |
| The growth             | the smaller of the growth of `whole` and of `size`   | the growth of `data`              | the growth of `size`                |
| Older point (0.3, 0.4) | not compared: it has no `whole`                      | not compared: no `data`, `names`  | only when now has no `without`      |

"Unbroken" keeps the user's rule that a restored thing starts its history again: when a scan was made while it was
ignored, nothing before that scan is compared. Ignored and restored with no scan in between, nothing was lost.

Growth under **100 MB** is not told, as Largest and Suggestions call 100 MB "big". The numbers are one value,
`GrowthRules::DEFAULT`: the threshold, the two ages, the five lines. What shrank is not told.

Why the smaller of two: `whole` grows only when bytes were added, `size` only when the tile's own number did. An app
closed since then raises `size` alone; a new cache of an open app raises `whole` alone. Both say nothing.

**The first scan after the update** compares with a point of 0.4.0: folders speak at once, apps and categories
from the next reference on.

### 5. Each way to a false growth

| What happened between the scans                          | What Fresher does                                                       |
| -------------------------------------------------------- | ----------------------------------------------------------------------- |
| A permission was given or taken away                     | the folders and apps it touches are partial, or missing, in one point, and so is a category of one place; a category found by name has another `without`: silent |
| The scan's outcome is `partial`                          | ignored: entry by entry decides, most entries of such a scan are whole; a module with a place not read, or passed over for access, has every category partial: silent |
| A category's revision changed                            | silent for that category                                                |
| An update added a category or a module                   | neither in `categories` nor in `empty` then: silent once                |
| A module was off, a category ignored                     | the same                                                                |
| A category was empty and now is not                      | told after a completed scan: `empty` proves the zero; after a partial one silent until a later reference |
| A module could not judge an item                         | in `without`, and in no size: the same items in both compare, another item is silent once |
| A module knows a category only in part, or a place of it was not read | the category's `whole` is partial: silent                  |
| An item or a path was ignored or restored                | `without` differs, there or in a scan between: silent for what held it, until a later reference |
| An app was open then and is closed now, or the reverse   | `whole` did not move: silent; an app's `data` does not depend on it     |
| An item turned old (a project, a log, a download)        | `whole` did not move: silent                                            |
| An app or a folder was past the top 30 or 20             | not in both points: silent once                                         |
| An app was installed                                     | not in both: silent once, since its data may be older than the app      |
| An app was removed                                       | no app entry now; its leftovers are `by_status`: silent                 |
| A data folder changed its app (a removed app's folder fell to a shorter id, a helper moved) | `names` differs: silent              |
| A known folder of app data could not be listed           | every app's `data` is partial: silent                                   |
| An ignored claim appeared, went or became held           | `without` differs: silent for the app and the folder that hold it       |
| Another Mac or another disk with the old history         | the entries are of the same home by name, and still true of the data    |
| A folder was renamed                                     | a new name: silent once                                                 |
| A newer, broken, unreadable or missing history           | no growth at all; a warn line without a path                            |

**Known and kept.** Each is rare, and closing it would silence more than it saves or change what a scan offers.

These can still tell a growth that is not one:

- An item restored between a scan of 0.4.0 and the first of 0.5.0 cannot be seen: the old point has no `without`, so
  that one comparison may count it.
- Reinstalling an IDE or an app brings its caches back into their category.
- Files that share their bytes (hard links and clones) are credited to the first holder by name. When that one goes, the
  bytes move to the holder left alone, which does take that room from then on.
- A folder below a module's place that could not be read gives no match and no word; readable later, its content counts
  as growth.
- A large download is found only once it passes the category's limit, and is then told with its whole size.
- Access taken away and given back while the app runs, with a scan in between, may not be noticed.
- A build that withholds High keeps held items out of `whole`, so an item that turns old would count. The shipped builds
  offer High.
- A `CACHEDIR.TAG` that cannot be read looks like a wrong one, so the caches it marks are not seen until it can be.

These are only silent, or slightly off:

- The `target` of an active Rust project is held, so it is in `whole` and not in `size`: `stale-projects.build-output`
  does not say that it grew while the project is worked on. Where a `target` is left out and its old caches are offered,
  the category is partial.
- The growth is measured from the newest scan at least 20 hours old. One who scans every day compares with yesterday, so
  a slow growth (50 MB a day) is not told before the analyzers (part 03) look at more than two scans.
- Without access to other apps' data the folders of app data cannot be listed, so no app is ever told, only folders and
  categories. The card does not say so; the changelog does.
- One unreadable entry on the way to a module's place silences the growth of all that module's categories until it can
  be read.
- `.savedState` folders and plain files are left out of `names`, so one that moves to another app goes unnoticed; their
  few bytes are in `data`.

A folder that gained files from another folder did grow, and is told.

### 6. What the user cleaned

From the cleanup journal, every cleanup begun at or after the reference and not after now. The sizes are those
the confirmation showed, as on History.

| An item that                                                       | Counts |
| ------------------------------------------------------------------ | ------ |
| was moved, deleted, removed by its tool, or emptied with none kept | yes    |
| was put back with Fresher                                          | no     |
| was skipped, failed, partly done, not reached or unknown           | no     |
| is of an ignored category or module, or at an ignored path         | no     |

- **Growth is net**: it compares what is there now with what was there then, so what was cleaned is already out of it.
  The two numbers are never added or subtracted by Fresher. A tile with both says "Grew by 1.2 GB since Dec 6, 2026,
  even after you cleaned 4 GB".
- **"Cleaned" is not "freed"**: an item in the Trash still takes its room. The word on screen is "cleaned", and the
  Trash line above the card says what waits in the Trash.
- A cleanup **before** the reference is already in its numbers and is not told.
- "It came back after the cleanup" needs the size right after the cleanup, so another reference than "since". That is
  the analyzers' question, with the same points and the same journal.

### 7. While the result is on screen

The growth is worked out once, at the scan's end, and kept in memory with the result.

- **A cleanup**: the growth of every category, app and folder it touched is dropped until the next scan (the number
  would no longer be true, and a guess is worse). An uninstalled app's growth goes too, whatever of its data stays. The
  cleaned sums are read again from the journal.
- **Put back**: the sums are read again, and the growth of each place an item was tried to go back to is dropped.
- **Something is ignored**: the growth of what held it is dropped at once, and the cleaned sums are read again from the
  journal, less what is ignored now. Restoring it brings what was cleaned of it back into the sums, not the growth: its
  history starts again at the next scan.
- **A new scan begins**: all of it goes. A scan that was stopped, or of narrower folders, has none.

### 8. The scan's end

`session::run`: build the point, then read the history, compare, read the journal (only when there is a reference),
keep the growth in `Results`, then `Output::end` publishes `ScanFinished`, then the point is appended, as today. So the
first `get_overview` after `scan-finished` already holds it, and the point never compares with itself.

The limit is 100 ms on a full 1 MiB of points and a 4 MiB journal, measured by hand in release like the point of plan
056; the usual files are a hundred times smaller. Measured: about 12 ms, on a Mac busy with other work.

### 9. What the interface gets

```
Overview.growth: Growth | null          // null: nothing to tell
Growth         { since, macos: string | null, largest: GrownItem[], more: number, categories: CategoryGrowth[],
                 cleaned: ByteSize }
GrownItem      { kind: 'app' | 'folder', name: string, by: ByteSize, listed: boolean }
CategoryGrowth { category: CategoryId, by: ByteSize, cleaned: ByteSize }
AppSummary.grew: GrownSince | null      // { by, since }
```

- `macos` is this scan's version when the reference has another one.
- `largest` is at most five, `more` counts the others. No path crosses the IPC.
- `listed` says whether Apps has a row of it, by the rule of Apps itself (`is_listed`): not for a folder, Apple's own
  apps, Fresher, or an app outside the apps folders. Such an app is still named.
- `null` rather than "nothing grew": what was not comparable would make that sentence false.

### 10. On screen

**The card**, on Clean up, under the disk card and the Trash line and above "What you can remove":

```
 (icon)  What grew since Dec 6, 2026                                 [Open Apps]
         App data and folders in your home that take more room now

   (app)     Recorder            ==========================            +3.1 GB
             App data
   (folder)  Recordings          ==============                        +1.7 GB
             Folder in your home

   and 2 more
   macOS was updated to 27.2 in between, so some of it may come from the update.
   You cleaned 4 GB with Fresher since then.
```

- One calm card in the accent colour. Bars show each growth against the largest. "Open Apps" shows when Apps has a row
  of one of the apps on the card.
- Apps and folders never hold the same bytes: the apps' data is in `Library`, which is not listed as a folder.
  Categories are not on the card, because they would repeat the apps; each speaks on its own tile.
- With nothing grown but something cleaned: one quiet line, "You cleaned 4 GB with Fresher since Dec 6, 2026." With
  neither: nothing.

**A category's tile** gets one line under its description, and **an app's row** one under its summary, in the accent
text colour: "Grew by 1.2 GB since Dec 6, 2026"; "Its data grew by 3.1 GB since Dec 6, 2026". On a narrow window the
tile's description wraps to two lines instead of being cut, and the sizes of two tiles side by side stay in line. A
category with nothing left to remove has no tile, so after a cleanup that took all of it only the card says what went.

### 11. What the later parts take

- **The charts and two dates**: `ScanPoints::past` (extended with the volume and the modules), `macos` as a mark on
  the line, `growth::compare` with any two points, the same rules for what is comparable.
- **The analyzers**: the same comparison over three points or more; `empty` for "it was clean, and came back"; the
  journal's `since` for when it was cleaned.

## Tests

- core: the reference's choice, the comparison's table line by line, the point's new fields.
- store: old lines read, new fields round trip, a trim keeps both, `past`, the journal's `since`.
- engine: each way to a false growth of section 5 over a scan; the cleaned table; a cleanup, a put back, an ignore
  after the scan; a broken history changes nothing.
- modules: the `by_status` list is exactly the one of section 2.
- e2e: two scans of an unchanged home tell nothing; a real file added to a real home is told.
- interface: the card, the tile, the row, keyboard, axe, visual baselines.
- sandbox: `growth.toml`, with a history written before the app starts.

## Docs

`restrictions/privacy.md` (the new fields), `architecture/README.md` (points, growth, the screen, put back),
`categories/README.md` (`by_status`), `testing.md`, `test-cases/growth.md`, `changelog.md`, `goal.md` section 5,
the ideas.

## Open questions

None is left open; each got its recommended answer, below, for the user to confirm or overrule in the walk.

## Decisions

- 2026-12-14, the user: points only, no folder trees; each point keeps the macOS version, built first.
- 2026-12-04, the user: every growth is named in plain words by what grows, never by a bare path.
- 2026-12-04, the user: what is ignored is excluded entirely; restoring it starts its history again.
- 2026-11-25, the user: nothing is read, scanned or restored at start; history is read only in a scan the user pressed.
- 2026-12-14, the user: "start the implementation, work autonomously, take the recommended decisions".

## Agent's calls (to check)

1. **A category's number in a point is what can be cleaned, so it alone never proves growth.** New points keep `whole`
   beside it, and growth is the smaller of the two changes.
2. **Ten categories never say "grew"** (section 2): they fill up by a change of status.
3. **An app's growth is that of its data folders**, not of its findings elsewhere nor of its own bundle, and only while
   the folders have the same names: an app that gets a folder of a new name is silent once.
4. **Only what is in both points is compared.** A new app or folder is told one reference later. A zero is proven for
   categories alone (`empty`), and only by a completed scan.
5. **The reference is the newest point at least 20 hours old**, at most two years.
6. **A point of 0.3 or 0.4 serves folders only**, and only those with nothing ignored inside them now. So the first scan
   after the update says nothing of apps and categories.
7. **100 MB**, the app's one number for "big"; not a setting.
8. **What shrank, "nothing grew" and the whole disk's change are not told.** The disk's change belongs to the charts,
   where its other causes can be shown.
9. **The card lists apps and folders, the tiles speak for categories**, so no byte is told twice on the card.
10. **Hidden folders of the home are not listed** (`.ollama` is no plain word); their categories have tiles.
11. **A cleanup or a put back drops the growth of what it touched** instead of working out a new number. An uninstall
    drops the app's growth by its id, so removing a second copy silences the app too, until the next scan.
12. **"Came back" is left to the analyzers**: it needs another reference than the "since" on screen.
13. **The trace of ignoring is one number per entry**, and only where something was ignored. A scan made while a thing
    was ignored breaks its history; one ignored and restored between two scans leaves no trace and needs none. The
    number is made from each ignored place, so where a category is ignored, an item of it that comes or goes silences
    the folder and the app that hold it.
14. **The file's version stays 1**: the new fields are optional, and 0.4.0 keeps them when it trims.
15. **The card has a button, Open Apps, and no row to press**: a growth is information, and the row of the app is there.
16. **Access given or taken away is silent** for every category that may have something in that place (`access:`), until
    a later reference: an old project in Documents is not "new" because Fresher may look there now.
17. **What could not be read is silent, widely**: a module with one place not read tells no growth of any of its
    categories, and while a folder of app data is closed to Fresher (Containers, without the access) no app's growth is
    told.
18. **A module says which item it could not judge** (`not_judged`), so a partial scan still speaks for the rest, and the
    same item in both scans silences nothing. A module that forgets to say it can mislead.
19. **The rare cases of "Known and kept"** (section 5) are lived with, though some of them can tell a growth that is not
    one.
20. **A tile's description wraps to two lines on a narrow window** instead of being cut, since it says what is removed;
    the sizes stand at the tile's foot, so neighbours line up.
21. **An app without a row on Apps is still named on the card** (Apple's own, for example); only the button Open Apps
    needs an app with a row.
22. **The card does not say that apps need the access to other apps' data**; the changelog does.
