# Move big things to an external drive

**Since:** 2026-12-13

## Problem

Some of the biggest items are not junk: local AI models, old projects, videos, device backups. The user wants the space
back but not to lose them, and Fresher can only offer to remove them. Copying by hand in Finder leaves the user to check
the copy and to remember to delete the original.

## Direction

- On an item the user picks: "Move to a drive…", next to the removal. The user chooses the drive and the folder.
- The order is the safety: copy, read the copy back and compare it with the original, and only then move the original
  to the Trash, through a confirmed plan like any removal. Any difference, or a drive unplugged halfway, leaves the
  original in place.
- The journal records where the copy is, so "Bring back" can copy it home while the drive is connected.
- Before the copy: enough room on the drive, and what its format cannot hold (exFAT keeps no permissions, links or
  large extended attributes), said in plain words.
- The space comes back only when the Trash is emptied; the result says so.

Open questions:

- Which kinds first? Single files and stale projects are the simplest. A moved AI model is not found by its tool any
  more; leaving a link behind would break when the drive is unplugged.
- It writes outside the app's own data for the first time: the deletion-safety and architecture documents need a rule
  for writing to a drive the user picked.
- What to do with an unfinished copy on the drive: remove it, or leave it and name it?

Near: [External Drive Analyzer](./external-drive-analyzer.md) (what fills the drive itself).
