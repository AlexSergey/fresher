# The scan's progress runs to 99 %, then waits there

**Status:** fixed (the estimate counts entries, not bytes) · **Updated:** 2026-12-12

## Symptom

Seen by the user on a real home while walking plans 061 to 063: the scan's progress reaches 99 % very quickly and
stays there for a long time before the scan ends.

## Cause

The percent was the walked bytes against the expected bytes, and bytes do not follow the time a scan takes: reading a
folder costs by its entries. The logical size of one sparse disk image (a container runtime's can say terabytes) fills
the bar at once; large files make it jump. The estimate was too small as well when the last scan could not read a
place this one can (a switch turned on, Full Disk Access given): on the developer's home 100 GB expected, 424 GB
walked. Which of the two the user's scan met was not recorded.

## Fix

`ScanProgress.expected` is in entries (`crates/engine/src/estimate.rs`): the files and folders of every root of the
last state, else the file numbers in use on the roots' volumes (`DiskSpace.entries`). When this scan may read a place
the last state could not, the larger of the two is taken. Measured on the developer's home (4.8 million entries, an
optimized build): 40 % at half the time, 79 % at 80 %, 92 % at 90 %; the last progress comes 0.4 s before the end.

## What is left

- A first scan, and the first after more places opened, is estimated by the whole volume, which holds more than the
  scan reads: the bar ends early (84 % on that home, 24 % with Desktop, Documents and Downloads off) and the result
  shows.
- A rescan reads only what changed, against the estimate of a full scan: its bar also ends early.
