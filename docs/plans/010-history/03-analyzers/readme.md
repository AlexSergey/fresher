# 010/03 — Analyzers: what keeps growing, and what came back after a cleanup

**Status:** 🔨 in progress (built, not walked) · **Version:** 0.5.0 · **Date:** 2026-12-15 · **Modules:** core, engine, testing, app/tauri,
app/ui, sandbox, e2e, docs

The draft is [`../readme.md`](../readme.md); part 01, growth, is designed in [`../00-design.md`](../00-design.md), part
02, the charts and two dates, in [`../02-charts/readme.md`](../02-charts/readme.md); both are built. This file designs
part 03 in full and lists its steps. Where a step and this design differ, the design wins.

## Intent

The user (2026-12-04, 2026-12-14, translated): 0.5.0 is "growth brought to a finish, with charts and analyzers". The
draft's goal 6: "**Analyzers** read the history: what keeps growing scan after scan, what came back after a cleanup;
each finding says what and how fast, never acts", with the agent's call 6 of the draft: "at least three points before
they call anything a trend; their thresholds are data (rule 5)". On 2026-12-15 the user said (translated): "start the
implementation, work autonomously with subagents, take the recommended decisions; when done, merge into main". No
question is left open: each got its recommended answer, recorded below as an agent's call.

## Goals

1. **What keeps growing**: an app, a top-level folder of the home or a category that grew at every one of the user's
   last scans, three at least, is named, with how much it grew, since when, over how many scans and about how much a
   day.
2. **What came back after a cleanup**: a category the user cleaned with Fresher that takes more room again is named,
   with what was cleaned and when, how much came back since, and about how much a day.
3. **No false finding.** Every finding is measured between scans that may be compared under the rules of parts 01 and
   02. Anything not comparable is silent; a finding missed is far better than a wrong one.
4. **Never acts.** A finding is a sentence on History, not a button, not a notification, not a suggestion to remove.
5. Nothing is read before the user opens History; `get_history` stays under 100 ms with a full points file and a 4 MiB
   journal.

## Non-goals

- Folder trees and anything below a top-level folder (part 04, not in 0.5.0).
- "Keeps shrinking", or a finding about the disk's used space as a whole.
- An app or a folder that "came back": the journal names the category of each item it removed, not its app or folder.
- A finding on Clean up, on Apps, in the sidebar, in a notification, at start or in the background.
- A button that acts on a finding, a "maintenance list", personal rules.
- A new setting, a new dependency, a new command, any change to what a scan or a cleanup writes.

## What the code has today

- **The points** are read as `PastPoint` (`crates/core/src/past.rs`): time, macOS, outcome, volume, categories (with
  `whole` since 0.5.0), the empty ones, apps (with `data`, `names`, `installed`, the name) and folders.
  `PastPoint::is_older_form()` tells a point of 0.3 or 0.4.
- **The predicates** (`crates/core/src/growth/rules.rs`, `pub(crate)`): `comparable_category(id, to, from, between)`
  answers both `Known` values (revision, size, `whole`, `without`) when the two may be compared; `comparable_app` and
  `comparable_folder` answer both entries. They refuse a partial size, another revision, another `without`, a break in
  a point between, an app not installed in both or with other `names`, `Library`, `Applications` and hidden folders.
- **`Moved::of(from, to, min)`** (`growth/change.rs`) gives the direction and the amount, `None` under `min`.
- **The timeline** (`crates/core/src/history/timeline.rs`) links each value to the scan just before only when the two
  may be compared and the scan is later; a tile's change is over its newest unbroken run. `HistoryRules` (`history/mod.rs`)
  holds `gap` (14 days), `tiles` (12) and `listed` (8).
- **The engine** (`crates/engine/src/history.rs`) reads the points only in `history()` and `compare()`, and builds
  `Now`: `shown(id)` (registry, not `by_status`, not ignored now) and `folder_shown(name)` (not at or below an ignored
  path now).
- **What was cleaned** (`crates/engine/src/cleanup/since.rs`): `cleaned_since(ports, since, now, ignored)` sums the items
  of every cleanup begun in that time that went and were not put back, less what the ignore lists hide now, in all and
  per category. The journal's `since(at)` answers each cleanup with its `begin.at` and items (`category`,
  `sizes.allocated`).
