# 054 — More kinds of project artifacts: the design

**Status:** 🔨 in progress (built; closes after the user's walk) · **Version:** 0.3.0 · **Date:** 2026-12-03 · **Modules:** core, modules, testing,
sandbox, e2e, app/ui, docs

## Intent

The idea [More kinds of project artifacts](../../ideas/more-project-kinds.md): the module `stale-projects` (plan
[021](../021-stale-projects/readme.md)) knows ten artifact folders of eight kinds of project. The stale projects of
.NET, PHP, Elixir, Haskell, CMake and Zig are offered nothing, and neither are the caches Python's test and lint tools
keep in a project. A folder is recognised only by its name beside the project's marker file.

The user approved the draft on 2026-12-03 with every agent's call taken as recommended ("work autonomously, take the
recommended decisions").

## Goals

1. A table row may require a file **inside** the artifact folder (`pyvenv.cfg`, `CMakeCache.txt`), not only the
   project's marker beside it.
2. New kinds and rows: Python's tool caches and test environments, .NET, PHP, Elixir, Haskell, CMake, Zig, and
   Android's `.cxx` for Gradle projects.
3. A folder a tool tagged as its cache (`CACHEDIR.TAG` with its signature) inside a stale project is offered whatever
   its name, at Safe.
4. The project's age rule is unchanged: the newest of its own folders' times and of its branches'.

## Non-goals

- `dist`, `.next`, `.nuxt`, `.turbo`, `.parcel-cache` and any framework output: never offered (the user, 2026-11-19,
  "not even later"). The Node tools' caches of the draft stay out (call 9).
- User-written rules: no table row from the settings.
- Game engines (Unity's `Library`, Unreal's `Intermediate`) and Terraform's `.terraform`: Medium, they need a real
  project to check; they stay in the idea (the draft's call 4).
- `__pycache__` (call 10), a `*.csproj` or `*.cabal` marker by extension (calls 6 and 12), a CMake build folder of any
  other name (call 7).

## What was found in the code

Read on `feat/054-more-project-kinds` (c55e2b15).

1. **The projects are the core's, not the module's.** `ProjectKind` (`crates/core/src/system/projects.rs`) lists each
   kind's marker files, artifact folder names and cache patterns. `ProjectFinder` (`crates/core/src/system/finder.rs`)
   adds the system's interests to the one shared walk (a `MarkerFile` per marker, a `FolderName` per artifact and cache
   name, all `Claim::Item`), keeps the roots, drops a project inside another's artifact folder or inside a
   `node_modules`, and after the walk asks `DiskWalk::subtrees` for each project's own folders (artifacts and `.git`
   skipped), its branches, its `.git`, each artifact and each cache. The engine and `run_module` both use it.
   `stale-projects`, `unused-toolchains` (it ignores pins inside artifact folders) and `ai-assistants` (project roots)
   read `cx.system().projects()`.
2. **The module's table must match the core.** `artifacts.toml` has one row per (kind, folder) of the core, checked
   when the module is built: a row the core does not list is refused, a core artifact without a row is refused. The
   module offers only a folder its own interests matched (`Gathered`), decides each group in `decide.rs` and names the
   command in the reason.
3. **"A file inside a folder" is already a pattern of the walk.** `Pattern::MarkerFile(name)` matches the folder whose
   own listing holds a regular file of that name: the walk looks each listed name up in one hash map
   (`Matcher::folder`), so another marker name costs no read and no new pass. A `MarkerFile("CACHEDIR.TAG")` interest
   also gets the tag's signature checked (`Match::marker`: the file's first bytes, read once per tag file). No module
   uses a free `CACHEDIR.TAG` marker today; `dev-caches` checks tags in its anchored places with `holding`.
4. **No name glob, and no extension pattern in use.** `FolderName` is an exact name; `Under(…, "*")` is anchored under a
   known folder. `Pattern::Extension` exists but no interest uses it, so the walk skips the extension check on every
   file (`Matcher::entry`, `!self.extensions.is_empty()`). The first extension interest would add that check to every
   file of every scan (rule 4).
5. **Danger lives in the category**, not in the row: `dependencies` and `build-output` are Low,
   `python-environments` Medium, `rust-build-cache` Low. A Safe row needs a Safe category.
6. **The reason names a command**: `stale-projects.reason.<category>` with `{date}` and `{command}`; a placeholder a
   text does not name is allowed (the contract checks only what a text names).
