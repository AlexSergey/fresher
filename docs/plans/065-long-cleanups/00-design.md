# 065 — Design: a long cleanup shows it is alive, and Stop stops it

**Status:** 🔨 in progress · **Version:** 0.5.0 · **Date:** 2026-12-23 · **Modules:** core, cleaner, store, engine,
app/tauri, app/ui, diagnostics, testing, e2e, docs

The intent, the measurements, the goals and the non-goals are in [`readme.md`](./readme.md), approved on 2026-12-23.
This file settles the contracts.

## What the code does today, beyond the draft

- **A stopped emptying claims everything.** `remove/empty.rs` leaves its loop on Stop and counts only what it reached:
  one entry of four gone ends `Emptied { moved: 1, skipped: 0 }`. The engine then treats the folder as emptied: its
  finding and everything below it leave the results, its whole size counts as moved, and the journal says `cleaned`.
- **A stopped or refused delete says too little.** A delete refused after thousands of files went ends "macOS refused to
  delete it permanently". An item of several paths stopped between two parts ends `Failed`, though nothing failed.
- **The screen names the wrong item.** Outcomes go out in batches that only the next outcome closes
  (`crates/engine/src/batch.rs`): when quick items come right before a long one, the screen stays on the first of them.
- The check's walk reads Stop between folders, not between entries. Emptying reads it between the folder's own entries
  only: a large folder inside is deleted whole first.

## The outcomes (core)

`ItemOutcome` (events, report) and `RecordedOutcome` (journal, history) each gain two values:

```rust
/// The cleanup stopped during its permanent delete: `gone` files and folders, at any depth, were deleted and the rest
/// stayed. At least 1.
PartlyDeleted { #[ts(type = "number")] gone: u64 },
/// The cleanup stopped while its parts went to the Trash one by one: `gone` of them (the entries of an emptied folder,
/// or the paths of an item of several paths) are there and the rest stayed. At least 1.
PartlyMoved { #[ts(type = "number")] gone: u64 },
```

JSON: `{"kind":"partly-deleted","gone":12400}`, `{"kind":"partly-moved","gone":3}`. They are two values because their
units differ, and only one can be put back. Both mean a stop, never a failure.

- `OutcomeCounts` gains `partly: u32`, for both.
- `Failure` gains `DeletePartlyFailed`, kind `delete-partly-failed`: macOS refused a delete after something of it went.
  It stays `ItemOutcome::Failed` and is journalled `Failed { status: None }`, as today.
- `ItemOutcome::in_part(&self) -> bool`: some of it went and the rest is still there, so its sizes are no longer true.
  True for both new values and for `Failed` whose `FailureKind::of_text` is `Partly`, `PartlyDeleted` or
  `DeletePartlyFailed`. (`FailureKind::PartlyDeleted` is an older name: an item of several paths that failed.)

### How each case ends

"Gone" means at least one entry or part went.

| The case                                          | Nothing gone                               | Something gone                                                                                  |
| ------------------------------------------------- | ------------------------------------------ | ----------------------------------------------------------------------------------------------- |
| Stop during the check                             | `NotReached`                               | —                                                                                               |
| Stop in a permanent delete                        | `NotReached`                               | `PartlyDeleted`                                                                                 |
| Stop while a folder is emptied, to the Trash      | `NotReached`                               | `PartlyMoved`, the entries in `trashed`                                                         |
| The same, after an entry's move `LandedElsewhere` | `Failed(LandedElsewhere)`: something moved | `PartlyMoved`, the entries in `trashed`                                                         |
| Stop while a folder is emptied, permanently       | `NotReached`                               | `PartlyDeleted`                                                                                 |
| Stop in an item of several paths, to the Trash    | `NotReached`                               | `PartlyMoved`, `went` = the whole parts gone, `trashed`                                         |
| Stop in an item of several paths, permanently     | `NotReached`                               | `PartlyDeleted`, `went` = the whole parts gone (`None` for 0)                                   |
| macOS refuses a file inside a permanent delete    | `Failed(DeleteFailed)`                     | `Failed(DeletePartlyFailed)`                                                                    |
| A part of an item of several paths refused        | that part's own end                        | `Failed(Partly)` as today; `DeletePartlyFailed` when that part itself went in part, with `went` |
| Stop after the last entry or part went            | —                                          | `Deleted`, `Moved`, `Emptied`: it is complete                                                   |
| Stop during a single move to the Trash, or a tool | —                                          | that call's own end                                                                             |

