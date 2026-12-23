# 065/02/02 — The watching thread tells the progress

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-23 · **Modules:** cleaner, docs

Design: [`../00-design.md`](../00-design.md), "Where the numbers come from" and "How it leaves the cleaner".

## What

- `crates/cleaner/src/watch.rs`: `LOOK_EVERY` is 1 second; the log's own line comes at every 30th look by the rule of
  today (at least 30, 60, 120, 240 seconds). `Phase` becomes the five stages without numbers.
  `tell(&State, &Tally, now)` is pure. `run` takes the clock and the `progress` callback and calls it under the lock.
  Split the log's part into its own file if `watch.rs` grows past about 300 lines with its tests.
- `Tally` gains `of`, `expect`. `Watch::passed(now, phase)` is told the stage by `act_on`, which also sets `of` for a
  delete (the walk's entries, less 1 for an emptied folder, at least 1 for a removed item) and for the parts of an item
  of several paths; `empty` sets it from its listing in the Trash way.
- `pipeline.rs`: `execute` hands `progress` to the watching thread. `lib.rs`: a private field for the wait, `LOOK_EVERY`
  in `new`.
- `docs/architecture/removal.md`, "Execute": the progress, its rhythm, why it is told under the lock.

## Produces

`DiskCleaner::execute` that calls `progress`.

## Checks

Negative first, with made-up moments:

- at 4.999 s nothing; with nothing in hand nothing; a clock that went back, nothing; a new item starts at 0 again, its
  count too; a quick cleanup through `DiskCleaner` calls `progress` never.
- after `end`, `tell` answers nothing. With a real thread (wait of 1 ms): the calls of `progress` and `out`, kept in one
  list, never show an item's progress after its end, over many short items made "slow" by the fake clock.
- an emptying to the Trash of a folder with deep folders inside has `of` = its own entries, not the walk's.
- the log's lines still hold no path; an item in hand for long is still told less and less often.

Positive:

- at 5 s the first one; each stage from its action and method; `seconds` in whole seconds; `Checking` before the
  listing; `of` never below `gone`.
- through `DiskCleaner`: a Trash that moves the fake clock on by 6 seconds and waits on a channel until a progress came
  gets `Moving` with its index and seconds; a tool the same way gets `Tool`.
- the thread ends with the cleanup, and on a panic of `out` before the panic leaves `execute`.

No test asserts how much real time passed. `cargo nextest run -p fresher-cleaner`; the measure of 01 again, within the
same 5 %.
