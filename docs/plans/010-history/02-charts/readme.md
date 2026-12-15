# 010/02 — Charts and two dates: the disk over time, and two scans compared

**Status:** 🔨 in progress · **Version:** 0.5.0 · **Date:** 2026-12-15 · **Modules:** core, store, engine, app/tauri,
app/ui, sandbox, e2e, docs

The draft is [`../readme.md`](../readme.md); part 01, growth, is designed in [`../00-design.md`](../00-design.md) and
built. This file designs part 02 in full and lists its steps. Where a step and this design differ, the design wins.

## Intent

The user (2026-12-04, 2026-12-14, translated): 0.5.0 is "growth brought to a finish, with charts and analyzers". The
draft asks for "a history screen with the timeline and its gaps; a comparison of two dates", read from the **points
only** (no folder trees in 0.5.0). On 2026-12-15 the user said "start the implementation, work autonomously, take the
recommended decisions". The roadmap said "mockups first"; in autonomous mode the mockup round is skipped, the
recommended variant is taken and said so (as in plan 064): Agent's call 1.

## Goals

1. **History shows the disk over time**: the used space at every scan kept, as a chart with a dot per scan.
2. **Each category over time**: a tile per large category with a small chart of the space it took at each scan.
3. **Any two scans compared**: what grew and what shrank between them, by app, folder and category, the disk's used
   space then and now, and what the user cleaned with Fresher in between.
4. **No false trend.** Two scans that cannot be compared honestly are not joined by a line and not compared; where the
   chart or the comparison is silent for a reason the user should know, one plain line says so.
5. **The gaps are honest.** Fresher looks only when the user scans: the chart shows a dot where a scan was, a line only
   between two scans it may join, a dashed line where no scan was made for more than two weeks, and never a value it
   did not measure.
6. Nothing is read before the user opens History; reading the history and comparing two scans each stay under 100 ms
   at the file's limit.

## Non-goals

- Folder trees and the comparison below a top-level folder (part 04, not in 0.5.0).
- "Keeps growing" and "came back after a cleanup" (part 03, the analyzers).
- A chart of modules, of apps or of folders over time; a chart of what Clean up offered over time.
- A new setting, a new dependency, a new sidebar item, anything at the app's start or in the background.
- Any change to what a scan writes: `points.jsonl` is only read in this part.
- Zoom, pan, a date range picker, an export of the history.

## What the code has today

- **The points file** (`crates/store/src/points/`) keeps one `StoredPoint` per scan, oldest first, at most 1 MiB, version
  1. Each line holds the scan's time, the app's version, macOS's version (from 0.5.0), the outcome, the home's volume
     (`used`, `free`, `capacity`, from 0.3.0), the categories (from 0.5.0 with `whole` and `without`), the empty ones,
     the modules, the top 30 apps and the top 20 folders.
- **`ScanPoints::past`** reads it back as `PastPoint` (`crates/core/src/past.rs`): the time, macOS, the categories, the
  empty, the apps (without their names) and the folders. It drops the volume, the outcome and the modules. It is called
  only at the end of a scan (`crates/engine/src/growth.rs`, `at_end`).
- **The comparison** (`crates/core/src/growth.rs`): `GrowthRules::reference` picks the newest point at least 20 hours
  old; `compare(now: &ScanPoint, then, between, rules, by_status)` tells what **grew** by at least 100 MB, under the
  rules of part 01 (same revision, same `without`, nothing partial, unbroken in every point between, `by_status`
  categories never, `Library`, `Applications` and hidden folders never, apps only with the same `names`). A category's
  growth is the smaller of the growth of `whole` and of `size`. Shrinking is never told.
- **What was cleaned between two moments**: `cleanup::cleaned_since(ports, since, now, ignored)` sums the journal.
- **History in the sidebar** (`ui.screen.frame.nav.cleanups`, "History") is the screen of cleanups
  (`screens/cleanups/cleanups-screen.tsx`): it reads `get_cleanups` when it opens. Its back link from one cleanup
  navigates to `{ kind: 'cleanups' }`.
