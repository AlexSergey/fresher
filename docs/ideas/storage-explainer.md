# Intelligent Storage Explainer

**Since:** 2026-11-15 · The most important feature for non-technical users.

## Problem

macOS shows opaque categories such as "System Data — 42.8 GB".

## Direction

Explain every gigabyte:

```
System Data — 42.8 GB
  12.4 GB  APFS local snapshots
   8.2 GB  app data
   7.1 GB  system and user logs
   6.3 GB  caches
   4.8 GB  development data
   4.0 GB  unreadable without Full Disk Access   ← never "not classified"
```

For each part: what it is, who created it, what it is for, whether it can be removed, what happens if it is, and the
**confidence** of the classification.

## Rules

- **Consistent and never double-counted** (the user's requirement): the parts add up to the total; a byte belongs to one
  part. Clones, hard links and snapshot-held blocks are counted once.
- **Not everything in "System Data" maps to files** (purgeable space, snapshot-held blocks, swap): those parts come from
  volume figures, are labelled as such, and are never offered as files to delete.
- **No "not classified" bucket** ([`../rules.md`](../rules.md), rule 3): a remainder is named for what it is — unreadable
  without Full Disk Access, owned by root, or the real folders that hold it.
- Extends [`system-data-analyzer.md`](./system-data-analyzer.md) from System Data to the whole disk.

**Taken by [plan 012](../plans/012-storage-map/readme.md):** the overview's storage map: parts that add up to the volume's capacity, each with a description and a danger tone, a remainder that says why it was not measured, and no byte counted twice. **Still an idea:** the per-part confidence figure and a snapshot listing.

## What the system holds, without root (a tester's report, 2026-12-01)

A tester's Mac: 483 of 494 GB used, "System Data" 160 GB, "macOS" 49 GB (28 GB on a Mac with no pending update).
The analyzer (plan [057](../plans/057-analyzer/readme.md)) found 143 GB of the Data volume it could not explain: almost
all of it in other accounts' closed folders (Storage settings: "Other Users & Shared" 194 GB, of which the walk read
58 GB), and **none in snapshots** — Disk Utility showed 0 snapshots on the Data volume. The `com.apple.os.update-…`
snapshots a listing of `/` shows belong to the sealed system volume: they are the running system, not space to explain.
The system's own share ("macOS") was swollen by two things the user can act on but Fresher cannot:

- **A pending macOS update**: the Update volume at 1 GB instead of a few MB, Preboot 7 GB larger; five updates were
  waiting. It goes away when the update is installed or cancelled.
- **Swap in use**: 8.4 of 9.2 GB on the VM volume; a restart gives it back.

What can be shown **without root**, since the app never runs as administrator (plan
[006](../plans/006-permissions/readme.md)):

| Fact                                                         | Without root                                                    |
| ------------------------------------------------------------ | --------------------------------------------------------------- |
| The system's volumes (System, Preboot, Update) and VM volume | yes — already on the map (plan 012)                             |
| Swap in use now (`vm.swapusage`)                             | yes                                                             |
| Local snapshots of the Data volume: names and dates          | yes (list the Data volume's, not `/`'s: those are the system's) |
| The size of each snapshot                                    | **no** — needs root; only the map's remainder hints at it       |
| Which updates are available and their sizes                  | **no** — it asks Apple's servers, and the app has no network   |
| Other accounts' folders, `/private/var/db`                   | **no** — named as the remainder's reason                        |

So the explainer names the cause and the step, never a size it cannot measure:

- "A macOS update is waiting. Install it or cancel it in System Settings → General → Software Update; the space it
  holds comes back." Read from the Update volume's size, never from the network.
- "8.4 GB of memory is swapped to the disk. A restart gives it back."
- The snapshot listing shows names and dates, and points to Disk Utility (View → Show APFS Snapshots) for their sizes.

Information only: nothing here is a finding or a file to delete. Where it is shown with a step to take, it belongs on
the [Yours to decide](./yours-to-decide.md) screen's "Needs a step from you".

