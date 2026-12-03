# Old projects of more kinds

What only a person can see of the `stale-projects` module's new kinds (plan 054): the build output, packages and tool
caches of old .NET, PHP, Elixir, Haskell, CMake, Zig, Android and Python projects, the folders a tool tagged as its
cache, and what is never offered. The autotests hold the module, the core's finder and the screens with fixture
trees; these cases run them on a sandbox and on a real Mac.

## Setup

From the repository's root, the development build in sandbox mode, for SP-01 and SP-02:

```sh
rm -rf sandbox/stale-projects && npm run dev:sandbox -- stale-projects    # SP-01, SP-02
```

SP-03 and SP-04 need the developer's Mac and run with `npm run dev` (a dry run: nothing is confirmed). Quit the window
before starting the next one. The sandbox's `EXPECTED.md` is its checklist, negatives first.

## Cases

### SP-01 The new kinds in the sandbox

`stale-projects`. Scan; walk `EXPECTED.md`. Negatives are kept: a `.venv` without `pyvenv.cfg`, a CMake `build` without
`CMakeCache.txt` (also in a project that is Dart too), an old Node project's `.turbo`, `.parcel-cache`,
`.angular/cache`, `.nx/cache` and `.next/cache`, tagged or not, a tagged `dist`, an unsigned `CACHEDIR.TAG`, a `vendor`
beside `composer.json` alone and one without `autoload.php`, a `vendor` and a tagged `.cache` holding a git repository,
a .NET `bin` of a project never restored, and an active project's tool cache and tagged folder (left out as recent) are
not offered; an old project whose tagged `data` got a new file is kept, its `node_modules` left out as recent. Each
positive is offered at its level: `.pytest_cache`, `.zig-cache` and a tagged `.cache` at Safe under "Caches of old
projects" ("Safe to remove"); `obj` of a .NET project, `vendor` of a PHP project, `_build` of an Elixir project,
`dist-newstyle` of a Haskell project, `cmake-build-debug` of a CMake project and an Android module's `.cxx` at Low; the
`.venv` holding its `pyvenv.cfg` at Medium. The reasons name a date, and a tagged folder's names no command.

### SP-02 Confirm everything and put it back

`stale-projects`. Select everything; Review names Medium; confirm to the Trash: the folders are in the sandbox's Trash
and every folder never offered is still there. Put them back from Cleanups: byte for byte.

### SP-03 A real Mac, a dry run

`npm run dev` (the real home), scan the projects. The old projects of the new kinds on the Mac are offered in their
categories, a tagged folder at Safe, and nothing of an active project, no `.turbo`, no `dist`. Open one folder in
Finder: it is a cache or a build folder its project makes again. Nothing is confirmed.

### SP-04 A hand-made Python environment

On the developer's Mac, an old Python project with a folder named `venv` or `.venv` made by hand, without a
`pyvenv.cfg`: scan. The folder is not offered. An environment made by `python3 -m venv` in an old project is offered at
Medium.