- **Charts today** are hand-made SVG and CSS, no chart library: the storage ring (`design/data/storage-ring/`, arcs in
  `arcs.ts`) and the usage bar (`design/data/usage-bar/`), coloured by `Tone` (`design/data/segment.ts`): the danger
  levels (`--level-<level>-fg`) and the parts of a disk (`--part-*`). The tabs (`design/layout/tabs/`), the tile
  (`design/layout/tile/`), the section separator and a select (`design/primitives/select/`) exist.
- Text arguments (`TextArg`, core `text.rs`) are `text`, `count`, `size`, `date` (medium date, no time) and `path`.

## The design

### 1. The variant: two tabs on History

History gets two tabs under its header: **Disk over time** (new, the default) and **Cleanups** (the screen of today, as
it is). The new tab holds, from top to bottom: the disk card with the big chart, the separator "Categories over time"
with a grid of category tiles, and the separator "Compare two scans" with two choices and the comparison.

Considered and not taken: a new sidebar item "Timeline" (a second place called history, a new screen to learn); one
long page with the cleanups under the charts (the list of cleanups is long and would push either part out of view).

### 2. What a past point holds more

`PastPoint` gets what the store already reads and drops today; nothing new is written.

| Where | Field     | What                                                                                |
| ----- | --------- | ----------------------------------------------------------------------------------- |
| point | `outcome` | `PointOutcome`, completed or partial                                                |
| point | `volume`  | `Option<PointVolume>`: used, free, capacity; `None` when the scan could not read it |
| app   | `name`    | the app's display name at that scan                                                 |

- `PastPoint::is_older_form()`: true when the point lists at least one category or app and none of its categories has
  `whole` and none of its apps has `data`: a point of 0.3 or 0.4. A point of 0.5.0 always writes both.
- `impl From<&ScanPoint> for PastPoint`: a point just built, seen as a past one. Part 01's `compare` and part 02's
  `change` then share one set of rules (section 3).
- The modules' totals stay unread: nothing in 0.5.0 shows them over time.

### 3. The change between any two points

`growth::compare` (part 01) tells what grew between a scan just made and its reference. Part 02 needs the same rules
between any two past points, in both directions.

- One predicate per kind decides whether an entry of two points may be compared at all: `comparable_category`,
  `comparable_app`, `comparable_folder`, each with the `between` points. They are part 01's rules, unchanged: in both
  points (a category also by `empty`), the same revision, the same `without`, complete sizes, unbroken in every point
  between, `by_status` never, `Library`, `Applications` and hidden folders never, apps installed in both with equal
  `names` and a `data`. `compare` and `change` both call them; part 01's tests stay as they are and must stay green.
- `growth::change(from, to, between, rules, by_status) -> Changed` measures what moved, either way, by at least
  `rules.min` (100 MB):

  | Entry    | Measured by                                                       |
  | -------- | ----------------------------------------------------------------- |
  | category | `whole`: the space it takes, offered, held back or left out alike |
  | app      | `data`: its data folders, whole                                   |
  | folder   | `size`: the whole top-level folder, less what is ignored in it    |

- Why `whole` alone for a category here, while the Clean up tile takes the smaller of `whole` and `size`: History says
  how much space a category **takes**, and `whole` grows only when bytes were added (an app closed or an item turned old
  moves bytes between offered and held, not `whole`). The Clean up tile says how much more **can be removed**, which
  needs both. The texts say which: "4 GB more" on History, "Grew by" on Clean up. Agent's call 4.
- A shrink is told as plainly as a growth. Part 01 told only growth on Clean up, where "what shrank" would mostly repeat
  the user's own cleanup; on History the user chose two dates to see both. Agent's call 5.

### 4. The timeline

Pure logic in the core (`crates/core/src/history.rs`), from the points oldest first, as the file orders them.

**The scans.** One `HistoryScan` per point: its time, whether it was partial, and macOS's version when it differs from
that of the last earlier scan whose version is known (a mark on the chart). The first scan with a version marks
nothing.

**A series** is one value per scan, in the scans' order: the bytes (or none: not known at that scan), whether they are
partial (a lower bound), and the **link** to the scan just before:

