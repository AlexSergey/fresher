# 060 — What Fresher cannot remove is not offered

**Status:** 📝 draft · **Version:** 0.3.0 · **Date:** 2026-12-05 · **Modules:** core, engine, app/tauri, app/ui, e2e,
docs

Drafted on 2026-12-05 from the user's walk of 0.3.0. A draft in one file, the recommended decisions taken.

## Intent

The user (2026-12-05, translated): a card holds only what can be removed; what cannot goes under "Found, but left
out". Today a finding the scan read as not removable (`Removability::NeedsAdministrator`, `Locked`,
`ProtectedBySystem`) is still a finding: its row has no checkbox and a badge ("Needs an administrator"), but its size
is in its card, in "can be freed" on the disk ring and in Review's sum, and ticking the card plans it, so the cleanup
opens on "Nothing here can be removed". Most modules leave such paths out themselves (`not-yours`), but not every one
(the JetBrains and old-projects modules have no such reason), so it can happen on a real Mac. The user asked for a
section of its own that says Fresher does not run as an administrator and what to do if the user is sure, for every
item that needs an administrator, whichever module found it, and a block that stands out in that zone; the wording is
the agent's.

## Goals

- A finding that is not removable is in no card, no category total, no "can be freed", no Review and no plan. One rule
  in the engine, for every module.
- Under "Found, but left out" on Scan, first in it and standing out (a tile tinted with the attention colour, a key
  icon, its own title), a block **"Fresher cannot remove these"** that gathers, from every module, every item that
  needs an administrator: the unremovable findings above and the modules' own left-out lines that say so today
  (`not-yours`, `system` and the like, in every module). One line per item (name, path from `~`, size), grouped by why:
  - Needs an administrator: "Fresher works with your account's rights and never asks for an administrator's password,
    so it leaves these alone. If you are sure one can go, Show in Finder and drag it to the Trash; macOS asks for the
    password."
  - Locked: "You locked these in Finder. To remove one, Show in Finder, choose File → Get Info and untick Locked; Fresher
    offers it after the next scan."
  - Protected by macOS: "macOS protects these to keep the system working. They are listed so you know what takes the
    space."
- Nothing of it can be ticked. An unremovable finding has Show in Finder (by finding id, as today, never by a path
  from the UI); a module's left-out item shows its name, path and size, as left-out items do now.
- Those lines leave the module tiles: a module tile keeps only its other reasons (an app is open, changed lately,
  could not tell).

## Non-goals

- Running anything as an administrator, or asking for a password.
- Changing what modules decide: they keep leaving such paths out; only where the line is shown changes.
- Moving these into Suggestions; that is 0.4.0 ([idea](../../ideas/suggestions.md)), which may take this block over.

## Design

- **Engine:** `Results::totals` counts removable findings only (`totals_of` already takes a filter), so the cards, the
  overview's `found` and the map's "can be freed" drop them. `Overview` gains `unremovable`: per removability, the
  count and the sizes. `get_findings` takes a filter for the unremovable findings (paged, like today's lists). A plan
  of a whole category or zone skips them without a word (they were never offered); a plan naming one by id still
  refuses it (`NotRemovable`), as today.
- **UI:** the category's details list only removable findings (the badge goes from the row; the row's removable check
  stays as a guard). "Found, but left out" gets the block above, after the module tiles, one folded line per
  removability like the other lines, opening to the items with Show in Finder. A category whose findings are all
  unremovable has no card; it is in the block only.
- **Core:** a module declares its reasons that mean "needs an administrator" as it declares its kept ones today
  (`ModuleDescriptor::with_administrator`, a third `LeftOutKind`, `administrator`); the contract test checks that every
  module's `not-yours`-like reason is declared so. The UI gathers the counts of that kind from every module into the
  block, under the "Needs an administrator" line, whatever their own sentence.
- **Texts:** three new core keys for the block's lines (above); the existing `core.removability.*.how` stay for Review's
  and the cleanup's refusals.
- **Tests:** engine (totals, overview, plan of a category with an unremovable finding), UI unit (the block, the card
  without it), e2e (a mocked scan with one finding per removability: no card size, the block lists them, Show in
  Finder calls the core by id), the sandbox case files where a finding is unremovable, screenshots.
- **Docs:** architecture (the rule and the overview field), the changelog, the test case LO-03 in
  `test-cases/left-out-lines.md`.

## Decisions

- Before 0.3.0: "can be freed" must not count what cannot be freed (the agent's recommendation; the user to confirm).

## Agent's calls (to check)

1. The block's title "Fresher cannot remove these" and the three texts above.
2. A module's own "needs an administrator" reasons are found by a declared kind (`LeftOutKind::Administrator`),
   not by their key's name; `locked` reasons (logs, temp) go to the block's Locked line the same way
   (`LeftOutKind::Locked`).
3. An unremovable finding stays a finding inside the engine (it keeps its id for Show in Finder and Ignore), rather
   than becoming a module's left-out line.
4. A plan of a whole category skips them silently; only a plan naming one by id says it cannot be removed.
5. The demo module's made-up caches (`/demo/...`, never walked, so "needs an administrator") move to this block in
   development builds: they show it working.

## Conclusions

Not built yet.
