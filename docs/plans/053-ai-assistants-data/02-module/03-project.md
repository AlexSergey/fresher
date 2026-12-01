# 053/02/03 — The project of a session

**Status:** 🔨 in progress · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** modules

`src/project.rs`: `encode(&Path) -> String` (every character that is not an ASCII letter or digit made `-`),
`project_of(folder_name, candidates, walked) -> Project::{Found { path }, NotFound { name }}` in the order of design
2, and `in_use(project, folder_name, live_folders)`. Tests first, negative first: a decoded path the walk did not
see is not found; a candidate of another encoding is not taken; `NotFound` strips only the home's own encoded
prefix; a folder beside the project (`/a/bc` for `/a/b`) does not make it in use; positive: a running folder, a
found project's root and a walked decoded path each name the project; a path with `.`, `_` and spaces matches by
encoding; an assistant working inside the project makes it in use.
Checks: `cargo nextest run -p fresher-module-ai-assistants`, clippy, fmt.