| Link     | When                                                                                                                     | Drawn         |
| -------- | ------------------------------------------------------------------------------------------------------------------------ | ------------- |
| `none`   | the first value; either value unknown or partial; the scan is not later than the one before; the two may not be compared | no line       |
| `joined` | the two may be compared, and the scans are at most 14 days apart                                                         | a solid line  |
| `gap`    | the two may be compared, and more than 14 days lie between the scans                                                     | a dashed line |

- A link is always to the **scan just before**, never to an older one over a scan that does not know the value: a
  category missing from one scan breaks its line there, as "unbroken" breaks it in part 01.
- **The used space** of the disk: `volume.used` of each scan. Two scans may be compared when both have a volume with the
  same `capacity` (another capacity is another disk, or the same one resized). The used space is never partial. It
  counts everything on the disk: macOS, other accounts, snapshots; the card says so.
- **A category**: `whole` of each scan, zero when the scan lists it in `empty`, none when the scan does not know it, or
  is of the older form. Two scans may be compared under `comparable_category`, with no point between. A partial
  `whole` is a value drawn hollow, linked to nothing.
- **The tiles**: the categories the registry has now, not hidden by the ignore lists now, not `by_status`, with at least
  one link that is not `none`; the largest at their newest known value first, then by id; at most 12.
- **A tile's change**: over the newest unbroken run of its series (the values from the newest known one back while each
  links to the one before), from its first value to its last, when it moved by at least 100 MB: which way, by how much,
  and since the time of the run's first scan. None otherwise.
- **The disk's capacity** shown beside the chart is that of the newest scan with a volume.

Nothing is interpolated, smoothed or filled: the chart draws dots at the scans' times and straight segments between
linked dots, nothing else.

### 5. Two scans compared

- **The pair** is two scan times (`ScanPair { from, to }`). A time names the **last** point with that time in the file
  (two scans in one second are not told apart). A pair given in reverse is swapped. A pair naming a scan no longer kept
  (the file was trimmed since), or the same scan twice, answers `null`: the interface reads the history again.
- **The default pair** is the newest scan and the scan Clean up compares it with (`GrowthRules::reference`: the newest at
  least 20 hours older), so History and the card on Clean up speak of the same dates; without one, the scan just before
  the newest. Fewer than two scans: no pair, no comparison section.
- `between` are the points strictly between the two.
- **The disk**: both used spaces, and how they moved, when both scans have a volume of the same capacity; a move under
  100 MB is "about the same". Otherwise no disk part and the note `other-disk`.
- **Apps and folders** in one list, **categories** in another, each the largest move first whatever its direction, then
  by name (by id for categories); at most 8 lines each and the count of the rest.
- **What is left out because of the user's lists now**: a category or a module ignored now, and a top-level folder that
  is itself at or below an ignored path now. The past points are not rewritten; History simply does not show what the
  user asked Fresher to leave alone. Agent's call 7.
- **What the user cleaned** with Fresher between the two scans: `cleaned_since(from.at, to.at, ignored now)`, the same
  table as part 01 (put back, skipped, failed and ignored items do not count).
- **macOS**: the version of `to` when `from` has another one, both known.
- **Notes**, each one plain line, in this order:

  | Note           | When                                                                  |
  | -------------- | --------------------------------------------------------------------- |
  | `older-scan`   | either scan is of the older form: only folders and the disk can speak |
  | `partial-scan` | either scan's outcome is partial                                      |
  | `other-disk`   | either scan has no volume, or their capacities differ                 |

- Both lists empty: "No app, folder or category Fresher could compare changed by {size} or more", with the threshold
  from the core. Never "nothing changed".

### 6. Where each false trend goes

| What happened                                                          | What History does                                                                 |
| ---------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| An app was open at one scan and closed at the other                    | categories are measured by `whole`, which did not move: no change                 |
| An item turned old, or a project became active                         | the same                                                                          |
| An app was removed: its caches became leftovers                        | leftovers are `by_status`: no tile, not compared                                  |
| A category's revision changed                                          | no link across it, not compared                                                   |
| Something was ignored, or restored, between two scans                  | `without` differs: no link, not compared                                          |
| A category, module or folder is ignored now                            | not shown at all                                                                  |
| A scan between did not know a category (module off, ignored then)      | the line breaks there; a comparison over it is silent                             |
| One of the scans was partial                                           | its partial values are hollow dots with no link; a note                           |
| A permission was given or taken between two scans                      | `without` (`access:`) differs, or a size is partial: no link                      |
| The disk was replaced or resized, or the history came from another Mac | another capacity: the used line breaks, the disk is not compared                  |
| Weeks without a scan                                                   | a dashed line, and the legend says what it means                                  |
| The clock jumped: a scan dated before the one before it                | the file's order is kept; the chart places it by its time, and the link is `none` |
| A point of 0.3 or 0.4                                                  | it has the used space and folders; no category value; a note                      |
| A newer or unreadable history, or not a points file                    | newer or unreadable: a notice; not a points file: no scans until the next scan    |