Emptying where some entries were refused and nobody stopped stays `Emptied { moved, skipped }`.

### What every existing match does with them

| Where                                                | The new values                                                              |
| ---------------------------------------------------- | --------------------------------------------------------------------------- |
| `ItemOutcome::text`, `RecordedOutcome::text`         | `core.cleanup.outcome.partly-deleted`, `.partly-moved`                      |
| `ItemOutcome::recorded`                              | one to one                                                                  |
| `OutcomeCounts::add`                                 | `partly`                                                                    |
| `CleanupReport::count_recorded`                      | counted, **no bytes added**; its way's total becomes `Partial` (see below)  |
| `RecordedCleanup::cleaned`                           | `false`: "you cleaned" and "came back after a cleanup" never build on it    |
| store `OutcomeForm`, both ways                       | one to one                                                                  |
| engine `removes`, `clears`                           | `false`: the finding stays                                                  |
| engine `went`                                        | the first `went` paths, by its general arm                                  |
| engine `spared`                                      | `false`: it was acted on, so growth of its place is told no more            |
| engine `Management::learn`                           | `PartlyMoved` with `went >= 1` is `Granted`, like `Failed` with `went >= 1` |
| engine `Problems::observe`                           | nothing: a stop is no problem                                               |
| `Located` (history, Trash line)                      | see "The Trash" below                                                       |
| `put_back_together`                                  | no change: it reads `went` and `trashed`                                    |
| `dev_runs/record.rs` `clear_outcome`, `ACTED`        | `"partly-deleted"`, `"partly-moved"`; both in `ACTED`                       |
| `diagnostics/report.rs` `failure_code`               | `"delete-partly-failed"` for the new `FailureKind`                          |
| `cleaner/tests/never.rs` `acted`, `may_have_removed` | `true`                                                                      |
| UI `problemsOf`, `firstMoved`                        | not a problem, not the first moved                                          |
| UI `outcomeOf` (history row)                         | its own text, even while a part is in the Trash                             |
| UI test data `countKey`; e2e mock `removedOf`        | `partly`; not removed                                                       |

**The totals of a cleanup.** How much of the item's size went is not known, so it adds no bytes, but the total of what
was done to it (`deleted` for `PartlyDeleted`, `moved` for `PartlyMoved`) is no longer exact: its completeness becomes at
least `Partial`, and an `Unknown` one stays `Unknown`. The result beside other items says "Freed 1.5 GB+", and so does the
cleanup's row in the history. `Failed` leaves the totals as they are: the journal does not keep that part of it went.

## Stop in the cleaner

- **What a removal is given.** One value in place of the bare cancel token, for `delete`, `delete_entry`, `empty` and
  `together`:

  ```rust
  /// What a removal of many entries reads and tells while it runs: Stop, and how much went.
  #[derive(Clone, Copy, Debug)]
  pub(crate) struct Course<'a> { pub(crate) cancel: &'a CancelToken, pub(crate) tally: &'a Tally }

  /// How much of the item in hand went. Written by the cleaning thread, read by the watching one; no lock.
  #[derive(Debug, Default)]
  pub(crate) struct Tally { gone: AtomicU64, of: AtomicU64 }
  ```

  `start()` zeroes both, `expect(of)`, `one()`, `gone()`, `of()`, all `Relaxed`. The cost is one atomic add and one
  atomic load for each entry, beside system calls of about 180 µs.

- **Where Stop is read.** In `remove_beneath`, before the first entry and at the top of its loop: before a file is
  taken, before a folder is opened, and before an emptied folder goes. **Never inside `unlink`**, which checks the
  entry's identity and removes it with nothing in between. `unlink` keeps its one call of a deleting function and does
  not know about Stop or the tally: the single deletion point stays single.
