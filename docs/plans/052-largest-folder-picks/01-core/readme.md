# 052/01 — The core

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** core, engine, app/tauri,
app/ui (bindings), e2e

The design: [`../00-design.md`](../00-design.md).

## Steps

| #   | Step                                              | Status         |
| --- | ------------------------------------------------- | -------------- |
| 01  | [A listed folder is picked](./01-folder-pick.md)  | ✔️ done        |

## Conclusions

Built as designed: `pick_own_item` takes a plain folder only while the Folders list holds it, then judges it as a
picked file at the pick, the prepare and the confirm (call 4); `FolderRow.offer` and `picked`; a folder holding
`.git` reads as a project (`core.own-file.reason.project`, no `git` run); a file inside a picked folder is left out of
the plan as covered; the e2e flow moves a listed folder to the Trash and puts it back.
