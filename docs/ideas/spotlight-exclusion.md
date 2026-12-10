# Keeping build folders out of Spotlight

**Since:** 2026-12-10

## Problem

Spotlight indexes every file of every `node_modules`, `target` and `.venv` on the Mac. The index grows, indexing
spends CPU and battery after each install or build, and search results fill with files nobody looks for.

## Direction

- An empty file named `.metadata_never_index` inside a folder tells Spotlight to skip it; it needs no administrator
  rights and is undone by removing the file.
- Fresher already knows the projects' build and dependency folders (the stale-projects module): Suggestions could say
  "Spotlight indexes 41 build folders; keep them out of the index" with what it changes.
- **This writes into the user's folders**, which the app never does today: it would be advice with the steps first,
  and an action only after a design that settles the rules for writing (a confirmation per set, a way to list and undo
  every marker the app placed).

Open questions:

- Does macOS still honour the marker on current versions, and on all volumes?
- How much does it save: the index's size lives in the system's folders the app may not read.
- A folder the user wants to search (a vendored dependency they read) must stay indexed: per project, or all at once?
