# 051 — Ignore on Largest

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** engine, app/tauri, app/ui, e2e,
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
| 01  | [The core](./01-core/readme.md)            | ✔️ done        | —          | `IgnoreTarget::Node`, Browse leaves ignored rows out, the bindings |
| 02  | [The rows' menu](./02-ui/readme.md)        | ✔️ done        | 01         | `useLargestRowMenu`, the rows take the menu, e2e, the gallery      |
| 03  | [Docs and finish](./03-docs/readme.md)     | ✔️ done        | 02         | test case, architecture, the checks                               |

01, then 02, then 03.

## Finish

The affected tests (engine, tauri commands, UI, e2e of Largest), gallery baselines retaken for the changed rows,
`npm run pre-push`; `npm run dev:sandbox -- largest-folders` and `-- large-files`: ignore a file and a folder, see
them leave Largest and Scan, restore them in Settings.

## Conclusions

**Done on 2026-11-30, after the user's walk.** The user's word (translated): "everything works well, let's release".

**What was built** (squash-merged as `b8a6094d`): every row of Largest has Scan's row menu, Show in Finder and Ignore
this item. Ignoring a row adds the one path ignore Scan uses, by the node's id: the path leaves Largest and its
findings leave Scan, and Settings → Ignored restores it on both. A parent's size still counts an ignored child, and a
folder holding one stays withheld (calls 1 to 3 taken as designed).

**What the walk changed**: Settings → Ignored cuts a long path in the middle, as Largest does, and its button says
"Restore" (`33194341`).