- `remove_beneath` answers `Err(Halt)`, `enum Halt { Stopped, Refused(SkipReason) }`, and calls `tally.one()` after each
  `unlink` that worked. `delete` compares `tally.gone()` before and after, and chooses the outcome by the table above.
- **Who counts.** `remove_beneath` counts every permanent removal; `empty` and `together` count only in the Trash way.
  Nothing is counted twice.
- **`empty`** keeps an explicit "stopped" flag. An entry that fails `verify_entry` ends `NotReached` today as a
  stand-in: it becomes `Skipped` with its reason, so that `NotReached` from `delete_entry` always means Stop.
- A stop leaves no trace to clean: held folders close, and the rest is as it was but for its folders' times.

## The progress

### The contract (core, `cleanup/progress.rs`)

```rust
/// The item a cleanup has had in hand for long.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, TS)]
pub struct ItemProgress {
    /// Its place in the plan: every item before it has ended.
    pub index: u32,
    /// Whole seconds since the cleanup turned to it.
    pub seconds: u32,
    pub stage: ItemStage,
}

/// What is being done to it. `gone` and `of` always count the same things.
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum ItemStage {
    /// Its checks run, or its folder is being listed: nothing went yet.
    Checking,
    /// It is deleted permanently: `gone` of `of` files and folders, at any depth.
    Deleting { gone: u64, of: u64 },
    /// Its parts go to the Trash one by one: the entries of an emptied folder, or the paths of an item of several.
    MovingParts { gone: u64, of: u64 },
    /// One call of macOS moves it whole: nothing to count, and Stop waits for its end.
    Moving,
    /// Its own tool removes it: nothing to count, and Stop waits for its end.
    Tool,
}
```

(`gone` and `of` carry `#[ts(type = "number")]`.) The event is
`Event::CleanupProgress { cleanup: CleanupId, item: ItemProgress }`:

```json
{
  "type": "cleanup-progress",
  "cleanup": 4,
  "item": { "index": 2, "seconds": 125, "stage": { "kind": "deleting", "gone": 12400, "of": 50000 } }
}
```

`CleanupItems` stays as it is.

### Where the numbers come from

| Stage                         | `gone`                   | `of`                                                              |
| ----------------------------- | ------------------------ | ----------------------------------------------------------------- |
| `Deleting`, a removed item    | entries unlinked         | the entries the check's walk read, the item itself included       |
| `Deleting`, an emptied folder | the same                 | the same less 1: the folder stays                                 |
| `Deleting`, several paths     | the same, over all parts | the sum of the parts' walks, and one for each part that is a link |
| `MovingParts`, emptied        | entries moved            | the entries of the folder's own listing, never the walk's count   |
| `MovingParts`, several paths  | parts moved              | the number of parts                                               |

A link is not walked, so `of` is at least 1 for a removed item. `of` is given as `of.max(gone)`: files may have come
after the check. While `of` and `gone` are both 0 the stage is `Checking`.

### How it leaves the cleaner

`Cleaner::execute` gains one argument, before `out`:

```rust
fn execute(
    &self,
    plan: ConfirmedPlan,
    cx: &CleanupContext<'_>,
    cancel: &CancelToken,
    progress: &(dyn Fn(ItemProgress) + Sync),
    out: &mut dyn FnMut(ItemDone),
) -> Ended;
```

- `out` stays on the cleaning thread. `progress` is called only by the watching thread (`fresher-cleanup-watch`).
- **When.** The watching thread waits a whole `LOOK_EVERY`, now 1 second, before each look, and a look tells at most one
  progress: never more than one a second. It tells nothing until the item has been in hand for `SLOW_ITEM` (5 s).
- **Never late.** The thread calls `progress` **while it holds the watch's lock**. `Watch::end` takes the same lock and
  takes the item out of hand before the cleaner calls `out`, so no progress of an item follows its end. The thread is
  scoped: it is joined before `execute` returns, or before a panic leaves it, so none follows `CleanupFinished`. The
  callback may only publish: it must not call back into the cleaner.