- **History's tab Disk over time** (`app/ui/src/screens/history/disk-history.tsx`): the disk card, "Categories over time"
  (a grid of `CategoryHistoryTile`), "Compare two scans". Opening the tab calls `get_history`; nothing reads the journal
  until the Cleanups tab or a comparison.

## The design

### 1. Two patterns, one finding

A **finding** is one subject, one pattern, and its measure:

| Part      | What                                                                                              |
| --------- | ------------------------------------------------------------------------------------------------- |
| `subject` | a category (its id, icon and danger level now), an app (its name at the newest scan), or a folder |
| `pattern` | `keeps-growing`, or `came-back` with what was cleaned and when                                    |
| `by`      | how much it grew, from the first scan of the measure to the newest                                |
| `since`   | the time of that first scan                                                                       |
| `scans`   | how many scans the measure spans, both ends counted                                               |
| `perDay`  | about how much a day: `by` over the days from `since` to the newest scan, rounded down            |

**A finding speaks of now**: its measure always ends at the **newest scan** of the file. A subject the newest scan does
not know, or knows only partly, has no finding.

### 2. What keeps growing

For each subject of the newest scan `n` (its categories, its apps, its folders), walk back from `n`:

- **A step** from scan `i - 1` to scan `i` **holds** when the subject may be compared between the two
  (`comparable_category`, `comparable_app` or `comparable_folder` with no point between), scan `i` is later than scan
  `i - 1`, and the value **grew**: strictly more bytes at `i` than at `i - 1`.
- **The run** is the longest stretch `k..=n` whose every step holds.
- **It keeps growing** when the run holds at least `rules.run` scans (3), spans at least `rules.span` (3 days, from
  `at[k]` to `at[n]`), and grew by at least `rules.least` (100 MB) from `k` to `n`.

The value is measured as on History: a category by `whole` (an `empty` entry a complete zero), an app by `data`, a folder
by `size`. A step that did not grow, a shrink, a partial size, another revision, another `without`, an app uninstalled
or with other data folders, an older point (for categories and apps), a scan dated before the one before: each ends
the run there. A gap of weeks does not end it (the two scans may be compared; the rate is an average), nor does a macOS
update.

### 3. What came back after a cleanup

For each category of the newest scan `n` that is shown:

- **The cleanup**: the newest cleanup in the journal that removed something of the category (items that went and were
  not put back, not hidden by the ignore lists now). None: no finding.
- **The base** is the first scan, in the file's order, made after that cleanup: index `b`. No such scan, `b == n`, or
  `b == 0` (no scan kept from before the cleanup): no finding (a scan before the cleanup and a second scan after it are
  needed to measure).
- **What was cleaned** is the sum of that category over every cleanup made after the scan just before the base
  (`past[b - 1]`) and before the base; `cleanedAt` is the time of the newest of them. Less than `rules.least`: no
  finding.
- **A put back**: an item of the category, of any cleanup in the journal, put back after `past[b - 1]`: no finding,
  since what came back may be the user's own put back. The engine passes, with each cleanup, when an item of each of
  its categories was last put back (a part of an item counts; ignored or not); a cleanup begun before the oldest scan
  kept passes only its put backs, never what it removed.
- **It came back** when the category may be compared from `b` to `n` (`comparable_category(id, past[n], past[b],
  &past[b + 1..n])`), every scan from `b` to `n` is later than the one before, the span from `at[b]` to `at[n]` is at
  least `rules.span`, and `whole` grew from `b` to `n` by at least `rules.least`.

**Measured from the first scan after the cleanup**, never from "the scan before, less what was cleaned": the journal's
sizes and the point's `whole` are two measures, and their difference is not a value Fresher read. So what came back
between the cleanup and the base is not counted: a finding is smaller than the truth, never larger. The text says
"since your scan on {date}", which is exactly what was measured. Agent's call 3.

### 4. One finding per subject, the largest first

- A category found both ways is told once, as `came-back` (it says more).
- Findings are ordered by `by`, the largest first, then by the subject's key (a category's id, else the name), then
  categories before apps before folders; the first `rules.findings` (6) are told, the rest dropped without a count.
