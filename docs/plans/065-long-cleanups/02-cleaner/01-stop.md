# 065/02/01 — Stop between two files

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-23 · **Modules:** cleaner, docs

Design: [`../00-design.md`](../00-design.md), "How each case ends" and "Stop in the cleaner". This step changes the
single deletion point's walk: read [`removal.md`](../../../architecture/removal.md) first.

## What

- `crates/cleaner/src/remove/mod.rs`: `Course` and `Tally` (without `of`, which 02 adds), given to `delete`,
  `delete_entry`, `empty` and `together` in place of the cancel token. `pipeline.rs` makes one tally for an execution
  and calls `start()` before each item.
- `permanent.rs`: `Halt { Stopped, Refused(SkipReason) }`; `remove_beneath` reads Stop before the first entry and at the
  top of its loop, and counts after each `unlink` that worked. `unlink` itself does not change. `delete` picks the
  outcome by the table.
- `empty.rs`: the explicit "stopped" flag; Stop before the first entry, between entries and inside one; an entry that
  fails its check is `Skipped`, no longer the stand-in `NotReached`.
- `together.rs`: a stop after something went is `PartlyMoved` or `PartlyDeleted`, no longer `Failed`;
  `DeletePartlyFailed` of a part is kept, with `went` when whole parts went before it.
- Under `cfg(test)`, the tally can cancel a token when `gone` reaches a number, so a test stops at an exact entry.
- `docs/architecture/removal.md`: "Kinds of removal", the flow's cancel, the threat model's row of the half-done item.
  `docs/restrictions/deletion-safety.md`: that Stop may leave a permanently deleted folder half gone, by the user's
  choice of 2026-12-23, and how it is told.

## Produces

`Course`, `Tally`; the outcomes of 01/01, made for real.

## Checks

Negative first:

- Stop set before a permanent delete, an emptying (both ways) and an item of several paths: `NotReached`, the tree lists
  as before.
- **Stop at every entry of a small deep tree, one by one**: nothing goes after it, `gone` equals the entries missing
  from the listing, and what is left is a sound tree. With a folder swapped for a link meanwhile, nothing behind the
  link goes.
- A stopped emptying is never `Emptied`; the test `an_emptied_folder_stops_between_entries_when_cancelled`, which holds
  today's wrong answer, changes to `PartlyMoved { gone: 1 }`. So does
  `a_cancel_between_parts_ends_partly_and_tries_no_more`.
- A locked entry after others went: `DeletePartlyFailed`; a locked first entry: `DeleteFailed`. A part refused after
  whole parts went: `Failure::Partly` as today.
- An emptying whose entry fails its check goes on to the next one and is not taken for a stop.
- `tests/never.rs`: `acted` and `may_have_removed` know the new outcomes; a new property runs a permanent cleanup while
  another thread stops it once a random entry is gone: all that held before holds, and `gone` is what the listing lost.
- `tests/deletion_point.rs` and `tests/types.rs` pass unchanged.

Positive: Stop after the last entry is `Deleted`; the emptied folder, the item of several paths in each way with `went`
and `trashed`; an item with no stop ends as before.

**Measured:** one permanent delete of 50,000 small files in a release build, five runs before this step and five after,
in turn: the median is at most 5 % slower. The test is `#[ignore]`, run by hand, as the budgets of `crates/e2e`; the
numbers go into the plan's conclusions.

`cargo nextest run -p fresher-cleaner`.
