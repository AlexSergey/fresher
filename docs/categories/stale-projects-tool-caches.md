# Caches of old projects

**Danger level:** Safe · **Rule:** none (the module's code, `modules/stale-projects`) · **Since:** 0.3.0

**Example:** `.pytest_cache` of a project you have not changed in a year

## What it is

Folders a project's tools keep only to run faster, such as `.pytest_cache` or a folder a tool marked as its cache, in
projects you have not changed for a long time. Made by the project's tools, such as pytest, mypy, Ruff or Zig, when
they ran.

## Where it lives

Beside a Python project's marker: `.pytest_cache`, `.mypy_cache`, `.ruff_cache`; beside `build.zig`: `.zig-cache`; and
any folder inside a project's own folders that holds a valid `CACHEDIR.TAG` and is named like a cache: hidden (`.gen`)
or with "cache" in its name, in any case (the outermost one; never the project's root, an artifact folder, or anything
inside `.git` or `node_modules`). A tagged folder of another name (`data`) is the user's: it is not offered, and what
changes in it counts in the project's last activity.

## What happens if you remove it

Your code stays; the tool makes what it needs again the next time it runs.

## How the app decides

The module `stale-projects`, by the project's age as for the other categories: a project is stale when nothing in it
changed for a long time; a folder of an active project is held back on Suggestions at High, as an artifact is, and goes
only when you tick it there. A folder is offered only when the module matched it by name beside the project's marker, or
by a `CACHEDIR.TAG` with its signature inside the project. A tagged folder named like a cache is left out of the
project's last activity, as an artifact folder is. A tagged folder that holds a project or a `.git` anywhere inside, or
that is or lies inside framework output (`dist`, `.next`, `.nuxt`, `.turbo`, `.parcel-cache`, `.angular`, `.nx`:
`.angular/cache` and `.nx/cache` too), is never offered. Its reason names no command. Anything else is not claimed.
Nothing is run and links are not followed. The folders go to the Trash.
