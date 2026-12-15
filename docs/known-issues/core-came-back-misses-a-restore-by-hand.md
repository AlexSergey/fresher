# A restore by hand from the Trash can be told as "came back"

**Status:** open · **Updated:** 2026-12-15

## Symptom

History's finding "Growing again after a cleanup" names a category the user cleaned with Fresher that takes room again
since the first scan after the cleanup. When the user brings an item of that cleanup back by hand (Finder's Put Back,
or a drag out of the Trash) after the scan before the cleanup, the bytes that return are counted as growth: the
category is told as growing again, and what grew is, in part or in full, the user's own restore. The same holds for a
put back, by Fresher or by hand, of a cleanup begun before the oldest scan kept, whose records the history does not
read.

## Cause

The finding sees a return only through the cleanup journal: a put back made by Fresher writes its record, and
`came_back` is silent for a category with a put back since the scan before the base (plan 010, part 03). A restore by
hand writes nothing Fresher can read, and the scans measure only sizes, not where the bytes came from. The engine reads
the journal from the oldest scan kept, so the put back of an older cleanup is not seen either.

## What was tried

Nothing beyond the journal's own put backs: they are the only record of a return the app has.

## Options left

- Check, when History opens, whether each item of the cleanups the findings use is still in the Trash (as the Trash
  line does for its share) and stay silent for a category with an item gone from the Trash and back at its place. It
  costs a look at the disk per item at each opening, and an item deleted for good was never in the Trash to check.
- Read the journal's put backs from its start rather than from the oldest scan kept: a longer read for a rare case.
