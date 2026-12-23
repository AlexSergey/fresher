# What holds a removed item keeps its scan size

**Status:** open · **Updated:** 2026-12-23

## Symptom

A finding, or a part of an app, that contains something removed since the scan shows the size of the scan until the
next scan, so it can show too much: at most the whole size of what was removed. The confirmation, the report and
History use that size. It is so after a nested item removed whole and after one removed in part (plan
[065](../plans/065-long-cleanups/readme.md)). "Freed" is measured on the volumes and is not affected.

## Cause

A cleanup takes the removed items out of the results but measures nothing again: what holds them keeps the size the
scan gave it. An item removed in part is held back at or below its path
([architecture](../architecture/README.md#a-cleanup-in-the-engine)), not above it. It was so before plan 065.

## What was tried

Nothing. Plan 065 pinned it with a test (`a_folder_that_holds_what_was_removed_in_part_is_kept`).

## Options left

- Measure what holds a removed path again when a cleanup ends.
- Mark such a finding and ask for a scan before it is cleaned.