7. **The user's decision of 2026-11-19** names `.turbo` and `.parcel-cache` among the folders never offered, "not even
   later", and `framework_output_is_never_an_interest_a_row_or_a_core_artifact` holds it. The idea and the draft call
   them caches, not framework output; the decision is not revisited by a bulk approval (call 9).
8. **Fixtures name `.venv` without `pyvenv.cfg`**: the module's homes, the e2e flow home and the sandbox case file
   each have a `.venv/x`. Renaming that file to `pyvenv.cfg` keeps every size, so no golden report changes for it.

## The design

### 1. The core's kinds

`ProjectKind` gains six kinds, in this order after `Dart`: `DotNet`, `Php`, `Elixir`, `Haskell`, `CMake`, `Zig`.

| Kind      | Markers (beside the artifacts)                       | Artifacts                                                                                                   |
| --------- | ---------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `Gradle`  | as now                                               | `build`, `.gradle`, **`.cxx`**                                                                              |
| `Python`  | `pyproject.toml`, `setup.py`, **`requirements.txt`** | `.venv`, `venv`, **`.pytest_cache`, `.mypy_cache`, `.ruff_cache`, `.tox`, `.nox`**                          |
| `DotNet`  | none by name: its `obj` holds `project.assets.json`  | `obj`, `bin`                                                                                                |
| `Php`     | `composer.lock`                                      | `vendor`                                                                                                    |
| `Elixir`  | `mix.exs`                                            | `_build`, `deps`                                                                                            |
| `Haskell` | `cabal.project`, `stack.yaml`                        | `dist-newstyle`, `.stack-work`                                                                              |
| `CMake`   | `CMakeLists.txt`                                     | `build`, `cmake-build-debug`, `cmake-build-release`, `cmake-build-relwithdebinfo`, `cmake-build-minsizerel` |
| `Zig`     | `build.zig`                                          | `.zig-cache`, `zig-out`                                                                                     |

No new cache patterns: `caches()` stays Rust's.

- **A marker inside a folder** (`ProjectKind::inner_marker`): `DotNet` → `Some(("obj", "project.assets.json"))`,
  every other kind `None`. The finder adds a `MarkerFile("project.assets.json")` interest; a match whose folder is
  named `obj` makes its parent a root of kind `DotNet`. A .NET project is a project only once it was restored or built
  (`dotnet restore` writes `obj/project.assets.json`), so its `bin` is never claimed beside a project file alone
  (call 6).
- `every_kind_has_a_marker_that_names_it` becomes "every kind has a marker by name or inside": `DotNet` has none by
  name; no marker belongs to two kinds; no artifact is a marker.

### 2. Tagged folders in the core

`ProjectFinder` adds `MarkerFile("CACHEDIR.TAG")` (`Look::Tagged`) and keeps a matched folder only when its tag is
valid (`Match::marker == Some(MarkerCheck::Valid)`). `Project` gains

```rust
/// The folders inside its own folders that hold a valid `CACHEDIR.TAG`, by path: outermost only, none inside or
/// equal to an artifact folder of any project, none inside `.git` or `node_modules`, never the root itself.
pub tagged: Vec<Artifact>,
```

A tagged folder belongs to the deepest kept project root that holds it. It is dropped when it is the root, lies in or
is an artifact folder of any project (by name, as the nested rule: `artifact_paths` of every root), has a `.git` or
`node_modules` component below the root, or lies inside another tagged folder of the same project. Each is sized by
one more `SubtreeQuery` after the caches (`seen` reads them in order; `unseen` gives them partial empty sizes), and
each is skipped from the project's own folders and from the projects that hold it, like an artifact, so its own
writes do not keep the project active: its own last change still keeps it (`decide::artifact`, row 4).

