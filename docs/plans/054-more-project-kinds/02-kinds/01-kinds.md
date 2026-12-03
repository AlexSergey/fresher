# 054/02/01 — The kinds and their rows

**Status:** 🔨 built, closes after the user's walk · **Version:** 0.3.0 · **Date:** 2026-12-03 · **Modules:** core, modules

One commit, because the module's table must list every artifact of the core. `crates/core/src/system/projects.rs`:
`DotNet`, `Php`, `Elixir`, `Haskell`, `CMake`, `Zig` after `Dart` in `ALL`; their markers and artifacts and
Python's and Gradle's new ones (design, section 1); `inner_marker()` (`DotNet` → `("obj", "project.assets.json")`).
`finder.rs`: a `Look::InnerMarker(kind)` interest per inner marker; a matched folder named as its folder makes its
parent a root of the kind. `modules/stale-projects`: `kind_name` for the six kinds, the 20 new rows of
`artifacts.toml` (design, section 3), the interests' list in `built`; the reason `stale-projects.reason.tool-caches`
(design, section 6) with a stale project's `.pytest_cache` in `fixtures/homes/stale-projects-offered.toml`, so a run
uses it; the golden `stale-projects.json` regenerated.

Tests first, negative first: `project.assets.json` in a folder not named `obj`, or in an `obj` inside
`node_modules` or another project's artifact, makes no project; no marker belongs to two kinds; no artifact is a
marker. Positive: every kind has a marker by name or inside; a .NET project is found by its `obj` with `obj` and
`bin` as artifacts; a PHP project by `composer.lock`; the table has 30 rows; each new row is offered in its category
for a stale project; a CMake `build` is offered only with `CMakeCache.txt`. Checks: `cargo nextest run -p
fresher-core -p fresher-module-stale-projects -p fresher-module-unused-toolchains -p fresher-engine`, clippy, fmt.

## As built

Commit `50f94b4e`.

- A .NET project is known by `obj/project.assets.json` (the inner marker), accepted only for a folder named `obj` below a named folder: a path `/obj` at the filesystem's root is refused.
- The table has 30 rows.

- Final review (2026-12-03, call 23): PHP's `vendor` requires `autoload.php`; .NET's `bin` keeps no inside file, its weakness said in `docs/categories/stale-projects-build-output.md`.
