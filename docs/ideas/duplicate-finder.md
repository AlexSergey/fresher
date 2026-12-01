# Duplicate Finder

**Since:** 2026-11-15

## Problem

The same photo, video, download or project copy lives in several places. Similar images (resized, re-encoded, burst
shots) waste even more space and are invisible to an exact-match search.

## Direction

- **Exact duplicates by content**, in stages so that most files are never read in full: group by size → hash of the
  first block → hash of the last block → full hash. Hashes are cached between runs (by path, size, modification time).
- **Similar images** by perceptual hash, grouped by distance, shown side by side with resolution and size.
- **APFS clones are not duplicates**: a cloned file shares its blocks; removing it frees nothing. Clones are detected
  and shown as "copy that takes no extra space".
- **Hard links are counted once.**
- The user picks which copy to keep (newest, oldest, in a preferred folder — rules in
  [the settings](../plans/005-settings/readme.md)); the app never picks silently. Danger level **High** (user files).
- Bundles (`.app`, `.photoslibrary`, `.fcpbundle`) are treated as one unit, never deduplicated inside.
- **Replace duplicates with APFS clones** (added 2026-12-01, the agent's proposal): an alternative to deleting a copy.
  Every path stays, the copies share their blocks, and the space comes back with nothing removed. The clone must keep
  the copy's metadata (extended attributes, ACLs, dates, Finder tags), and the swap is done so a failure leaves the
  original in place. Never inside bundles or libraries. Its danger level is lower than deleting a copy's; which one is
  an open question.

Open questions:

- The danger level of replacing with clones, and whether it is offered first, before deletion.
- Which folders to skip by default (Photos library internals, iCloud placeholders not downloaded).
