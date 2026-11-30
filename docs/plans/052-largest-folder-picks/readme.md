# 052 — Remove a folder from Largest

**Status:** 🔨 in progress · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** core, engine, cleaner, app/tauri,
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
| 01  | [The core](./01-core/readme.md)        | 🔨 in progress | —          | a listed folder is picked, `FolderRow.offer` and `picked`, the project line |
| 02  | [The ticks](./02-ui/readme.md)         | 🔨 in progress | 01         | the Folders row's checkbox, a pick inside a pick counted once, e2e, the gallery |
| 03  | [Docs and finish](./03-docs/readme.md) | 🔨 in progress | 02         | test cases, architecture, category, changelog, the checks            |

01, then 02, then 03.

## Finish

The affected tests (engine, cleaner rehearsal, tauri, UI, e2e of Largest), gallery baselines for the Folders rows,
`npm run pre-push`; `npm run dev:sandbox -- largest-folders`: tick a folder and a file inside another, Review,
confirm to the Trash, put back from Cleanups.

## Conclusions

Not written yet.