- **Time** is the cleaner's `Clock` port, as the log's is. The decision is a pure step,
  `tell(&State, &Tally, now) -> Option<ItemProgress>`, tested with made-up moments. The wait is the only real time:
  `DiskCleaner` holds it as a private field so the crate's tests set 1 ms. A clock that went back counts as no time, so
  nothing is told.
- **The log keeps its rhythm**: its line about an item still in hand comes after at least 30, 60, 120, 240… seconds, now
  every 30th look. No path and no title, as before.
- If the watching thread cannot start, the cleanup runs the same with no progress.

### The engine

- The callback publishes `CleanupProgress` and sets a flag, `told`. When an item ends and `told` is set, `Run::item`
  sends the open batch at once, so an item that ended does not stay on the screen as if in hand.
- `Problems`, the run record and every other listener ignore the event.

## After an item went in part

- **The finding stays**, with the size of the scan, which is too large now. `LastScan.changedSince` says the disk
  changed, as after any cleanup. There is no mark on one finding: the draft's "marked as changed" exists only for the
  whole scan.
- **It cannot be cleaned again before a new scan.** `Results` keeps `in_part: InPart`, the paths of the items
  for which `in_part()` is true and that are not in `went`. `sort_out` leaves out a finding at or below one of them,
  with `SkipReason::Changed` ("It was written to after the scan, so Fresher left it alone." / "Scan again and review it
  once more."). The set is kept for as long as the size it spoils is in use: for the findings of a scan it is cleared
  when a scan begins, for the rows picked in Largest when a scan commits a new disk state (a cancelled scan keeps the
  old one). After a panic of the cleaner the item in hand, the first with no outcome, is in the set too. An uninstall
  passes no set and stays possible: only its bundle is measured, the other parts take their sizes from the disk state,
  so a part at or below a path of the set counts as size zero with `Completeness::Partial`, in the list, the page and
  the plan (too small, never too large). The guard's check of growth compares with the size from before, not with that
  zero, so a large rest does not skip the uninstall as `Grown`.

  Why: the guard alone would let most through. The folder is the same (device, file id, kind) and smaller, so check 7
  and check 11 pass; only a finding with `unchanged_since` fails check 12, as the delete changed the folder's time. The
  confirmation would then show a size that is no longer there, and the report would count bytes already freed.

- **An item of several paths whose subject went** leaves the results by its `went` paths, as today.
- **Freed space** is measured on the volumes, as always. The item adds nothing to the estimates.
- **The storage map** takes out only whole parts that went (`went`).
- **Growth**: not in "you cleaned", and never the ground for "came back after a cleanup".

### The Trash and put back

- A `PartlyMoved` item counts as one item in the Trash and is put back by the code of today: entry by entry for a
  folder, the parts and then the subject for several paths.
- **Its size there is not known.** `Located` gives an item's sizes only when it ended `Moved` or `Emptied`. For any
  other item with entries in the Trash (`PartlyMoved`, and `Failed` of several paths, which today counts in full) it
  gives zero, `Completeness::Partial`. So `waiting` and `fromCleanups` can be too small, never too large.

## The journal, version 3

- An `item` record may carry the new outcomes; nothing else changes:

  ```json
  {
    "type": "item",
    "cleanup": 7,
    "index": 2,
    "outcome": { "kind": "partly-deleted", "gone": 12400 },
    "trashed": [],
    "went": null
  }
  ```

- `VERSION` is 3. `MIGRATIONS` gains a second step, 2 → 3, that returns the line unchanged: version 2 holds nothing that
  version 3 reads in another way.
- **A version 2 file** is `Ready`: its records are read through that step. It is never appended to. At the first write
  (a `begin`, or a put back) the existing rule renames it to `cleanups.previous.jsonl` and starts a version 3 file. That
  rename drops an older previous generation, as the step from 1 to 2 did. A put back of an older cleanup goes to the new
  file and is joined to it by its id, unless that write is the one that starts the version 3 file and the cleanup is in
  the older generation: the rename drops its record, so its items do come back, but the cleanup leaves the history.
- **An older app (0.4.0) on a version 3 file**, by its code: `state_of` answers `ReadOnly { NewerVersion }`; a cleanup
  and a put back are refused (`CleaningBlocked`, `Journal`); History still reads both generations. An `item` line with a
  new outcome does not parse there: it is skipped and counted, and the item shows as "Unknown".
- **Version 3 is written always, not only once a new outcome comes.** Writing it late would mean a rename in the middle
  of a cleanup, at the moment of a stop, when the record must not be lost; or a new value inside a version 2 file, which
  breaks "a file never mixes two versions". The rule of today is one constant. The price is paid only by someone who
  goes back to an older app.

## The screen

### State (`state/cleanup.ts`)

- `running` gains `progress: ItemProgress | null` and `partly: PartlyItem | null`; `finished` gains `partly`.
  `PartlyItem` is `{ outcome: Extract<ItemOutcome, { kind: 'partly-deleted' | 'partly-moved' }>, title: Text | null }`.
  One item is in hand at a time, so a cleanup has at most one.
- `cleanup-progress` of our cleanup: `progress` is the item, `done` is `max(done, item.index)` (every item before it has
  ended) and `current` is that item's title. One whose index is below `done` is dropped.
- `cleanup-items`: as today, and `progress` becomes `null` once `done > progress.index`.

### The progress card

One line under "Now: …", with its height always kept, so nothing moves when it comes. The numbers change; nothing
animates. It is a plain paragraph: **no live region**, and the card's label does not hold it. `role="status"` stays on
the Stop answer alone.

| Key                                  | Text                                                                                                                          |
| ------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- |
| `ui.cleanup.item.checking`           | Checking this item before it goes · {time}                                                                                    |
| `ui.cleanup.item.deleting.one`       | This item so far: {done} of {count} file or folder deleted permanently · {time}                                               |
| `ui.cleanup.item.deleting.other`     | This item so far: {done} of {count} files and folders deleted permanently · {time}                                            |
| `ui.cleanup.item.moving-parts.one`   | This item so far: {done} of {count} part moved to the Trash · {time}                                                          |
| `ui.cleanup.item.moving-parts.other` | This item so far: {done} of {count} parts moved to the Trash · {time}                                                         |
| `ui.cleanup.item.moving`             | macOS is moving this item, {time} so far. Stop works when it is done.                                                         |
| `ui.cleanup.item.tool`               | The item's own tool is removing it, {time} so far. Stop works when it is done.                                                |
| `ui.cleanup.time.seconds`            | {seconds} s                                                                                                                   |
| `ui.cleanup.time.minutes`            | {minutes} min                                                                                                                 |
| `ui.cleanup.time.hours`              | {hours} h {minutes} min                                                                                                       |
| `ui.cleanup.stopping` (changed)      | Stopping…                                                                                                                     |
| `ui.quit.text` (changed)             | Fresher stops at the item it is on, which may stay partly removed. The rest are not touched, and History keeps what was done. |

"Stopping after this item…" is no longer true for a permanent delete; "Stopping…" is true in every stage, and the line
above it says when Stop has to wait. Seconds show under a minute, then whole minutes, then hours and minutes.

### The result and the history

| Key                                        | Text                                                                                                                                              |
| ------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ui.result.partly-deleted.one`             | {title}: {count} file or folder was deleted permanently before the cleanup stopped. The rest stayed in place. Scan again to see what is left.     |
| `ui.result.partly-deleted.other`           | {title}: {count} files and folders were deleted permanently before the cleanup stopped. The rest stayed in place. Scan again to see what is left. |
| `ui.result.partly-moved.one`               | {title}: {count} part of it is in the Trash. The rest stayed in place. History shows what you can put back. Scan again to see what is left.       |
| `ui.result.partly-moved.other`             | {title}: {count} parts of it are in the Trash. The rest stayed in place. History shows what you can put back. Scan again to see what is left.     |
| `ui.result.partly-moved-unsaved.one`       | {title}: {count} part of it is in the Trash. The rest stayed in place. Scan again to see what is left.                                            |
| `ui.result.partly-moved-unsaved.other`     | {title}: {count} parts of it are in the Trash. The rest stayed in place. Scan again to see what is left.                                          |
| `ui.result.partly-deleted-title`           | Partly deleted permanently                                                                                                                        |
| `ui.result.partly-moved-title`             | Partly moved to the Trash                                                                                                                         |
| `ui.result.stopped-none`                   | Stopped.                                                                                                                                          |
| `core.cleanup.outcome.partly-deleted`      | Stopped part way: some of it was deleted permanently, the rest stayed.                                                                            |
| `core.cleanup.outcome.partly-moved`        | Stopped part way: some of it went to the Trash, the rest stayed.                                                                                  |
| `core.cleanup.outcome.failed` (changed)    | Could not be fully removed.                                                                                                                       |
| `core.cleanup.failed.delete-partly-failed` | macOS refused to delete a part of it. What was deleted permanently before that cannot be put back; the rest stayed in place.                      |

- `gone` may count a part whose place in the Trash is not known, which nothing can put back: the sentence promises no
  put back and sends to History, which offers it only for what it can. When the cleanup ended because its history could
  not be saved, it does not name History: the `-unsaved` texts.
- The sentence of the partly removed item stands among the result's notes, in the normal text colour, before the space.
- When Fresher removed no item whole (`removed` is 0 and `partly` is set), the card says the `-title` text in place of
  "Freed" or "Moved to the Trash", and shows neither the large size nor "Deleted 0 items": the measured space says it.
  An item a tool removed keeps its own note there.
- That card is no success: a plain stop mark (the icon `Square`, no level's colour) in place of the green check mark, and
  neither the green light nor its wave.
- "Stopped. 0 items were not touched." becomes "Stopped." when `notReached` is 0.
- In the history the row says the outcome's own text. Put back is offered while a part of it is in the Trash, as today.
  The journal keeps a refused delete as `Failed` with no detail, so "Could not be removed." had to become true for both.
  The row of an item that went in part shows no size: the journal keeps the size before the cleanup, which would read as
  what was freed. The row of the whole cleanup shows its total as a lower bound ("1.5 GB+"), and "—" (read out as "Size
  not known") when nothing but parts went: "0 bytes" would be false and "at least 0 bytes" says nothing. A row is one
  line and cuts what does not fit, so these outcomes' texts are short, the fact first.

## Not in this plan

A count during the check (50,000 files take 0.06 s), a mark on one finding, a count for a tool, "it looks stuck", a time
left, and a refused emptying (`Emptied` with `skipped`), which is as it was.

## Open questions

None.

## Decisions

- 2026-12-23, the user: Stop may end a permanent delete in the middle of a folder, leaving it partly deleted, said
  plainly.
- 2026-12-23, the user: the whole plan ships in 0.5.0.
- 2026-12-23, the user: approved with the draft's calls; build it autonomously with the recommended decisions.

## Agent's calls (to check)

The calls 1 to 5 of [`readme.md`](./readme.md), and:

6. Two outcomes, "partly deleted" and "partly moved", not one: a stopped emptying to the Trash needs the second.
7. A stop in an item of several paths is no failure any more; a refused part stays one.
8. A delete macOS refused part way stays a failure, with a text that says part of it went.
9. A partly removed item cannot be cleaned again before a new scan: its size is not known.
10. It adds nothing to the "Freed" estimate, which becomes a lower bound, nor to "you cleaned". The measured space says
    what was won.
11. Items in the Trash that went in part add no size to "Waiting in the Trash": too small rather than too large.
12. The count is "files and folders" for a delete and "parts" for the Trash; the two never mix.
13. No count while an item is checked, only the time.
14. The journal goes to version 3 at the first write after the update, whether or not an item was ever stopped.
15. "Stopping…" replaces "Stopping after this item…", and the quit question says the item may stay partly removed.
16. The time shown is the Mac's clock: a sleep during a cleanup counts.
