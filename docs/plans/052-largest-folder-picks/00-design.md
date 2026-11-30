# 052 — Remove a folder from Largest: the design

**Status:** 🔨 in progress · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** core, engine, cleaner,
app/tauri, app/ui, e2e, docs

## Intent

The user, 2026-11-30 (translated): "On Largest → Folders, let us add the checkbox for Review too, it looks different
from Files." Asked, the user chose: a folder is removed whole, at High. This replaces the non-goal of plan
[044](../044-largest-folders/00-design.md) ("Removing a folder from Largest, in any way"), the user's decision of
2026-11-26.

## Goals

1. **A tick on every Folders row**, in the same place and look as on Files. A ticked folder goes to Review as a pick,
   beside the picked files, and is removed whole.
2. **At High, like a picked file**: the core's own category `core.own-file`, never pre-selected, ticked one by one,
   the confirmation's "I have checked" tick, the Trash by default. A folder marked "Project" (it holds `.git`) says in
   Review that it may hold work not committed or not pushed.
3. **The same judgement as any removal**, at the pick, at prepare and at confirm: never a protected or standard place,
   an app bundle, a package's inside, a link, a place a module claims, a folder holding an ignored path or a claimed
   node. Those rows stay without a tick and say why, as Files' withheld rows do.
4. **Browse stays read-only**: no tick there.
5. **The words follow**: plan 044's non-goal is marked as replaced; test cases LF-02…LF-04 and HL-03; the
   architecture's Largest part; the category's page; the changelog.

## Non-goals

- A tick on Browse.
- Running `git` to tell whether a project has work not committed or not pushed: the Review line says it may.

## The changes

1. **The pick.** `pickable` (`largest/mod.rs`) no longer refuses a plain folder: every pick is judged by
   `judge_reached` as Files and Browse judge it, at the pick and again at prepare and confirm (`check_picks`,
   `still_offered`). `pick_own_item` takes a plain folder only when the Folders list holds it now
   (`left_alone` with the settings as they are): Browse's folders, the home and every folder the list leaves out are
   refused `NotOwnItem`; a file, a package and a folded subtree are picked as before.
2. **The rows.** `FolderRow` gains `offer` (`judge_reached`: the listed folder holding explained items is
   `Withheld(HoldsExplained)`) and `picked` (the finding the user already picked it as), as `LargestRow` has them.
3. **The project line.** A picked folder holding a `.git` folder takes the reason `core.own-file.reason.project`
   ("…it may hold work you have not committed or pushed…") instead of `reason.folder`; no `git` is run.
4. **Counted once.** The plan already leaves out an item inside another item that goes (`SkipReason::Covered`), so
   the confirmation and the cleanup count a file inside a picked folder once. The selection's summary (the selection
   bar, Review's tiles) adds nothing for a picked path inside another picked path.
5. **The UI.** `FolderRow` takes `checked` and `onToggle` and the same leading checkbox (or its empty place) as
   `OwnItemRow`; a withheld row's second line is the core's reason instead of its age. `FoldersList` takes the
   `useOwnPick` of the screen, shared with Files. The ⚙ menu stays. The rule line no longer says Fresher never removes
   them.

## Decisions

The user, 2026-11-30 (translated): **a folder on Largest → Folders is ticked and removed whole, at High**, in 0.2.0;
Browse stays read-only.

## Open questions

None.

## Agent's calls (to check)

1. A "Project" folder gets a line in Review about uncommitted or unpushed work (no `git` is run).
2. A file inside a picked folder is counted once, as part of the folder.
3. Rows that cannot be removed stay without a tick and say why, as on Files.
4. The Folders list's membership is checked at the pick only; prepare and confirm judge the pick as a picked file
   is judged (a changed size or days setting does not drop a pick already made).
5. A withheld Folders row shows the core's reason in place of its age line (the row keeps its height).