Part 01's "Known and kept" (its section 5) apply here too, for the same reasons. Its line on a build that withholds High
applies to shrinking too: such a build drops an item raised to High from `whole`, so its category looks smaller. The
shipped builds offer High.

### 7. Reading, and when

- The history is read **only** when the user opens the tab Disk over time (each opening reads it anew), and a comparison
  only when the tab has the history and each time the user chooses another scan. Never at start, never in
  `get_overview`, never in the background, never when a scan ends while the tab is open (the next opening shows it).
- Opening History reads nothing of the journal until the Cleanups tab is shown; the Cleanups tab reads `get_cleanups`
  as today.
- The limit is 100 ms for `get_history` on a full 1 MiB file, and for `compare_scans` with a 4 MiB journal, measured by
  hand in release like part 01. The usual files are far smaller.

### 8. What the interface gets

Two read commands, `get_history` and `compare_scans`, and one new text argument kind. All sizes are numbers of bytes;
every difference, sign, order and threshold comes from the core.

```
get_history() -> History
History           { problem: HistoryProblem | null, scans: HistoryScan[], used: SeriesValue[],
                    capacity: ByteSize | null, categories: CategorySeries[], pair: ScanPair | null }
HistoryProblem    'newer' | 'unreadable'
HistoryScan       { at: Timestamp, partial: boolean, macos: string | null }
SeriesValue       { bytes: ByteSize | null, partial: boolean, link: Link }
Link              'none' | 'joined' | 'gap'
CategorySeries    { category: CategoryId, icon: CategoryIcon, danger: DangerLevel, values: SeriesValue[],
                    latest: ByteSize, change: SeriesChange | null }
SeriesChange      { direction: Direction, by: ByteSize, since: Timestamp }
Direction         'grew' | 'shrank'
ScanPair          { from: Timestamp, to: Timestamp }

compare_scans(pair: ScanPair) -> ScanComparison | null
ScanComparison    { from: Timestamp, to: Timestamp, disk: DiskChange | null, places: PlaceChange[], morePlaces: number,
                    categories: CategoryChange[], moreCategories: number, cleaned: ByteSize, min: ByteSize,
                    macos: string | null, notes: ComparisonNote[] }
DiskChange        { from: ByteSize, to: ByteSize, moved: Moved | null }   // null: about the same
Moved             { direction: Direction, by: ByteSize }
PlaceChange       { kind: GrownKind, name: string, moved: Moved }           // 'app' | 'folder', part 01's type
CategoryChange    { category: CategoryId, icon: CategoryIcon, moved: Moved }
ComparisonNote    'older-scan' | 'partial-scan' | 'other-disk'

TextArg           + { kind: 'moment', value: Timestamp }                  // a date with its time
```

- No path crosses the IPC: an app's display name and a top-level folder's own name, as part 01 already allows; a
  category is its id, named by the dictionary.
- `values` of every series have the length of `scans`.
- A category's name and icon are the registry's now; one the registry no longer has is not shown.

### 9. On screen

**The header** of History keeps its title; its subtitle becomes "How your disk changed, and what Fresher removed." Under
it, the tabs (`Tabs`, label "What History shows"): **Disk over time**, **Cleanups**. The sidebar opens Disk over time;
the back link of one cleanup opens Cleanups. `Screen` `{ kind: 'cleanups' }` gets `tab?: 'disk' | 'cleanups'`.

**The disk card** (`Tile` as a `section`, labelled by its `h2`):

