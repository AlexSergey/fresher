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

Open questions:

- How is it installed: inside the app bundle and linked by the Homebrew cask, or a separate formula?
- Does it reuse the app's settings (exclusions, enabled modules) or take its own flags?
