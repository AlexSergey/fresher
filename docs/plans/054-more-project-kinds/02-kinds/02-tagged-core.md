# 054/02/02 — Tagged folders in the core

**Status:** 🔨 built, closes after the user's walk · **Version:** 0.3.0 · **Date:** 2026-12-03 · **Modules:** core, testing, engine, modules

`finder.rs`: `Look::Tagged` for `MarkerFile("CACHEDIR.TAG")`, kept only with `Match::marker == Some(Valid)`; each
kept project's tagged folders (design, section 2: the deepest root holding it, never the root, an artifact or inside
one, inside `.git` or `node_modules`, outermost only), queried after its caches and skipped from its own folders and
from the projects that hold it. `projects.rs`: `Project.tagged: Vec<Artifact>`. Every `Project { … }` built in
tests gains `tagged: Vec::new()` (`facts.rs`, `engine/src/session.rs`, `unused-toolchains`, `stale-projects`).

Tests first, negative first (`finder_tests.rs`): an unsigned tag; a tag in the root, in `target`, in `node_modules`,
in `.git`, inside another tagged folder; a tag in a nested project is not the outer one's. Positive: a tagged
`tools/.cache` with its sizes and last change; a write inside it does not move the project's last activity; the
walk not ended gives it partial empty sizes. Checks: `cargo nextest run -p fresher-core -p fresher-engine -p
fresher-testing -p fresher-module-unused-toolchains -p fresher-module-stale-projects`, clippy, fmt.

## As built

Commit `7069fd69`.

- The core also drops a tagged folder that holds a project root, besides the design's rules (the module still refuses one that slips through).
- Every `Project { .. }` built in tests gained `tagged: Vec::new()`; `docs/architecture/modules.md` names tagged folders among what the last activity skips.

- Final review (2026-12-03, call 20): the finder keeps a tagged folder only when its name starts with `.` or holds `cache` in any ASCII case (`is_cache_name`); another is not tagged and counts in the project's last activity.