Cargo's `target/` holds a tag and Python's `.pytest_cache` may: they are artifacts, so the row decides them, never
the tag. A tagged folder that holds a project root is not claimed (the module's `holds_a_project`, as for artifacts).

### 3. The table

`artifacts.toml` gains an optional `inside = "<file name>"` per row: the folder is claimed only when its own listing
holds that regular file. It is a single name (not empty, no `/`, not `.` or `..`, not `CACHEDIR.TAG`), refused
otherwise (`ArtifactsError::BadInside`). New kind names: `dotnet`, `php`, `elixir`, `haskell`, `cmake`, `zig`. A new
category name a row may give: `tool-caches`.

| Kind      | Folder                       | Category              | Inside           | Command                               |
| --------- | ---------------------------- | --------------------- | ---------------- | ------------------------------------- |
| `gradle`  | `.cxx`                       | `build-output`        |                  | `gradle build`                        |
| `python`  | `.venv`                      | `python-environments` | `pyvenv.cfg`     | `python3 -m venv .venv` (now)         |
| `python`  | `venv`                       | `python-environments` | `pyvenv.cfg`     | `python3 -m venv venv` (now)          |
| `python`  | `.pytest_cache`              | `tool-caches`         |                  | `pytest`                              |
| `python`  | `.mypy_cache`                | `tool-caches`         |                  | `mypy`                                |
| `python`  | `.ruff_cache`                | `tool-caches`         |                  | `ruff`                                |
| `python`  | `.tox`                       | `dependencies`        |                  | `tox`                                 |
| `python`  | `.nox`                       | `dependencies`        |                  | `nox`                                 |
| `dotnet`  | `obj`                        | `build-output`        |                  | `dotnet build`                        |
| `dotnet`  | `bin`                        | `build-output`        |                  | `dotnet build`                        |
| `php`     | `vendor`                     | `dependencies`        |                  | `composer install`                    |
| `elixir`  | `_build`                     | `build-output`        |                  | `mix compile`                         |
| `elixir`  | `deps`                       | `dependencies`        |                  | `mix deps.get`                        |
| `haskell` | `dist-newstyle`              | `build-output`        |                  | `cabal build`                         |
| `haskell` | `.stack-work`                | `build-output`        |                  | `stack build`                         |
| `cmake`   | `build`                      | `build-output`        | `CMakeCache.txt` | `cmake -B build`                      |
| `cmake`   | `cmake-build-debug`          | `build-output`        | `CMakeCache.txt` | `cmake -B cmake-build-debug`          |
| `cmake`   | `cmake-build-release`        | `build-output`        | `CMakeCache.txt` | `cmake -B cmake-build-release`        |
| `cmake`   | `cmake-build-relwithdebinfo` | `build-output`        | `CMakeCache.txt` | `cmake -B cmake-build-relwithdebinfo` |
| `cmake`   | `cmake-build-minsizerel`     | `build-output`        | `CMakeCache.txt` | `cmake -B cmake-build-minsizerel`     |
| `zig`     | `.zig-cache`                 | `tool-caches`         |                  | `zig`                                 |
| `zig`     | `zig-out`                    | `build-output`        |                  | `zig build`                           |

The table's header comment names the new field, the new kinds and category, and keeps "framework output is never a
row (the user's decision of 2026-11-19)". For a `tool-caches` row the command is the tool that reads the cache.

A folder that is an artifact of two kinds of one project takes the row of the first kind in `ProjectKind::ALL` order,
as today: a `build` of a Gradle and CMake project is Gradle's, offered without `CMakeCache.txt`.

### 4. The module

- **Interests**: as now, a `FolderName` per artifact and cache name of the core; then a `MarkerFile` per distinct
  `inside` name of the table (`CMakeCache.txt`, `pyvenv.cfg`), then `MarkerFile("CACHEDIR.TAG")`; all `Claim::Item`.
- **Gathered** keeps, for the scan, the folders matched by name, and for each folder the inside names its listing
  holds, and the folders holding a valid tag (a tag whose `marker` is not `Valid` adds nothing). A file, a link or
  an `Other` entry adds nothing, as now.
- **An artifact is matched** when the module matched its name and, for a row with `inside`, its listing holds that
  file. Unmatched is not claimed, as now (`decide::artifact` row 1).
- **A tagged folder** of a group's member is decided by `decide::artifact` with "matched" = the module saw its valid
  tag, the group's staleness and the scan: offered, left out `recent` or `unread`, in category `tool-caches`. It is
  not claimed when it holds a project root, or when its name is one of `dist`, `.next`, `.nuxt`, `.turbo`,
  `.parcel-cache` (the decision of 2026-11-19). A path already decided as an artifact is not decided again.
- **The report**: `Item.command` becomes `Option<&str>`; `None` (a tagged folder) takes the reason
  `stale-projects.reason.tagged`, which names only `{date}`.

### 5. The category

`stale-projects.tool-caches`, **Safe**, icon `Project`, fifth in `Category::ALL` (after `rust-build-cache`); `of_table`
accepts `tool-caches`. Its folders are caches a tool makes again on its next run, nothing else is lost.

### 6. Exact texts

`modules/stale-projects/locales/en.json`, new keys:

| Key                                     | Text                                                                                                                                                                 |
| --------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `stale-projects.tool-caches.name`       | `Caches of old projects`                                                                                                                                             |
| `stale-projects.tool-caches.line`       | `Tool caches of projects you have not touched`                                                                                                                       |
| `stale-projects.tool-caches.what`       | `Folders a project's tools keep only to run faster, such as .pytest_cache or a folder a tool marked as its cache, in projects you have not changed for a long time.` |
| `stale-projects.tool-caches.made-by`    | `The project's tools, such as pytest, mypy, Ruff or Zig, when they ran.`                                                                                             |
| `stale-projects.tool-caches.if-removed` | `Your code stays; the tool makes what it needs again the next time it runs.`                                                                                         |
| `stale-projects.tool-caches.comes-back` | `Yes, the next time the tool runs.`                                                                                                                                  |
| `stale-projects.reason.tool-caches`     | `Nothing in this project has changed since {date}. Only {command} reads this, to run faster, and makes it again when it needs it.`                                   |
| `stale-projects.reason.tagged`          | `Nothing in this project has changed since {date}. A tool marked this folder as a cache it can make again.`                                                          |

Changed keys:

| Key                                   | Text                                                                                                                                                         |
| ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `stale-projects.dependencies.what`    | `The packages a project's package manager installed, such as node_modules or vendor, in projects you have not changed for a long time.`                      |
| `stale-projects.dependencies.made-by` | `Your package manager, such as npm, Yarn, Composer or Mix, when it installed the project's packages.`                                                        |
| `stale-projects.build-output.what`    | `What a project's build tool made and can make again, such as its target, build or obj folder, in projects you have not changed for a long time.`            |
| `stale-projects.enabled.description`  | `Finds the installed packages, builds and tool caches of projects you have not changed for a long time, and Rust's build cache. Your code is never touched.` |

Every other text stays. Arguments: `date` = `TextArg::Date` (the group's last activity), `command` =
`TextArg::Text` (the row's). If `npm run check:texts` refuses a length, the sentence is shortened keeping its meaning.

### 7. Danger levels

| Category                             | Level  | Folders                                                                                                  |
| ------------------------------------ | ------ | -------------------------------------------------------------------------------------------------------- |
| `stale-projects.tool-caches` (new)   | Safe   | `.pytest_cache`, `.mypy_cache`, `.ruff_cache`, `.zig-cache`, a tagged folder                             |
| `stale-projects.dependencies`        | Low    | `node_modules`, `vendor`, `deps`, `.tox`, `.nox`                                                         |
| `stale-projects.build-output`        | Low    | as now, and `.cxx`, `obj`, `bin`, `_build`, `dist-newstyle`, `.stack-work`, the CMake folders, `zig-out` |
| `stale-projects.python-environments` | Medium | `.venv`, `venv`, now only with `pyvenv.cfg` inside                                                       |
| `stale-projects.rust-build-cache`    | Low    | as now                                                                                                   |

### 8. Tests

- **Core** (`projects.rs`, `finder_tests.rs`), negatives first: an `obj` holding `project.assets.json` inside
  `node_modules` makes no project; a `project.assets.json` in a folder not named `obj` makes none; a tag without its
  signature is not tagged; a tagged folder that is the root, an artifact, inside an artifact, inside `.git` or
  `node_modules`, or inside another tagged folder is not a project's tagged folder; a tagged folder inside a nested
  project is the nested project's only. Positives: the new kinds' markers and artifacts; a .NET project found by its
  `obj`, with `obj` and `bin`; a tagged folder at any depth with its sizes and last change; the project's own times
  skip it.
- **Module** (`table.rs`, `lib.rs`, `decide/tests.rs`, `tests.rs`), negatives first: an `inside` that is empty, a
  path, `.`, `..` or `CACHEDIR.TAG` is refused; a `.venv` without `pyvenv.cfg`, a CMake `build` without
  `CMakeCache.txt`, a tagged `dist` or `.turbo`, a tagged folder holding a project and an invalid tag are not
  claimed; a tagged folder of an active group is left out `recent`. Positives: the shipped table has a row for every
  core artifact (30 rows); the interests in order (names, then `CMakeCache.txt`, `pyvenv.cfg`, `CACHEDIR.TAG`); each
  new row offered in its category; a tagged folder offered at Safe with the `tagged` reason.
- **Fixtures**: `fixtures/homes/stale-projects-{not-claimed,kept,offered}.toml` gain the cases above, every `.venv/x`
  becomes `.venv/pyvenv.cfg`, the golden `stale-projects.json` is regenerated and its diff reviewed.
- **Sandbox** (`fixtures/sandboxes/stale-projects.toml`): negatives — a `.venv` without `pyvenv.cfg`; a CMake `build`
  without `CMakeCache.txt`; an old Node project's `.turbo`, `.parcel-cache`, `.angular/cache`, `.nx/cache`; a tagged
  `dist`; an unsigned `CACHEDIR.TAG`; a `vendor` beside `composer.json` alone; a .NET `bin` of a project never
  restored; an active project's tagged folder (left out `recent`). Positives, one each: `.pytest_cache` (Safe),
  `obj` of a .NET project, `vendor` of a PHP project, `_build` of an Elixir project, `dist-newstyle` of a Haskell
  project, `cmake-build-debug` of a CMake project, `.zig-cache` (Safe), an Android module's `.cxx`, a tagged `.cache`
  of a Node project (Safe). The existing `.venv` positive gets its `pyvenv.cfg`.
- **Core e2e** (`crates/e2e/tests/stale_projects.rs`): the flow home gains a stale project's `.pytest_cache` and a
  tagged folder; a test moves both to the Trash at Safe and puts them back; the golden flow report is regenerated.
- **UI**: the category's icon in `app/ui/src/test/category-icons.ts`; the stale-projects scan fixture gains one tool
  cache finding, and a flows test shows it under "Safe to remove".

### 9. Docs

`docs/categories/stale-projects-tool-caches.md` (new) and its row in `docs/categories/README.md`; the "Where it lives"
of `stale-projects-dependencies.md`, `-build-output.md`, `-python-environments.md`; `README.md`'s catalogue
(`npm run readme:generate`); `docs/architecture/modules.md` (the `stale-projects` paragraph: `inside`, tagged
folders, the .NET inner marker) and `docs/architecture/README.md` (the module's line); `docs/testing.md` (the case
file's list); `docs/test-cases/stale-projects.md` (new) and its rows; `docs/manual-testing.md` 1.8; `docs/changelog.md`
"Unreleased"; the ideas `more-project-kinds.md` and `stale-project-cleanup.md` and their rows.

## Open questions

None blocking: each was resolved by an agent's call below.

## Decisions

The user, 2026-12-03 (translated): "Work autonomously, take the recommended decisions." The draft is approved with
every agent's call as written (calls 1 to 4).

## Agent's calls (to check)

1. **`CACHEDIR.TAG` is trusted only inside a project, with its signature**, never as a free-standing claim anywhere on
   the disk (the draft's call 1). It is offered under the project's age rule, never by its own age.
2. **.NET `bin` is Low; `obj` is Low too**, not Safe (refines the draft's call 2): danger lives in the category, and
   `obj` is build output (call 8).
3. **PHP's `vendor` needs `composer.lock`** (the draft's call 3): `composer.lock` is the PHP kind's only marker
   (call 11).
4. **Game engines wait** (the draft's call 4), with Terraform.
5. **"Inside" is the walk's marker match**: `MarkerFile` matches the folder whose own listing holds the file, by one
   hash lookup of names the walk lists anyway; no read is added but each `CACHEDIR.TAG`'s first bytes.
6. **A .NET project is known by its `obj/project.assets.json`, not by a `*.csproj`**: the walk matches no extension
   today, and the first extension interest would add a check to every file of every scan. It is also surer: a project
   that was never restored has no `bin` worth offering, and `bin` is claimed only beside such an `obj`.
7. **CMake build folders by fixed names**: `build` and the four default profile folders `cmake-build-debug`,
   `-release`, `-relwithdebinfo`, `-minsizerel`, each with `CMakeCache.txt` inside. A folder name has no glob in the
   walk; a profile of another name is missed, never guessed.
8. **One new category, `tool-caches` (Safe)**, for the caches a tool reads only to run faster (`.pytest_cache`,
   `.mypy_cache`, `.ruff_cache`, `.zig-cache`, a tagged folder); every other new folder joins `dependencies` or
   `build-output` (Low), the kind named by the folder in the title. Answers the idea's first open question.
9. **The Node tools' caches are not added**: the user's decision of 2026-11-19 names `.turbo` and `.parcel-cache` as
   never offered, "not even later", and a bulk approval of a draft does not revisit a decision. `.angular/cache` and
   `.nx/cache` are framework tools' caches, left out with them. A tagged folder of one of those names is never
   claimed either. The user may decide otherwise explicitly; the idea keeps the question.
10. **`__pycache__` is not a row**: it sits in every package folder at any depth, a few kilobytes each; one finding per
    folder would flood the list for little space.
11. **PHP's marker is `composer.lock`**: a `vendor` is claimed only beside it, with no sibling check; a project with a
    `composer.json` alone is not a PHP project here.
12. **Python gains `requirements.txt` as a marker; Haskell's markers are `cabal.project` and `stack.yaml`**: a
    single-package Haskell project with only its `*.cabal` is missed (call 6).
13. **Tagged folders are found by the core's finder**, at any depth in the project's own folders, outermost only, never
    the root, an artifact or inside one, `.git` or `node_modules`; they are skipped from the project's own times like
    artifacts and sized by the walk. The module claims one only when its own interest saw the valid tag.
14. **A tagged folder's reason names no command** (`stale-projects.reason.tagged`): the tool is not known.
15. **The `inside` file is checked by the module, not the core**: the core keeps finding artifacts by name, so a
    `.venv` without `pyvenv.cfg` is still skipped from the project's times and still holds nested projects out; only
    the offer needs the file.
16. **Python environments now need `pyvenv.cfg`**: one made otherwise (a hand-made `venv` folder) is no longer offered,
    narrower than 0.2.0.
17. **Side effects of more artifact names, accepted**: `unused-toolchains` ignores a pin inside the new artifact
    folders (a vendored package's pin), the projects' own times skip them, and a project inside one (an Elixir
    dependency in `deps`, a PHP package in `vendor`) is dropped as nested, as one in `node_modules` is.
18. **No scan bench is due**: the new names are hash lookups the walk does anyway; the new matches are folders named
    `bin`, `obj`, `deps`, `vendor` and the like (a few thousand at most on a developer's home), and the new reads are
    one small read per `CACHEDIR.TAG` file in the scanned roots.
19. **The commands shown**: a tool cache names the tool that reads it (`pytest`, `mypy`, `ruff`, `zig`); a CMake folder
    `cmake -B <folder>`, which configures it again before a build.
20. **A tagged folder counts only by its name** (2026-12-03, the final review; when in doubt, keep): a `CACHEDIR.TAG`
    folder is a project's tagged folder only when its name starts with `.` or holds `cache` in any ASCII case. The
    core's finder drops any other (`data`), so it is neither offered nor left out of the project's last activity: a
    file added to it keeps the project active.
21. **Framework output on the whole path** (2026-12-03): a tagged folder is not claimed when any folder between the
    project and it is framework output; `.angular` and `.nx` join `dist`, `.next`, `.nuxt`, `.turbo` and
    `.parcel-cache` in the module's list (a list of folders never claimed, not interests or rows: safety rule 1
    stands), so a tagged `.angular/cache`, `.nx/cache` or `.next/cache` is never offered.
22. **A folder holding a `.git` is never claimed** (2026-12-03): an artifact of any row, a Rust cache or a tagged
    folder with a `.git` entry anywhere inside (a tool's repository in `bin/tool`, a package cloned into `vendor`) is
    not claimed; no left-out reason fits, so nothing is said. The module learns the `.git` entries from two more item
    interests, `FolderName(".git")` (any entry but a file) and `MarkerFile(".git")` (a worktree's or a submodule's
    file): hash lookups of names the walk lists anyway, no read of its own.
23. **PHP's `vendor` needs `autoload.php`** (2026-12-03): the row has `inside = "autoload.php"`, which Composer
    writes on every install; a `vendor` beside `composer.lock` without it is not claimed. .NET's `bin` has no such
    file; its weakness (a project that copies its own files into `bin`) is said in the category's page.
24. **Mixed kinds need every row's file** (2026-12-03): when several of a project's kinds have a row for the same
    folder name, the folder is claimed only when every such row's `inside` file is in it; the first row in
    `ProjectKind::ALL` order still gives the category and the command. A `build` of a project that is both Dart (or
    Gradle) and CMake is offered only with its `CMakeCache.txt`.

## Conclusions

Not written yet.
