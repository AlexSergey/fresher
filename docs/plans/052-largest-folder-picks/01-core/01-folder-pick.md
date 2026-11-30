# 052/01/01 — A listed folder is picked

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** core, engine, app/tauri,
app/ui (bindings), e2e

`pickable` judges a plain folder as any row (`crates/engine/src/largest/mod.rs`); `pick_own_item` takes a plain folder
only when the Folders list holds it now (`crates/engine/src/own.rs`); `FolderRow.offer` and `picked`
(`crates/core/src/largest/`, `crates/engine/src/largest/folders.rs`); `core.own-file.reason.project` for a folder
holding `.git`; the bindings regenerated. Tests first, negative first: a protected or standard folder, a folder holding
a claimed node or an ignored path, a folder not on the list (Browse's), a link, the home, a stale id are refused; a
pick of a listed folder is High, `MoveToTrash` of the folder, reads as a project when it holds `.git`; a file inside it
is left out of the plan as covered; the confirmation refuses it once it is ignored; the e2e flow moves a listed folder
to the Trash and puts it back. Checks: `cargo nextest run -p fresher-core -p fresher-engine -p fresher-app
-p fresher-e2e --test largest`, clippy, fmt.