```
 (chart icon)  Your disk over time                                  412 GB used of 994 GB
               Used space at each scan. Fresher looks only when you scan, so a line only joins two scans.

   420 GB ┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄
                          ┆ macOS 27.2                                              ●
   400 GB ┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┆┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄ ╱ ┄┄┄┄┄┄
            ●─────●- - - -●─────●─────●                                ●─────●
   380 GB ┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄
   Nov 2, 2026                                                               Dec 15, 2026

   ● Used space     ┆ macOS updated     - - No scan for more than two weeks
```

- Round icon `ChartLine` in the accent chip, the title, the text; on the right the used space of the newest scan with a
  volume and the capacity, the size large (`ui.screen.history.disk.now`). No volume known: the right side is empty.
- The chart (`TimelineChart`, size `large`): 200 px high, as wide as the card. The x axis is time: each dot stands at its
  scan's time between the first and the last scan. The y axis has up to three round ticks with their sizes, no two that
  read the same, from a little below the smallest to a little above the largest value, so the changes show (the axis
  does not start at zero, and the ticks say so); it spans at least 1 % of the largest value, so a small move looks
  small. Lines and dots in `--part-files-and-apps`; a `joined` link solid 2 px, a `gap` dashed; the dots 4 px
  in radius. A macOS mark is a dashed vertical line in `--part-mac-os` with "macOS 27.2" above it. The grid lines in
  `--border-subtle`, the tick and date labels in `--text-secondary`. The first and the last scan's dates under the axis.
- Every dot has a title, "Dec 6, 2026: 400 GB used"; the chart is an `img` named "Used space at each scan: 6 scans, from
  Nov 2, 2026 to Dec 15, 2026". Dots are not focusable: the comparison below reads any value with the keyboard.
- The legend shows only what the chart draws: the used space always; the macOS mark and the dashed line only when
  present.
- One scan only: the chart with its one dot in the middle, and under it "One scan so far. Scan again on another day to
  see how your disk changes." No scan: an empty state (history icon) "No scans remembered yet", "Each scan you make is
  remembered here, so you can see how your disk changes." A problem: a warning notice "The history of your scans cannot
  be read" with its reason, and nothing else on the tab.
- No dot has a volume: the card shows the "No disk space was recorded" line in place of the chart (scans of 0.2 and
  older), and the sections below as usual.

**Categories over time** (`SectionSeparator`), then the line "The space each category took at each scan", then a grid of
tiles (3 columns from 1 100 px, 2 below; the narrowest window is 900 px):

```
 (icon)  Xcode build data                (icon)  App caches                  (icon)  Downloads
         12.4 GB on Dec 15, 2026                 5.3 GB on Dec 15, 2026              2.1 GB on Dec 15, 2026
         4 GB more since Nov 20, 2026            1.1 GB less since Dec 1, 2026
         ●──●──●- - -●──●                        ●──●──●  ●──●                       ●  ●──●
```

- Each tile: the category's icon in the chip of its danger level, its name (dictionary), its newest value and that
  scan's date, the change when there is one ("{size} more since {date}" in `--accent-text`, "{size} less since {date}"
  in `--level-safe-fg`), and a small `TimelineChart` (48 px high, no axis, no labels, dots 2.5 px) in its danger level's
  colour (`--level-<level>-fg`). Partial values are hollow dots. The x axis of every tile spans the same first and last
  scan as the big chart, so tiles line up in time.
- The tiles are not buttons: a category's details are on Clean up.
- No tile: neither the separator nor the line.

**Compare two scans** (`SectionSeparator`), only with two scans or more:

```
 From  [ Nov 20, 2026, 9:14 AM            v ]      To  [ Dec 15, 2026, 6:02 PM             v ]

 ┌ (disk icon)  Used space                                                       32 GB more ┐
 │              From 380 GB to 412 GB. Everything on the disk counts here: macOS, apps and other accounts too. │
 └───────────────────────────────────────────────────────────────────────────────────────────┘
 You cleaned 4 GB with Fresher between these scans.

 ┌ Apps and folders ──────────────────────────┐   ┌ Categories ────────────────────────────────┐
 │ (app)    Recorder     ==========  +3.1 GB   │   │ (icon) Xcode build data  ========  +4 GB   │
 │          App data                          │   │ (icon) App caches        ===       −1.1 GB │
 │ (folder) Archive      =====       −1.6 GB   │   │ and 2 more                                 │
 │          Folder in your home               │   └────────────────────────────────────────────┘
 └────────────────────────────────────────────┘
 macOS was updated to 27.2 in between, so some of it may come from the update.
 One of the two scans could not read everything. What it missed is left out.
```

