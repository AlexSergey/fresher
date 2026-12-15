# Storage History

**Since:** 2026-11-15 · The user's title: "Storage History & Time Machine" — renamed, since Time Machine is the name of
Apple's backup.

**Plan:** [056](../plans/056-growth-since-last-scan/readme.md) writes the points from 0.3.0;
[010](../plans/010-history/readme.md), for 0.5.0, reads them.

**Built** (plan 010, growth): after a scan, Clean up and Apps say which apps, folders and categories grew since an earlier
scan, by how much and since when; a macOS update in between is named; each point keeps the macOS version. **Built**
(plan 010, charts): History shows the used space and each category over time, and compares any two scans. **Still the
idea**: everything below that needs whole states kept, the comparison down to folders first, which is not in 0.5.0,
and what grew across a macOS update, part by part.

## Problem

"The disk was fine a month ago" — but what changed since?

## Direction

- The disk's state over time: yesterday, 7 days, 30 days, 90 days, a year — broken down by app and category.
- "In the last month Docker grew by 24 GB, Chrome by 3.2 GB."
- Compare any two saved states and see exactly what changed (added, removed, grown), down to folders.
- Built on watch mode: every scan saves a snapshot
  ([`architecture/snapshots-and-watch-mode.md`](./architecture/snapshots-and-watch-mode.md)); totals of every scan are
  kept, full trees for recent scans only.
- History has points only where the user scanned: no background scans ([`../goal.md`](../goal.md), section 8). The
  timeline says so ("no scan between 3 and 17 March").
- **What a macOS update brought** (2026-12-10): each saved point keeps the system's version, so the history marks
  the first scan after an update and says what grew across it ("since macOS 27.2: system storage +6 GB, Xcode's
  device support +4 GB"). Read at scan time only, never by watching for updates.

Open questions:

- Retention: how many full trees, and the size budget of the database.
