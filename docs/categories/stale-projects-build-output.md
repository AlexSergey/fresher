# Builds of old projects

**Danger level:** Low · **Rule:** none (the module's code, `modules/stale-projects`) · **Since:** 0.1.0

**Example:** `target` or `build` of a project you have not changed in a year

## What it is

What a project's build tool made and can make again, in projects you have not changed for a long time. Made by the project's build tool, when you built it.

## Where it lives

Beside a project's marker file: `target` (Rust, Maven), `build` and `.gradle` (Gradle), `.build` (Swift packages), `.dart_tool` and `build` (Dart), `.cxx` (an Android module's native build, Gradle); `obj` and `bin` (.NET); `_build` (Elixir, `mix.exs`); `dist-newstyle` and `.stack-work` (Haskell, `cabal.project` or `stack.yaml`); `build` and the four default profile folders `cmake-build-debug`, `-release`, `-relwithdebinfo` and `-minsizerel` (CMake, `CMakeLists.txt`), each only with its `CMakeCache.txt` inside; `zig-out` (Zig, `build.zig`). A .NET project is known by its `obj/project.assets.json`, which a restore or build writes: a `bin` beside a project file alone is not offered. Its `bin` is taken by name beside that `obj`, with no file of its own checked inside: a project that copies files of its own into `bin` (scripts, data) loses them with it, which is why it goes to the Trash. A Go project has none.

## What happens if you remove it

Your code stays; the next build makes them again, which takes a while. They come back with the next build.

## How the app decides

The module `stale-projects` (code with a data table, `modules/stale-projects/artifacts.toml`). It never runs git, cargo, npm or any tool and never follows a link. Projects in `~/Library`, the apps folders, an app bundle, a hidden folder of the home (`~/.cargo`, `~/.config`) and the home itself are not looked at. A project inside another (a monorepo) is decided with its outermost project, as one group named by the outermost: the group's last activity is the newest of its projects' own, so a commit in a nested repository keeps the whole group, and a project of it that could not be dated keeps the group from being offered. The last activity is the newest change time of the project's folders (its artifact folders and `.git` left out) and of its git branches' folder; it does not see a file edited in place, which changes no folder's time, and a project whose artifact was removed by hand looks active, because removing it changed the project's folder. A project that could not be read in full is left out, never offered, and so is an artifact that could not be read in full or dated. The time is asked last: a project that changed within the days of the setting `Offer projects unchanged for` (30 to 3650, 365 by default) is active and its artifacts are held back as recent, and so is an artifact of a stale project that itself changed within those days (a package installed into it last week). A held-back artifact is shown on Suggestions at High, in no total and in no plan of the whole category, and goes only when you tick it there; one whose time is in the future is only left out as recent. A project older than that is stale and its artifacts are **offered**, except one that is itself a project's folder, which is never claimed. The folders go to the Trash. A Rust `target` that is left out while caches inside it are offered is shown with its size less theirs; a held-back `target` is shown whole, since all of it goes when you tick it, its caches too. A held-back folder is bound by the newest change of anything in it, its files included, so the cleaner skips it only if something in it changed after the scan. A row may need a file inside its folder (`CMakeCache.txt`): without it the folder is not claimed. A folder that several of a project's kinds name is claimed only when the file each of them needs is inside it: a `build` of a project that is both Gradle (or Dart) and CMake is offered only with its `CMakeCache.txt`. A folder holding a `.git` anywhere inside (a tool's own repository in `bin/tool`) is never claimed. The Node tools' caches and framework output are never offered.
