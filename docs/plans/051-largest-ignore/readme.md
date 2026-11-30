# 051 — Ignore on Largest

**Status:** 🔨 in progress · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** engine, app/tauri, app/ui, e2e,
docs

Approved by the user on 2026-11-30; built from the same day.

## Goal

Ignore and Show in Finder on every row of Largest (Files, Folders, Browse), through the one ⚙ menu Scan's rows have.
An ignored row leaves Largest and its findings leave Scan; Settings → Ignored restores it on both. The design, its
decisions and the agent's calls: [`00-design.md`](./00-design.md). Branch `feat/051-largest-ignore`, squash-merged
into `main` once, when plan 03 is done.

## Plans

| #   | Plan                                       | Status         | Depends on | What                                                              |
| --- | ------------------------------------------ | -------------- | ---------- | ----------------------------------------------------------------- |
| 01  | [The core](./01-core/readme.md)            | 🔨 in progress | —          | `IgnoreTarget::Node`, Browse leaves ignored rows out, the bindings |
| 02  | [The rows' menu](./02-ui/readme.md)        | 🔨 in progress | 01         | `useLargestRowMenu`, the rows take the menu, e2e, the gallery      |
| 03  | [Docs and finish](./03-docs/readme.md)     | 🔨 in progress | 02         | test case, architecture, the checks                               |

01, then 02, then 03.

## Finish

The affected tests (engine, tauri commands, UI, e2e of Largest), gallery baselines retaken for the changed rows,
`npm run pre-push`; `npm run dev:sandbox -- largest-folders` and `-- large-files`: ignore a file and a folder, see
them leave Largest and Scan, restore them in Settings.

## Conclusions

Not written yet.
