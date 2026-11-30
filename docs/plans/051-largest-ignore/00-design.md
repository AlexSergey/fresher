# 051 — Ignore on Largest: the design

**Status:** 🔨 in progress · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** engine, app/tauri, app/ui,
e2e, docs

## Intent

The user, 2026-11-30 (translated): on Largest, add Ignore too (turned back off in Settings), and Show in Finder, as on
Scan.

## Goals

1. **One row menu on Largest.** Every row of Files and Folders (and Browse) gets the ⚙ menu that Scan's rows have:
   **Show in Finder**, a separator, **Ignore this item**. The text button "Show in Finder" on the rows goes into the
   menu, so Largest and Scan look and work alike.
2. **Ignore is the path ignore that exists.** Ignoring a Largest row adds `IgnoredEntry::Path` for its path, the same
   entry that "Ignore this item" on Scan adds. The path then leaves Largest (Files, Folders, Browse) and the findings
   at that path leave Scan. It is listed in Settings → Ignored, and restoring it there brings it back on both.
3. **Sizes stay true.** An ignored path is hidden, not subtracted: a parent folder's size still counts it (the disk
   holds it). A folder holding an ignored path stays withheld from removal as today (it opens, its other rows show).

## Non-goals

- A separate "hidden on Largest only" list (the user chose one ignore for both screens).
- Ignoring a whole folder's kind or a pattern.

## Design, in short

- **Core.** The Largest queries (items, folders, places) leave out a node whose path is ignored, or lies under an
  ignored path, the same way the findings view leaves out ignored findings; no new setting key. An ignore command for
  a Largest node takes the node's id, never a path from the UI (as `revealNode` does); the core resolves the path and
  adds the entry. Its tests: an ignored file and an ignored folder leave every Largest list; a restore brings them
  back; a parent's size is unchanged; ids from an older scan are refused.
- **UI.** A `useLargestRowMenu` beside `use-row-menu.ts`, the same `Menu` primitive and texts
  (`ui.finding-list.reveal`, `ui.finding-list.ignore`); the row components (`own-item-row`, `folder-row`) take the
  menu instead of the reveal button. An ignore is undoable from the toast the Scan ignore already shows, if it shows
  one.
- **Words.** `docs/test-cases/` (a case for ignore on Largest and its restore), the Largest and ignore parts of
  `docs/architecture/`.

## What the code already does

Read on `feat/051-largest-ignore` (2026-11-30): Files (`files_page`) and Folders (`left_alone`, verdict `Drop`)
already leave out an ignored path and what lies under it, and their lists are asked again when an ignore list
changes (`ignoreChanges`). Browse (`own_place`) still lists an ignored row, withheld with the reason `Ignored`; the
Files rows have no Show in Finder yet. Scan's ignore shows no undo toast, so Largest's shows none either.

## The changes

1. **The target.** `IgnoreTarget::Node { node: NodeId }` beside `Finding`: the engine resolves the node of the last
   state as `reveal_node` does (one helper for both) and adds `IgnoredEntry::Path`. `NoScan` before a scan, `Busy`
   while one runs, `StaleNode` for a node of another state or none, `NotOwnItem` for the home, a path outside it or
   one a cleanup removed. No new command: the shell's `ignore` takes the new target.
2. **Browse.** An ignored row (its path or a folder above it) leaves the page and its total, as a removed row does; a
   folder holding an ignored path stays a withheld row that opens.
3. **The UI.** `useLargestRowMenu` (`screens/use-largest-row-menu.ts`) builds the menu of a node: Show in Finder
   (`revealNode`), a separator, Ignore this item (`ignore({ kind: 'node' })`). `OwnItemRow` and `FolderRow` take
   `menu` in place of `onReveal`; the ⚙ trigger ends the row after the size, as on Scan, named "Options for {name}".
   The texts `ui.folder-row.reveal` and `ui.folder-row.reveal-label` go.

## Decisions

The user, 2026-11-30 (translated):

1. **Ignore on Largest is the one path ignore** shared with Scan, restored in Settings → Ignored.
2. **The ⚙ menu as on Scan** (Show in Finder, Ignore this item) on Largest's rows, **in 0.2.0**.

## Open questions

None.

## Agent's calls (to check)

1. The text button "Show in Finder" moves into the menu (one look for both screens).
2. Browse rows get the menu too.
3. A parent folder's size keeps counting an ignored child.
