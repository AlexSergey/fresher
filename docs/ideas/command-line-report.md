# A command-line report

**Since:** 2026-12-09

## Problem

Developers live in the terminal. To answer "how much can I free and where" they must open the app, while the same core
could answer in one command, in a script or over SSH on another Mac.

## Direction

- A small command that runs the same scan as the app and prints the categories with sizes and danger levels, as text
  or as JSON.
- **It only reads.** No delete, no flag that deletes: removing stays in the app, behind its confirmation
  ([`../rules.md`](../rules.md); "Nothing without the user"). The report ends with "open Fresher to clean".
- The same rules and the same modules as the app, so the numbers match what the app shows.

## From users (2026-12-24)

Readers of a post about the app asked for a CLI, and proposed a way to use it:

- The report carries the same guarantees as the app's; what to do with it is the user's own business. This fits the
  direction above: a stable, documented JSON is what makes it useful in a script.
- The user's own script checks the report. When it is not satisfied, the report opens in the app for a closer look.
  This fits too, as a way into the app with those items at hand. A report is old and can be edited, so the app would
  take it only as a list to look at, and decide again from its own scan.
- When the script is satisfied, it applies the cleanup. **This conflicts with the rules**: nothing is deleted without
  the user's confirmation of that exact set, and no deletion is automatic
  ([`../restrictions/deletion-safety.md`](../restrictions/deletion-safety.md)). Not part of the idea unless the user
  changes the rule.

Open questions:

- Does "open this report in the app" belong to the first version, or is the JSON enough?
- How is it installed: inside the app bundle and linked by the Homebrew cask, or a separate formula?
- Does it reuse the app's settings (exclusions, enabled modules) or take its own flags?