- Two `Select`s, From and To, each listing every scan newest first by its moment ("Dec 15, 2026, 6:02 PM"; a partial
  scan adds ", not read in full"). To offers only scans after From; From only scans before To. Changing either asks the
  core again; while it answers, the previous result stays, dimmed.
- **The disk tile**: icon `HardDrive`, "Used space", "From {from} to {to}." and the note on what it counts; on the right
  "{size} more" (`--accent-text`), "{size} less" (`--level-safe-fg`) or "About the same" (`--text-secondary`). Absent
  when `disk` is null.
- **The cleaned line** only when above zero, in the style of the screen's quiet lines.
- **The two lists** side by side from 1 100 px, stacked below; each a `Surface` with its heading and a `ul`: per line an
  icon (`AppWindow`, `Folder` or the category's icon), the name (and for apps and folders their kind under it, part 01's
  texts), a thin bar, and the move: "+3.1 GB" in `--accent-text` with an `--accent-fill` bar, "−1.1 GB" (a minus sign)
  in `--level-safe-fg` with a bar of the same colour. Bars are each move against the largest of its list, never under
  2 %, hidden from assistive technology. "and {count} more" under a list with more. A list with no line is not drawn.
- Both lists empty: the line "No app, folder or category Fresher could compare changed by 100 MB or more." (`{size}`
  from `min`).
- **The notes** in quiet lines under the lists, in the core's order, then the macOS line.
- A long name is cut with an ellipsis and has its full text as `title`; a number never wraps.

### 10. What part 03 takes

- `growth::change` and the three predicates: "keeps growing" is a run of `change`s over three points or more, in one
  direction, each pair comparable.
- `history::timeline`'s series and links: an analyzer's run is the same "newest unbroken run" as a tile's change.
- `PastPoint` with its outcome and volume; `is_older_form` (an analyzer needs three points of the new form).
- `cleaned_since` with two moments, as the comparison uses it, for "came back after a cleanup".
- `HistoryRules` and `GrowthRules` as the place for its thresholds (rule 5: thresholds are data).
- The tab Disk over time as the place where its findings could be shown, beside the tiles.

## Edge cases

- A scan stopped by the user leaves no point, so it is not on the chart.
- A sandbox, a demo and the e2e tests have their own data folders: their history is never the user's.
- A history moved from another Mac: the used line breaks on another capacity; folders compare by name, as in part 01.
- 130 points and 60 categories: the IPC carries about 8 000 small values, well under 1 MB of JSON.
- Two points with the same time: the last one is taken for the pair; both are drawn.
- A scan made while the tab is open is not on it until the tab is opened again.
- `compare_scans` while a scan or a cleanup runs: it reads the files under the store's lock; it is never refused.

## Tests

- core: the change both ways for each rule of part 01; the timeline's links, tiles and runs; the pair; the notes.
- store: the volume, the outcome and the apps' names read back; a line of 0.3 without them.
- engine: nothing is read until asked; the ignore lists now; `by_status`; the journal between two scans; problems.
- app/tauri: the two commands, the bindings, the classification of reads.
- interface: the chart's geometry and drawing; the tabs; the card, the tiles, the comparison, its notes; keyboard,
  axe, visual baselines.
- sandbox: `history.toml` with several earlier scans; e2e with the real scanner and a real points file.

## Steps

The steps go in this order; each is one commit that passes the hooks.

