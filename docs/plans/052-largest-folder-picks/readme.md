# 052 — Remove a folder from Largest

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** core, engine, cleaner, app/tauri,
app/ui, e2e, docs

Approved by the user on 2026-11-30; built from the same day.

## Goal

A tick on every row of Largest → Folders, as on Files: a ticked folder goes to Review as a pick of the core's own
category and is removed whole, at High, through the same judgement as a picked file. Browse stays read-only. The
design, its decisions and the agent's calls: [`00-design.md`](./00-design.md). Branch `feat/052-largest-folder-picks`,
squash-merged into `main` once, when plan 03 is done.

## Plans

| #   | Plan                                   | Status         | Depends on | What                                                                 |
| --- | -------------------------------------- | -------------- | ---------- | -------------------------------------------------------------------- |
| 01  | [The core](./01-core/readme.md)        | ✔️ done        | —          | a listed folder is picked, `FolderRow.offer` and `picked`, the project line |
| 02  | [The ticks](./02-ui/readme.md)         | ✔️ done        | 01         | the Folders row's checkbox, a pick inside a pick counted once, e2e, the gallery |
| 03  | [Docs and finish](./03-docs/readme.md) | ✔️ done        | 02         | test cases, architecture, category, changelog, the checks            |

01, then 02, then 03.

## Finish

The affected tests (engine, cleaner rehearsal, tauri, UI, e2e of Largest), gallery baselines for the Folders rows,
`npm run pre-push`; `npm run dev:sandbox -- largest-folders`: tick a folder and a file inside another, Review,
confirm to the Trash, put back from Cleanups.

## Conclusions

**Done on 2026-11-30, after the user's walk.** The user's word (translated): "everything works well, let's release".

**What was built** (squash-merged as `cf8732f2`): a row of Largest's Folders list ticks for Review, as Files' rows do,
and the folder goes whole at High: never pre-selected, the confirmation's "I have checked" tick, the Trash by default.
A project folder (one holding `.git`) says in Review that it may hold work not committed or pushed. A file inside a
picked folder goes with it and is counted once. Browse stays read-only. This replaces plan
[044](../044-largest-folders/readme.md)'s non-goal "nothing on Folders is removed", at the user's request after
044's walk. Every agent's call was taken as designed.

**After the walk**: Review opens with nothing ticked, a pick from Largest too (`196440d2`, plan
[043](../043-build-flags/readme.md)'s conclusions).