- Categories: only those `shown` answers for (in the registry now, not `by_status`, not ignored now). Folders: only
  those `folder_shown` answers true for, and never `Library`, `Applications` or a hidden one (the predicate's rule).
  Apps: as the comparison of part 02, by their display name at the newest scan.

### 5. The numbers are data

`HistoryRules` gets four fields; `DEFAULT` holds the values. Nothing is a setting.

| Field      | Default         | What                                                                     |
| ---------- | --------------- | ------------------------------------------------------------------------ |
| `run`      | 3               | the fewest scans in a run that keeps growing                             |
| `span`     | 3 days (259200) | the least time, in seconds, a finding's measure covers: a rate needs time |
| `least`    | 100 MB          | the least growth told, and the least cleanup that can "come back"        |
| `findings` | 6               | how many findings are told                                               |

`least` equals `GrowthRules::DEFAULT.min`, the threshold of every other line on History; it is a field of its own so
the walk can move it alone.

### 6. Where each false finding goes

| What happened                                                             | What the analyzers do                                                     |
| ------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| Two scans only, or three within a day                                     | no run of 3 scans over 3 days: silent                                     |
| A value that did not move between two scans                               | the step does not grow: the run ends there                                |
| An app open at one scan, closed at another                                | categories are measured by `whole`, which did not move: no step grows     |
| A category's revision changed, or something was ignored or restored       | the step may not be compared: the run ends; a came-back is silent         |
| A scan that could not read the subject in full                            | its value is partial: the run ends there                                  |
| A scan of 0.3 or 0.4 in the run                                           | no `whole` or `data`: a category or app run ends; folders still compare   |
| The subject is ignored now, `by_status`, or unknown to the registry       | not found at all                                                          |
| The clock jumped: a scan dated before the one before                      | the step does not hold                                                    |
| A cleanup put back, skipped or failed                                     | it removed nothing: not a cleanup of the category                         |
| An item of the category put back after the scan before the base           | what came back may be the put back: a came-back is silent                 |
| No scan kept from before the cleanup                                      | nothing to sum it against: a came-back is silent                          |
| A cleanup after the newest scan, or one scan after it                     | nothing to measure: silent                                                |
| Regrowth between the cleanup and the first scan after it                  | not measured, not told: the finding is smaller than the truth             |
| A history unreadable or newer                                             | the problem, no finding (as today)                                        |
| A journal unreadable or newer                                             | no `came-back`; `keeps-growing` still told; logged at each opening of History, no path |

### 7. Reading, and when

- The findings ride on `get_history`: computed when the user opens the tab Disk over time, from the points file and,
  now, the journal's cleanups since the oldest kept scan, **read only when the history holds at least 3 scans**
  (`CAME_BACK_SCANS`: no came-back can exist with fewer; as built). Never at start, never in `get_overview`, never when a scan
  ends, never in the background. Agent's call 1: opening the tab now reads the journal too; part 02 read it only for
  a comparison or the Cleanups tab.
- The engine sums each cleanup by category (section 3) with the ignore lists of the moment, as `cleaned_since` does,
  and the time each category was last put back, and passes the core only times, category ids and sizes: no path reaches the core's analysis, the IPC or a log.
- The limit stays 100 ms for `get_history` on a full 1 MiB points file and a 4 MiB journal, measured by hand in release
  as in part 02.

### 8. What the interface gets

No new command: `History` gets one field. In TypeScript the type is `HistoryFinding` (Rust `Finding` with
`#[ts(rename)]`), since a scan's `Finding` is already there. Sizes are numbers of bytes; every amount, rate, order and threshold comes
from the core.

```
History           + { findings: Finding[] }       // at most 6, the largest growth first; [] when nothing is found
Finding           { subject: FindingSubject, pattern: Pattern, by: ByteSize, since: Timestamp, scans: number,
                    perDay: ByteSize }
FindingSubject    { kind: 'category', category: CategoryId, icon: CategoryIcon, danger: DangerLevel }
                  | { kind: 'app', name: string }
                  | { kind: 'folder', name: string }
Pattern           { kind: 'keeps-growing' } | { kind: 'came-back', cleaned: ByteSize, cleanedAt: Timestamp }
```

- No path crosses the IPC: an app's display name and a folder's own single name, as parts 01 and 02 already allow.
- `History::failed` and a history with fewer than two scans have no finding.

### 9. On screen

On the tab Disk over time, a new section **between the disk card and "Categories over time"**, only when `findings` is
not empty (no heading, no line, no empty box otherwise):

```
 ── Look at what keeps growing ─────────────────────────────────────────────────────────────────────────
 Fresher found these in your scans. It only tells you: nothing is removed.

 ┌──────────────────────────────────────┐ ┌──────────────────────────────────────┐ ┌──────────────────────
 │ (folder) Renders                     │ │ (icon) App caches                    │ │ (app) Recorder
 │          Folder in your home         │ │ ↻ Growing again after a cleanup      │ │       App data
 │ ↗ Grew at each of your last 4 scans  │ │ You cleaned 2 GB of it on Nov 25.    │ │ ↗ Grew at each of your
 │ 156.3 MB more since Nov 21, 2026     │ │ 103.9 MB more since Dec 3, 2026      │ │ 101.5 MB more since Dec 8
 │ About 6.5 MB a day                   │ │ About 8.7 MB a day                   │ │ About 14.5 MB a day
 └──────────────────────────────────────┘ └──────────────────────────────────────┘ └──────────────────────
```

- **The separator** `SectionSeparator` "Look at what keeps growing" (a heading that says what to do), then one quiet
  line: "Fresher found these in your scans. It only tells you: nothing is removed."
- **The grid** is that of the category tiles (three columns on a wide card, two on a narrow one, the same container
  rule), one `Tile` (as `article`, labelled by its name) per finding, in the core's order.
- **A category**: its icon in the chip of its danger level, the `Tile`'s tone its danger level, its name from the
  dictionary. **An app or a folder**: the `AppWindow` or `Folder` icon in a neutral chip as the comparison's lists draw
  it, its name, and its kind under it (part 01's texts "App data", "Folder in your home"); no tone.
- **The pattern** in `--accent-text`, with a small icon hidden from assistive technology: `TrendingUp` and "Grew at each
  of your last {count} scans", or `RotateCw` and "Growing again after a cleanup". A came-back then says "You cleaned
  {size} of it on {date}."
- **The measure**: "{size} more since {date}", then "About {size} a day", in `--text-secondary`, numbers never wrapped.
- A finding is not a button and has no link: the category's details are on Clean up, the folder's on Largest. A long
  name is cut with an ellipsis and has its full text as `title`.

The texts, exactly:

| Key                                           | Text                                                                      |
| --------------------------------------------- | ------------------------------------------------------------------------- |
| `ui.screen.history.findings`                  | Look at what keeps growing                                                |
| `ui.screen.history.findings.text`             | Fresher found these in your scans. It only tells you: nothing is removed. |
| `ui.screen.history.finding.keeps-growing.one` | Grew at each of your last {count} scans                                   |
| `ui.screen.history.finding.keeps-growing.other` | Grew at each of your last {count} scans                                 |
| `ui.screen.history.finding.came-back`         | Growing again after a cleanup                                             |
| `ui.screen.history.finding.cleaned`           | You cleaned {size} of it on {date}.                                       |
| `ui.screen.history.finding.grew`              | {size} more since {date}                                                  |
| `ui.screen.history.finding.rate`              | About {size} a day                                                        |

### 10. How the sandbox shows it

`fixtures/sandboxes/history.toml` keeps its four earlier scans and its cases; it gets:

- **A folder that keeps growing**: `Renders`, 1 MB at 24 days, 2 MB at 12 days, 3 MB at 3 days (absent at 40 days), and
  a file of 150 MiB in it now. After the scan: four scans each larger, over 24 days, about 156 MB: **Renders keeps
  growing**, larger than App caches' growth, so the folder's tile comes first. Before the scan the earlier three grew by 2 MB only: no finding, no section.
- **A category that came back**: App caches takes 2 GB at 24 days (a value of its own; the others stay 1 MB), and a new
  table `[[cleaned]]` writes one cleanup of 2 GB of `app-caches.library-caches` at 20 days into the sandbox's journal.
  The first scan after it (12 days, 1 MB) is the base; after the scan, App caches holds about 105 MB: **App caches came
  back**, "You cleaned 2 GB of it on …", measured since the scan of 12 days ago.
- **Negatives**: Recordings (grew only since the last scan: two scans), Drafts (did not grow between 12 and 3 days),
  Interviews (two scans) and Archive (shrank) are not found; App caches is not told as keeps growing (came-back wins).
- **A new expectation** `[[case.found]]` (`kind`, `name`, `pattern = "keeps-growing" | "came-back"`, `shown`), checked
  by the sandbox autotest on `engine.history().findings`, and one line each in `EXPECTED.md`.

The cleanup written by `[[cleaned]]` is on the Cleanups tab too, one item that is not in the Trash, so it cannot be put
back (agent's call 16). The timeline, the tiles and the default comparison of part 02 are unchanged: App caches' tile
still runs from the oldest scan; the comparison of the oldest scan and the new one now says "You cleaned 2 GB with
Fresher between these scans".

### 11. The test cases by hand

Added to [`docs/test-cases/history.md`](../../../test-cases/history.md) by step 07, in its style, after HI-05:

- **HI-06 What keeps growing, in a sandbox.** `rm -rf sandbox/history && npm run dev:sandbox -- history`. Open History
  before scanning: no section "Look at what keeps growing". Scan, open History again: the section is between the disk
  card and Categories over time, with two tiles. **App caches**: "Growing again after a cleanup", "You cleaned 2 GB of
  it on" the date of 20 days ago, "… more since" the date of 12 days ago, "About … a day". **Renders**: "Folder in your
  home", "Grew at each of your last 4 scans", "… more since" the date of 24 days ago. Recordings, Drafts, Interviews and
  Archive are not there. Nothing in the section is a button. At 900 px no number is cut.
- **HI-07 Ignore and restore a finding.** Ignore the folder Renders (Largest, or Settings): History has no Renders
  finding. Ignore the category App caches: its finding is gone too, and with no finding the section is gone. Restore
  both, open History again: both are back.
- **HI-08 A real Mac.** A real home with at least three scans a few days apart since 0.5.0. Open History: is each
  finding true of what you know of your Mac? Is a category you cleaned with Fresher told as coming back, from the scan
  after the cleanup? Are 3 scans, 3 days and 100 MB the right thresholds, are 6 findings enough? Note the time to open
  History: you must not see a wait.

Each case gets its row in the results table of `docs/test-cases/README.md` (`—` for the past releases). HI-02 is
amended: the comparison of the oldest scan and yours says "You cleaned 2 GB with Fresher between these scans".

## Edge cases

- Fewer than three scans, or three within three days: never a finding; the section is absent.
- Two scans with the same time: the step does not hold (not later).
- The newest scan is partial: what it read in full is measured, what it did not is silent.
- A cleanup of several categories counts for each of its categories; an uninstall's items count for their own
  categories.
- Two cleanups of a category between two scans: their sum, dated by the newer.
- A category cleaned and ignored since: not shown. An item of a cleanup under a path ignored now: not counted, as part
  01 does.
- An app renamed between scans: one app (by its bundle id), named as at the newest scan.
- A sandbox, a demo and the e2e tests have their own data folders: their findings are never the user's.
- 130 points, 60 categories, 30 apps and 20 folders: at most 110 subjects, each walked back over at most 130 scans; the
  measure stays well under the 100 ms of the whole call.

## Tests

- core: each rule of sections 2 to 5, negative first; the threshold exactly told; the order and the limit.
- engine: each cleanup summed by category; the findings in `history()`; the ignore lists now; `by_status`; a put back;
  an unreadable journal; nothing read until asked.
- app/tauri: the bindings of `Finding`, `FindingSubject`, `Pattern`.
- interface: the section and its absence; the tile of each subject and pattern; the texts; axe; the visual baselines of
  History and the new stories.
- sandbox: `history.toml` with a run, a cleanup and their negatives, `[[case.found]]`, its golden.
- e2e: with the real scanner and a real points file, a folder grown at three scans keeps growing, two scans do not; the
  Playwright flow of History shows the findings.

## Steps

The steps go in this order; each is one commit that passes the hooks; one implementer at a time.

| #   | Step                                                                           | Status      | Modules                                |
| --- | ------------------------------------------------------------------------------ | ----------- | -------------------------------------- |
| 01  | [The findings, in the core](./01-findings.md)                                  | ✔️ done     | core                                   |
| 02  | [What each cleanup removed, by category](./02-cleanups.md)                     | ✔️ done      | engine                                 |
| 03  | [The findings in `get_history`, and their bindings](./03-history.md)           | ✔️ done      | core, engine, testing, app/tauri, app/ui |
| 04  | [Look at what keeps growing, on History](./04-screen.md)                       | ✔️ done      | app/ui                                 |
| 05  | [The sandbox: a run that keeps growing and a cleanup that came back](./05-sandbox.md) | ✔️ done   | sandbox, app/tauri, fixtures, docs |
| 06  | [The end-to-end tests](./06-e2e.md)                                            | ✔️ done      | e2e, app/ui                            |
| 07  | [The docs and the test cases](./07-docs.md)                                    | ✔️ done      | docs                                   |

Nothing is shown before step 04. All seven steps are done (2026-12-15).

## Open questions

None is left open; each got its recommended answer, taken in autonomous mode, for the user to confirm or overrule in
the walk:

1. How many scans make a trend? **Three**, over three days at least (the draft's call 6).
2. From what is "came back" measured? **From the first scan after the cleanup**, not from the scan before less what was
   cleaned (section 3).
3. Where are the findings shown? **On History's tab Disk over time**, above the category tiles; not on Clean up.
4. May a finding act, or link to Clean up? **No**: it tells, nothing more.
5. Apps and folders too? **Yes** for "keeps growing"; "came back" is for categories only.
6. A new command, or part of `get_history`? **Part of `get_history`**: one read when the tab opens.
7. "Keeps shrinking"? **Not told.**

## The user's decisions

- 2026-12-15, the user (translated): "restore the context, start the implementation, work autonomously with subagents,
  take the recommended decisions; when done, merge into main, I will check everything later". This part is built
  autonomously with the recommended answers, and **merged into `main` before the walk**, like parts 01 and 02.
- 2026-12-14, the user: points only; no folder trees in 0.5.0.
- 2026-12-04, the user: everything is named in plain words, never by a bare path; 0.5.0 has analyzers.
- 2026-12-04, the user: what is ignored is excluded entirely; restoring it starts its history again.
- 2026-11-25, the user: nothing is read, scanned or restored at start; only the user's presses read the disk.

## Agent's calls (to check)

1. **The findings ride on `get_history`**, so opening the tab Disk over time now reads the journal's cleanups too (part
   02 read it only for a comparison or the Cleanups tab). No new command, no new loading state.
2. **"Keeps growing"** is the newest run ending at the newest scan where every step grew by more than zero bytes: at
   least 3 scans, over 3 days at least, 100 MB at least in all. A step that stayed equal ends the run.
3. **"Came back" is measured from the first scan after the cleanup**: what came back before that scan is not counted,
   so a finding is smaller than the truth, never larger; the text names that scan's date.
4. **"Came back" is for categories only**: the journal names each item's category, not its app or its folder.
5. **One finding per subject**: a category found both ways is told as came-back.
6. **The rate is an average a day** over the measure's whole time, gaps included, rounded down; told only over 3 days
   or more, so three scans in an hour never extrapolate to a day.
7. **Apps and top-level folders are analysed too**, so a folder of the user's own files (Documents, Downloads) can be
   found as growing: it is true, and it says only what and how fast.
8. **Nothing about shrinking or the used space**: the chart already shows both.
9. **At most 6 findings, the largest growth first, the rest dropped without a count**.
10. **No section without a finding**, and no "nothing keeps growing" line: the absence says it.
11. **A macOS update inside a run does not end it**: the scans may still be compared; the chart marks the update.
12. **A finding speaks of now**: its measure ends at the newest scan; a subject the newest scan does not know has none.
13. **A finding is not a button** and links nowhere; acting on it is the user's, on Clean up or Largest.
14. **The thresholds are four fields of `HistoryRules`** (`run`, `span`, `least`, `findings`), not settings; `least`
    has the value of `GrowthRules::DEFAULT.min` but is its own field.
15. **A scan whose outcome was partial still serves a run or a base** with the values it read in full, as on the chart.
16. **The sandbox writes a journal cleanup** (`[[cleaned]]`) whose item is not in the Trash: the Cleanups tab shows it,
    and it cannot be put back.
17. **The mock history gets a category `demo.mail`** (cleaned and grown again) and its line in the comparison, so the
    stories stay a state the core can make; the comparison's stories and baselines change with it.
18. **The cleaned sum of a came-back counts every cleanup of the category between the scan before the base and the
    base**, dated by the newest of them; with no scan kept from before the cleanup there is no came-back. (Changed at
    the final review: it summed every older cleanup.)
19. **The sandbox's seeded cleanup is danger Low**, the case file's check refusing any other category; a future
    non-Low seeded cleanup needs a registry lookup. (Made while building.)
20. **The journal is read only for 3 scans or more**, with `CAME_BACK_SCANS` as a literal mirroring `came_back`'s own
    need. (Made while building.)
21. **The TypeScript type is `HistoryFinding`**, not `Finding`. (Made while building.)
22. **A put back silences a came-back, not a run that keeps growing**: an item of the category put back after the scan
    before the base makes the came-back silent, whichever cleanup of the journal it belongs to, one begun before the
    oldest scan kept included; a put back inside a keeps-growing run counts as a step that grew, since the bytes did
    appear on the disk. A restore by hand from Finder cannot be seen: a
    [known issue](../../../known-issues/core-came-back-misses-a-restore-by-hand.md). (Made at the final review.)

## Conclusions

**Built on 2026-12-15** on `feat/010-analyzers`, with subagents: seven steps, one commit each, a review of each, the
fixes of the reviews on top. The part stays 🔨 in progress because **the user has not walked it yet**.

**Merged into `main` before the walk**, at the user's word (2026-12-15, translated): "when done, merge into main, I
will check everything later". The walk waits in [deferred](../../../deferred/walks-before-0.5.0.md) with those of 064
and parts 01 and 02.

What the app does now: History's tab Disk over time shows, between the disk card and the category tiles, up to 6 tiles
under "Look at what keeps growing": an app, a folder or a category that grew at each of the last scans (3 at least,
over 3 days, by 100 MB), and a category that was cleaned with Fresher and takes room again, each with how much more
since when and about how much a day. A finding is not a button; nothing is removed. No finding, no section.

**Measured** (release, by hand): `get_history` with a 1 MiB points file and a 4 MiB journal of 18 cleanups of 500 items
takes about 14.7 ms, of which the journal is about 14 ms, the findings 0.5 ms; the limit was 100 ms.

### Where the code differs from the design

- The TypeScript type is `HistoryFinding` (Rust `Finding` with `#[ts(rename)]`): a scan's `Finding` is already in the
  bindings.
- The engine reads the journal only when the history holds at least 3 scans (`CAME_BACK_SCANS`, what a came-back needs
  itself); the step said at least one. No finding is lost by it.
- Older points: a category step or a came-back measure touching a point of 0.3 or 0.4 is refused in `findings`, since
  the shared predicate treats an empty entry there as a complete zero, which would be a false growth.
- The sandbox writes the journal's cleanup at danger Low: the generator cannot see the registry, so the case file's
  check refuses a `[[cleaned]]` whose category is not Low (agent's call 19). `EXPECTED.md` names categories by id, and
  the line of a finding that must not be shown names the pattern ("not listed as growing at each scan"). The journal is
  seeded only when `cleanups.jsonl` is missing. The sandbox's disk holds 150 MiB more (about 580 MB in all): Renders'
  file is 150 MiB, so its finding is larger than App caches' and the order of the two does not rest on the tie-break.
- The mock history's `COMPARISON.cleaned` is 2.5 GB and has a Recorder place, to agree with the mock's findings (call 17).
  The review of step 04 found the 2 GB contradicting the mail finding's 2.5 GB cleanup inside the pair.
- Part 01's and part 02's tests were not edited to pass; the stories and baselines of the comparison changed with the
  mock data.

### What the reviews found

- Step 04: a comparison in the mock that the core could not make (fixed in a round on top, 6dc1d2dc).
- Parked, minor: the journal's order is the write order, which the finding does not need.
- Fixed at the final review: with the base at the first scan, every old cleanup of the category was summed instead of
  the newest; now there is no came-back (call 18). The comparison mock's downloads and logs lines differed from what
  the core gives for the mock's pair (part 02's); the mock now holds exactly what `compare_scans` gives.
- The final review: a put back after the base scan was told as "came back" (the user's own put back counted as
  growth). The journal's put backs now reach the core and silence the came-back (call 22); a restore by hand is a
  known issue. HI-06 wrote 104 MB where the screen shows 103.9 MB, and its dates for one day of the walk: it now gives
  ages from the walk's day. HI-07 named Settings as a place to ignore a folder and a category: Settings only restores;
  the folder is ignored on Largest, Browse, and the category on Clean up.

### Left for the walk

[HI-06 to HI-08](../../../test-cases/history.md), the agent's calls above (to confirm or overrule), and whether the
thresholds (3 scans, 3 days, 100 MB, 6 findings) are right on a real home.
