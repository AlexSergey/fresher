# 065 — A long cleanup shows it is alive, and Stop stops it

**Status:** 📝 draft · **Version:** 0.6.0 · **Date:** 2026-12-23 · **Modules:** core, cleaner, store, engine, app/ui,
testing, sandbox, e2e, docs

A one-file draft: the design in short, with the recommended decisions taken as agent's calls. `00-design.md` and the
steps are written when the draft is approved.

## Intent

A user of the released app (issue #26, 2026-12-22): "When I delete selected files it takes hours! Is that normal?"

The user (2026-12-23, translated): "This is definitely not normal; it is not clear what the files are and how many."

The cause of issue #26 is **not known**. This plan does not claim to fix it: it makes a long item visible and lets the
user out of it. The session log already tells which item is slow and in which phase
([`removal.md`](../../architecture/removal.md), "Execute").

## What was measured

The real cleaner and the real Trash on the author's Mac, 2026-12-23, tiny files, one run each:

| What                                                 | Time                                                |
| ---------------------------------------------------- | --------------------------------------------------- |
| a folder of 50,000 files to the Trash, as one item   | 0.12 s: one move, whatever is inside                |
| a folder emptied into the Trash, entry by entry      | 0.4 to 1.2 ms an entry                              |
| many single files of one name to the Trash           | 1.1 to 2.1 ms a file                                |
| a folder deleted permanently                         | about 0.18 ms a file, twice the time of a plain `rm` |
| the check's walk of 50,000 files                     | 0.06 s                                              |

So an hour takes millions of files, a slow volume, or a system call that does not answer. None of the three was seen.

## What is wrong today

- The progress moves only when a whole item ends. One big item stands at "Moving 3 of 10 to the Trash…" with nothing
  changing: a working cleanup and a stuck one look the same.
- **Stop** during a permanent delete of a folder waits for the whole folder. Emptying a folder and the check's walk
  stop between entries already.

## Goals

- After 5 seconds on one item, the screen says how long it has been going, and, where the core can count, how many
  files are done of how many: "12,400 of 50,000 files · 2 min".
- When the system holds the item (the Trash's one call), the screen says so in plain English: "macOS is moving this
  item. Stop works when it is done."
- Stop during a permanent delete ends between two files, and the result says plainly that the item is partly deleted.

## Non-goals

- Deleting in parallel or faster: nothing measured asks for it, and one item at a time is a safety property.
- Ending a system call that does not answer: a thread inside it cannot be stopped safely.
- An estimate of the time left: it would be a guess.

## Design in short

- **Core:** a progress of the item in hand: its place in the plan, its phase (checking, removing), entries done, entries
  in all when known, seconds in hand. A new event carries it; `CleanupItems` stays as it is.
- **Cleaner:** the watch of the session log (`watch.rs`) already holds the item, its phase and the entries the check
  read. The permanent delete and the emptying count what went into it. The watching thread gives the progress out at
  most once a second, and only for an item in hand for 5 seconds, so quick cleanups send nothing new.
- **Stop in a permanent delete:** the cancel token is read before each entry in `remove_beneath`, never between an
  entry's check and its removal. An item stopped with something gone ends with a new outcome, "partly deleted", with
  the number of entries that went; one stopped before anything went is `NotReached`, as today.
- **After a partial delete:** the item stays in the results marked as changed, and the freed space is measured on the
  volume, as always. The next scan gives its true size.
- **Journal:** the new outcome is a new record value, so the format goes from 2 to 3. An older Fresher then reads the
  history as written by a newer version and cannot clean, which is the rule the journal has now.
- **UI:** one more line under the item's name, static: the numbers change, nothing animates.

## Checks

- Negative first: a quick item sends no progress; Stop before the first entry deletes nothing; after Stop no entry
  goes; a swapped folder is still never followed.
- Stop in the middle of a folder: the count matches what is gone, the journal says it, the result shows it.
- The `never` property tests run with a cancel at a random entry.
- The permanent delete of 50,000 files is timed before and after: no slower than 5 %.
- A sandbox case with a folder of many small files, walked by hand.

## Open questions

1. **When.** The draft says 0.6.0, so that 0.5.0 (about 01-09) keeps its date. If the answers in issue #26 show that
   people hit this often, the screen alone, without the new Stop, fits a 0.5.x.
2. **Stop in the middle of a permanent delete** leaves an item half deleted, which cannot be undone. Recommended: yes,
   the user confirmed the whole item for good and asked to stop; the alternative is today's wait.

## Agent's calls (to check)

1. The threshold is 5 seconds, the same as the log's.
2. The progress goes out at most once a second.
3. The Trash's one call shows time only, never a made-up count.
4. A partly deleted item is an outcome of its own, not a failure: nothing failed.
5. No "it looks stuck" warning: the core cannot tell a slow item from a stuck one.
