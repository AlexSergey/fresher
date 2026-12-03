# More kinds of project artifacts

**Since:** 2026-11-23

**Plan:** [054](../plans/054-more-project-kinds/readme.md), built for 0.3.0 (awaiting the user's walk); what stays an
idea is below.

## What plan 054 built

The module `stale-projects` (plan [021](../plans/021-stale-projects/readme.md)) now also knows: a marker inside the
folder (`pyvenv.cfg` for a Python environment, `CMakeCache.txt` for a CMake build folder, `obj/project.assets.json` for
a .NET project), Python's `.pytest_cache`, `.mypy_cache`, `.ruff_cache`, `.tox` and `.nox`, .NET, PHP, Elixir,
Haskell, CMake and Zig, Android's `.cxx`, and any folder a tool tagged with a valid `CACHEDIR.TAG` inside a stale
project. The tool caches are a new Safe category. Each kind joined an existing category, with the kind named in the
finding's title.

## What stays an idea

1. **Caches of Node tools**: `.turbo`, `.parcel-cache`, `.angular/cache`, `.nx/cache`. The user's decision of
   2026-11-19 stands: framework output and the Node tools' caches are **never offered**, "not even later". A tagged
   folder of those names is never claimed either. Only an explicit new decision of the user changes it.
2. **Game engines**: Unity `Library` (beside `Assets` and `ProjectSettings`), Unreal `Intermediate` and
   `DerivedDataCache` (beside `Config` and `Content`). Often the biggest folders of all; Medium, because importing the
   assets again takes hours. Godot's `.godot` is left out: it also holds the editor's state and export credentials.
   They need a real project to check.
3. **Terraform**: `.terraform` beside `.terraform.lock.hcl`, Medium, because the providers are downloaded again.
4. **Markers by extension**: a `*.csproj` or `*.cabal` marker would add an extension check to every file of every
   scan; a .NET project is known by its `obj` instead, and a Haskell project with only its `*.cabal` is missed.
5. **`__pycache__`**: one tiny finding per package folder would flood the list.
6. **CMake build folders of other names**: only `build` and the four default profile folders are known.

Not taken, and why:

- **The user's own rules** ("delete folders named X"). This conflicts with "a module that cannot tell what a path is
  does not claim it". If it is ever wanted, it is a list of the user's folders to keep, not a list of folders to
  delete.
- **Machine-readable output, a programmatic API, search by pattern.** These fit a command-line tool, not this app.