| #   | Step                                                                       | Status      | Modules                               |
| --- | -------------------------------------------------------------------------- | ----------- | ------------------------------------- |
| 01  | [A past point keeps its volume, outcome and app names](./01-past-point.md) | ✔️ done     | core, store, engine                   |
| 02  | [The change between any two points](./02-change.md)                        | ✔️ done     | core                                  |
| 03  | [The timeline and the comparison, in the core](./03-timeline.md)           | ✔️ done     | core                                  |
| 04  | [The history in the engine, read when asked](./04-engine.md)               | ✔️ done     | engine                                |
| 05  | [The commands, the bindings and the moment](./05-commands.md)              | ✔️ done     | core, app/tauri, app/ui               |
| 06  | [The timeline chart](./06-chart.md)                                        | ✔️ done     | app/ui                                |
| 07  | [History: the tabs, the disk, the tiles, two scans](./07-screen.md)        | ✔️ done     | app/ui                                |
| 08  | [The sandbox and the end-to-end tests](./08-sandbox-e2e.md)                | ✔️ done     | sandbox, app/tauri, e2e, app/ui, docs |
| 09  | [The docs and the test cases](./09-docs.md)                                | ✔️ done     | docs                                  |

Nothing is shown before step 07. Step 06 needs none of 01 to 05.

## Open questions

None is left open; each got its recommended answer, below, for the user to confirm or overrule in the walk.

## Decisions

- 2026-12-14, the user: points only; no folder trees in 0.5.0.
- 2026-12-04, the user: everything is named in plain words, never by a bare path; 0.5.0 has charts.
- 2026-12-04, the user: what is ignored is excluded entirely; restoring it starts its history again.
- 2026-11-25, the user: nothing is read, scanned or restored at start; only the user's presses read the disk.
- 2026-12-15, the user: "start the implementation, work autonomously, take the recommended decisions".

## Agent's calls (to check)

1. **No mockup round**: the roadmap said "mockups first"; in autonomous mode the recommended variant is built and shown
   in the walk instead. **Variant A**: two tabs on History (Disk over time, Cleanups), the disk card, the category
   tiles, the comparison; not B (a new sidebar item) nor C (one long page).
2. **Dots and straight lines, no fill and no smoothing**: x is real time, a dot per scan, a solid line between two
   comparable scans, dashed after more than 14 days, no line where they are not comparable.
3. **The disk line is the volume's used space**, a fact for every point since 0.3.0, joined only on the same capacity;
   the card says it counts macOS and other accounts too. What Clean up offered over time is not drawn: it moves with
   open apps and ignore lists, not only with bytes.
4. **History measures a category by `whole`**, the space it takes; Clean up's "Grew by" stays the smaller of `whole` and
   `size`. The two screens may say different numbers for the same dates, each true of what it names.
5. **Shrinking is told on History**, in the comparison and on the tiles, though not on Clean up.
6. **`by_status` categories have no tile and are not compared**: they fill up by a change of status.
7. **What is ignored now is not shown on History**: categories, modules and top-level folders hidden now. The past
   points are not rewritten; restoring shows them again, with their breaks where `without` differs.
8. **Points of 0.3 and 0.4 serve the disk line and folders only**; categories and apps start at the first scan of 0.5.0,
   and a note says why.
9. **The default pair is the newest scan and its Clean up reference**, so History and the card agree on "since".
10. **The numbers**: 12 tiles, 8 lines a list, 14 days for a dashed line, 100 MB from `GrowthRules::DEFAULT`; one value
    `HistoryRules::DEFAULT`, not settings.
11. **History opens on Disk over time**; the cleanups move to a second tab, and a cleanup's back link opens it. The
    visual baselines of the cleanups change by the tab row.
12. **A text argument `moment`** (a date with its time) names a scan in the choices, since two scans of a day happen.
13. **The history is read on each opening of the tab and each choice of a pair**, not again when a scan ends while the
    tab is open.
14. **A pair the file no longer has answers `null`**, and the interface reads the history again, instead of a new error.
15. **A move of the used space under 100 MB is "about the same"**, like any other.
16. **A tile's change is over its newest unbroken run**, not since the first scan, so a break (a revision, an ignore)
    never adds two unrelated values.
17. **The y axis of the big chart does not start at zero**: changes of a few GB on a large disk would be flat; the ticks
    show the range.
18. **History still shows High-danger categories when the High switch is off**: History describes the disk and offers
    nothing to remove; the switch governs what is offered. One line to change (`withheld` in `shown()`) if you disagree.
