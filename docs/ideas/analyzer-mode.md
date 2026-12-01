# Analyzer mode

**Since:** 2026-12-01 · From a tester's feedback on 0.2.0

## Problem

A tester's Mac was very full; Fresher freed only 5 GB, and neither the tester nor we could tell where the rest of the
space went. The app shows what its modules know; it does not tell us what it misses on a Mac we cannot look at.

## Direction

A shell script outside the app (`tools/analyzer/`): a read-only look at the whole disk (every volume, folders outside the
home, other accounts, files held open by processes, snapshots) written to one report file in `~/Downloads`. The tester
sends the file by hand; a script in the repository reads it and tells what Fresher misses. Taken by plan
[057](../plans/057-analyzer/readme.md).
