# How to get it back

**Since:** 2026-12-01

## Problem

Every category already says what happens after its items go ("the next build downloads them again"). A developer who
removed a cache or a project's dependencies still has to remember the exact command that brings them back, and the
fear of not knowing it keeps some from removing anything.

## Direction

- Each category that holds regenerable data names the command that makes it again, in its details and in the cleanup
  journal: `npm install` in the project folder, `cargo build`, `xcrun simctl runtime add`, `ollama pull <model>`,
  `brew fetch`, and so on. The command is text to copy; the app never runs it.
- The journal entry of a removal keeps the command next to the removed path, so "Put back" has a second answer once
  the Trash is emptied: "make it again with …".
- A category with no such command (a log, a crash report) says "nothing to bring back; it is not needed".
- Open questions: per category or per finding (a project's own package manager, a model's exact name)? Does the
  command belong in the module's table, next to the description, so the catalogue lists it too?