19. **A file that is not a points file reads as no scans yet**, not as a notice. This is part 01's store behaviour: it
    reads such a file as empty and the next scan moves it aside. A newer or unreadable file is a notice. Changing it
    would touch part 01's growth for a rare case.
20. **The default pair falls back to the nearest earlier scan with another time** when two scans share one second, so
    the pair is never two equal times. In that edge case the pair may differ from the Clean up card's.
21. **The chart of one scan shows no dates on its axis**: the first and the last date are the same, so it says
    "One scan so far" and nothing else.

## Conclusions

**Built on 2026-12-15** on `feat/010-charts`, with subagents: each step one commit and one review, the fixes of the
reviews committed on top. The steps are done; the part stays in progress because **the user has not walked it yet**; the
walk is in the [global plan](../readme.md#the-walk-of-the-charts), cases
[HI-01 to HI-05](../../../test-cases/history.md).

**Merged into `main` before the walk** on the same day, at the user's word (translated): "merge into main, mark the
check as deferred, I will look at everything later". The walk waits in
[deferred](../../../deferred/walks-before-0.5.0.md) with those of 064 and part 01.

What the app does now: History opens on **Disk over time**: the used space at each scan as dots, with a solid line only
where two scans may be compared and a dashed one after more than 14 days, a mark where macOS changed, a tile for each of
up to 12 categories, and two scans compared (the disk, apps and folders, categories, what was cleaned in between, and
the notes). The cleanups are on the second tab.

### Measured

By hand in release on a full 1 MiB file (53 points, 60 categories each, 30 apps and 20 folders) and a 4 MiB journal
(500-item cleanups); the quickest of ten runs, the same in three runs. The limit is 100 ms for each.

- **`get_history`**: 2.1 ms. The points file is 1.04 MB.
- **`compare_scans`**: 15.6 ms, with the journal of 4.3 MB read.

### Where the code differs from the design

The design and the steps were not rewritten except where noted; the code is the truth where they differ.

- The core's history is the folder `crates/core/src/history/`, not one file: `timeline.rs`, `compare.rs`, `view.rs`.
  `growth` became a folder too (`growth/change.rs` holds the change between two points).
- A file that is not a points file reads as an empty history, not a notice (call 19); the design's edge-case line was
  amended.
- The default pair skips scans of the same second (call 20); High categories are shown with the switch off (call 18).
- `compare_scans` puts a reversed pair in order; the mock does the same, as the engine does.
- A text argument `moment` is stored in the journal in its `Date` form; no format change.
- The chart keeps its own types; `ui/screens/history/to-points.ts` maps the core's series to it. One new text key,
  `ui.screen.history.date`, was needed for the axis.
- Two stories were left out of the gallery because of the axe check (the busy chart). The layout of the card and of the
  comparison changes at 800 px with container queries, not the window's width.
- The sandbox's fake disk is larger (`sandbox_disk` takes what the largest `used_less` needs), so a case of 6 GB less is
  possible; the goldens of the other sandboxes did not change. The cases for Archive and Recordings are negative, since
  they are never offered for cleanup.
- Part 01's growth tests were not changed. The shared predicates of part 01 were made visible inside the crate and the
  comparison keeps its own check that a size is known in full, so nothing part 01 said silent became loud.

### What the reviews found

- Step 05: the mock refused a reversed pair that the engine accepts (fixed).
- Step 06: two scans in one second gave the same React key; negative ticks and a negative plot width (fixed).
- Step 07: the card of one scan told the same date twice; some test data was a state the core cannot make (a +40 MB line
  under a 100 MB limit, a note without its cause, a linked partial value), so its baselines showed a false trend (fixed
  in the data and the baselines).
- Step 08: the keyboard test found that a change of tab moved the focus to the heading; fixed in
  `screens/screen-stack.tsx` with a test. The e2e test of a damaged file now says what it asserts.
- Parked, minor: a duplicate row from a damaged points line; no test at the exact boundary of a cleanup's time; a flat
  series at 0 draws on the bottom edge; the comment at `journal/records.rs` about `moment`.

### Left for the walk

[HI-01 to HI-05](../../../test-cases/history.md), the agent's calls above, and the look of the chart on a real home. No
mockup round was made (call 1): if the layout is not what the user wants, it changes in one pass.
