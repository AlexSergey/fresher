# 065/02 — The cleaner

**Status:** 🔨 in progress · **Version:** 0.5.0 · **Date:** 2026-12-23 · **Modules:** cleaner, docs

| #   | Step                                                       | Status      | Modules       |
| --- | ---------------------------------------------------------- | ----------- | ------------- |
| 01  | [Stop between two files](./01-stop.md)                     | ✔️ done     | cleaner, docs |
| 02  | [The watching thread tells the progress](./02-progress.md) | ✔️ done     | cleaner, docs |

02 after 01: it reads the tally that 01 makes.

## Conclusions

Built; the plan is not done until the user has seen the result ([the walk](../04-finish/readme.md#the-walk)).

- Stop is read before each entry; the function that removes did not change, and `deletion_point.rs` and `types.rs` were
  not edited. Six expectations changed with the table of the design: two named by the step, and two refusals (a locked
  entry, a volume mounted inside) that now say part of the folder went.
- An emptying stopped with nothing gone, after the Trash call moved another item in an entry's place, ends with that
  failure: "not touched" would claim less than happened.
- "`of`" of an item of several paths is the sum of the parts' walks and one for each part that is a link.
- Not covered by a test: the one line that names the stage while a tool runs (no tool runs in a sandbox), and a delete
  watched at an exact entry through the real thread.

**The time of a permanent delete of 50,000 files** (the bar: at most 5 % slower; `delete_time`, release, wall ms).
**The bar is met:** the final measure compares the merge base with the finished branch, 16 runs each in turn with the
order swapped, on a calmer Mac (load 9 to 15). The runs before it were made at the commit of Stop on a busy Mac (load
40 to 70); their noise (3x to 4x) is far above 5 %, so they prove nothing by themselves.

| Runs                                             | Before          | After           |
| ------------------------------------------------ | --------------- | --------------- |
| five in turn, median                             | 3992            | 3500            |
| 20 each in turn, order swapped, median (minimum) | 7345 (3101)     | 6487 (2952)     |
| the same, CPU seconds, median                    | 7.48            | 7.22            |
| **final, 16 each, median (minimum)**             | **2759 (2611)** | **2730 (2568)** |
| **final, CPU seconds, median**                   | **6.19**        | **6.18**        |
