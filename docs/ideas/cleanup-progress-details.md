# Where the item in hand is, and how long the cleanup runs

**Since:** 2026-12-23

## Problem

While a cleanup runs, the screen names the item in hand by its file name only. A user of the app cleaned 1,349 log files
(issue #26), many with names like `00.options.out`, and could not tell where the one in hand lay or how long the cleanup
had been going. They asked for the item's whole path, the time since the start and the time each file took.

## Direction

- **The path** under the item's name, with the home as `~`, shortened in the middle when it is long; the whole path as
  the tooltip. Its line keeps its height, so nothing jumps when the item changes.
- **The time since the start** beside "Moving 1,185 of 1,349", shown once the cleanup has run for some seconds. The core
  gives it, as it gives the item's time.
- **The time of the item in hand** is built by plan [065](../plans/065-long-cleanups/readme.md) for an item that takes
  more than 5 seconds. The time of every quick file would only flicker.
- After the cleanup, the result may say how long it took, and name the slowest items when some took long: the session log
  knows them already.

Not wanted: an estimate of the time left. It would be a guess (plan 065, "Non-goals").

Open questions:

- Is the path shown always, or only when the name alone does not tell the item apart?
- Do the slowest items belong on the result screen, or only in the report of Settings → Advanced?
