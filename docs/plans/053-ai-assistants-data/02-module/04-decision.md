# 053/02/04 — The decision and the report

**Status:** 🔨 in progress · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** modules

`src/decide.rs`: the nine rows of design 4 on one session, its `Live`, its project, the clock's now and the days;
`src/report.rs`: an offered session's finding (title, reason, sizes as the sum of its parts, `MoveToTrash` of the
transcript or `MoveTogether` of its parts, the transcript first, `unchanged_since` the newest time of its parts) or a
left-out item per part kind with its reason; `lib.rs`'s `finish` reads the facts once (processes, the running
sessions' files, the projects, the walked folders) and decides every session in path order. Tests first, negative
first: one per row 1 to 8, the in-use session's every part left out, nothing of the never-offered places claimed;
positive: an old session offered with its project's title and reason, its parts and `unchanged_since`; one part
alone gives `MoveToTrash`. Checks: `cargo nextest run -p fresher-module-ai-assistants`, clippy, fmt.
