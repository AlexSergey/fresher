# 054 — More kinds of project artifacts

**Status:** 📝 draft · **Version:** 0.3.0 · **Date:** 2026-11-30 · **Modules:** modules, core, testing, sandbox, e2e,
app/ui, docs

A one-file draft: the design in short, with the recommended decisions taken as agent's calls. Plans, steps and
`00-design.md` are written when the draft is approved.

## Intent

The idea [More kinds of project artifacts](../../ideas/more-project-kinds.md). `modules/stale-projects/artifacts.toml`
knows ten folders; Python, Node tools, .NET, PHP and other ecosystems' stale projects are offered nothing.

## Goals

1. A table row may require a marker **inside** the artifact folder (`CACHEDIR.TAG`, `pyvenv.cfg`,
   `project.assets.json`), not only a marker file beside it.
2. New rows: Python caches, Node tools' caches, .NET, PHP, Elixir, Haskell, CMake, Zig, Android's `.cxx`.
3. A folder tagged with `CACHEDIR.TAG` inside a stale project is claimed whatever its name.

## Non-goals

- `dist`, `.next` and any framework output: never offered (the user, 2026-11-19).
- User-written rules: no table rows from the settings.
- Game engines (Unity's `Library`, Unreal's `Intermediate`): Medium, need a check on a real project; stay in the idea.

## Design

- `artifacts.toml` gains an optional `inside = "<file name>"` per row; the module asks the walk for that file as a
  marker interest below the artifact folder (one name deep), so the check stays bounded.
- Rows (each beside its project's marker, Safe unless said):
  - Python: `.venv` and `venv` now also need `pyvenv.cfg` inside; `__pycache__`, `.pytest_cache`, `.mypy_cache`,
    `.ruff_cache`, `.tox`, `.nox` beside `pyproject.toml`, `setup.py` or `requirements.txt`;
  - Node tools: `.turbo`, `.parcel-cache`, `.angular/cache`, `.nx/cache` beside `package.json`;
  - .NET: `obj` with `project.assets.json` inside, `bin` beside a `*.csproj` / `*.fsproj` (Low: `bin` may hold a
    hand-copied file);
  - PHP: `vendor` beside `composer.json` and `composer.lock`;
  - Elixir: `_build`, `deps` beside `mix.exs`; Haskell: `dist-newstyle`, `.stack-work`; CMake: `cmake-build-*` with
    `CMakeCache.txt` inside; Zig: `.zig-cache`, `zig-out` beside `build.zig`; Android: `.cxx`.
  - Any folder with `CACHEDIR.TAG` inside, in a stale project: Safe, named "a cache folder its tool marked".
- The project's age rule is unchanged (the newest of its own files and its last commit).
- Case file `fixtures/sandboxes/stale-projects.toml` gains a project per ecosystem.

## Plans (after approval)

| #   | Plan          | What                                                                |
| --- | ------------- | ------------------------------------------------------------------- |
| 01  | Inside marker | `inside` in the table, the marker interest, the tests              |
| 02  | The rows      | every new row, fixtures, texts                                      |
| 03  | Docs and walk | the catalogue, test cases, the sandbox walk                         |

## Ideas this touches

[More kinds of project artifacts](../../ideas/more-project-kinds.md) (becomes this plan, game engines stay),
[stale project cleanup](../../ideas/stale-project-cleanup.md).

## Decisions

None yet.

## Agent's calls (to check)

1. **`CACHEDIR.TAG` is trusted only inside a stale project**, never as a free-standing claim anywhere on the disk.
2. **.NET `bin` is Low, `obj` Safe.**
3. **PHP `vendor` needs `composer.lock`** beside it, so a hand-made `vendor` folder is never claimed.
4. **Game engines wait**: their folders are big but rebuilding them takes long; they need a real project to check.

## Conclusions

Not written yet.
