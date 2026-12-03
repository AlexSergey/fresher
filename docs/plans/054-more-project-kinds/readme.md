# 054 — More kinds of project artifacts

**Status:** 🔨 in progress (built and merged; closes after the user's walk) · **Version:** 0.3.0 · **Date:**
2026-12-03 · **Modules:** core, modules, testing, sandbox, e2e, app/ui, docs

Drafted on 2026-11-30 as one file; approved by the user on 2026-12-03 with every agent's call of the draft. Designed
on 2026-12-03 from a read of the code on `feat/054-more-project-kinds` (c55e2b15). The design, its decisions and the
agent's calls: [`00-design.md`](./00-design.md).

## Intent

The idea [More kinds of project artifacts](../../ideas/more-project-kinds.md). `modules/stale-projects/artifacts.toml`
knows ten folders; the stale projects of .NET, PHP, Elixir, Haskell, CMake and Zig, and Python's tool caches, are
offered nothing.

## Goal

The core knows six more kinds of project (.NET, PHP, Elixir, Haskell, CMake, Zig) and more artifacts of Python and
Gradle; a row of the module's table may require a file inside its folder (`pyvenv.cfg`, `CMakeCache.txt`); a folder a
tool tagged with a valid `CACHEDIR.TAG` inside a stale project is offered whatever its name. A new category, "Caches
of old projects" (Safe), holds the caches a tool reads only to run faster. The project's age rule is unchanged;
framework output, `.turbo` and `.parcel-cache` stay never offered.

Branch `feat/054-more-project-kinds`, squash-merged into `main` once, when plan 03 is done
([`../../workflow.md`](../../workflow.md)).

## Plans

| #   | Plan                                                 | Status        | Depends on | What                                                                                     |
| --- | ---------------------------------------------------- | ------------- | ---------- | ---------------------------------------------------------------------------------------- |
| 01  | [The table and the category](./01-table/readme.md)   | 🔨 built, closes after the user's walk | —          | the `tool-caches` category and its texts, `inside` in the table, `pyvenv.cfg`            |
| 02  | [The kinds and tagged folders](./02-kinds/readme.md) | 🔨 built, closes after the user's walk | 01         | the six kinds and the new rows, the .NET inner marker, tagged folders in core and module |
| 03  | [End to end and docs](./03-end-to-end/readme.md)     | 🔨 built, closes after the user's walk | 02         | the module's fixtures, the sandbox, the core e2e, the UI's path, the catalogue and docs  |

01, then 02, then 03.

## Finish

The affected tests (core, the module, testing, engine, unused-toolchains, sandbox, e2e, app, UI), `npm run
check:texts`, `npm run check:readme`, `npm run pre-push`; `npm run dev:sandbox -- stale-projects`, walking its
`EXPECTED.md`; `npm run dev` on the developer's Mac (a dry run): the new kinds' folders of old projects offered, a
tagged folder at Safe, nothing of an active project.

## Ideas this touches

[More kinds of project artifacts](../../ideas/more-project-kinds.md) (becomes this plan; game engines, Terraform and
the Node tools' caches stay), [stale project cleanup](../../ideas/stale-project-cleanup.md).

## Decisions

The user, 2026-12-03 (translated): "Work autonomously, take the recommended decisions." The draft is approved with
every agent's call as written (calls 1 to 4 below).

## Agent's calls (to check)

The full list with the reasons: [`00-design.md`](./00-design.md), "Agent's calls". In short:

1. **`CACHEDIR.TAG` is trusted only inside a project**, with its signature, never as a free-standing claim.
2. **.NET `bin` is Low, and `obj` Low too** (refines the draft's "obj Safe": danger lives in the category).
3. **PHP `vendor` needs `composer.lock`**, the PHP kind's marker.
4. **Game engines wait**, with Terraform.
5. "Inside" is the walk's existing marker match: no read added but the tags' signatures.
6. A .NET project is known by `obj/project.assets.json`, not by a `*.csproj` (no extension match on every file).
7. CMake build folders by fixed names (`build`, the four default `cmake-build-*` profiles), with `CMakeCache.txt`.
8. One new category, `tool-caches` (Safe); the other new folders join `dependencies` and `build-output` (Low).
9. **The Node tools' caches are not added**: the user's decision of 2026-11-19 names `.turbo` and `.parcel-cache`
   as never offered, "not even later". To confirm or overrule.
10. `__pycache__` is not a row (one tiny finding per package folder).
11. PHP's marker is `composer.lock`.
12. Python gains `requirements.txt`; Haskell's markers are `cabal.project` and `stack.yaml`.
13. Tagged folders are found by the core, at any depth in the project, outermost, never in an artifact.
14. A tagged folder's reason names no command.
15. The `inside` file is checked by the module; the core still finds artifacts by name.
16. Python environments now need `pyvenv.cfg` (narrower than 0.2.0).
17. More artifact names: pins inside them are ignored by `unused-toolchains`; projects inside them are dropped.
18. No scan bench is due.
19. The commands shown: a tool cache names its tool; a CMake folder `cmake -B <folder>`.

## Conclusions

**Built on 2026-12-03, autonomously with subagents, in parallel with plan 055; merged before the user's walk (the
user's word).** Ten tasks, a review of the core tasks, a whole-branch review and one fix wave; the pre-push checks
pass.

**Waiting on the user:** the walk of SP-01 to SP-04 (`docs/test-cases/stale-projects.md`; the sandbox
`stale-projects`), and one scan on the developer's Mac to see that the new item interests (`bin`, `deps`, `vendor`,
`obj`, `.git`) do not slow the scan. Then the plan is closed here.

**Learned so far:**

- The reviews found two ways a folder that is not regenerable could be offered: a `CACHEDIR.TAG` written by hand on a
  data folder, and a hand-made folder inside a common artifact name. The rules that close them keep more, never less:
  a tagged folder counts only by a hidden or "cache" name, never under framework output, and no artifact or tagged
  folder holding a `.git` is offered (calls 20 to 24).
