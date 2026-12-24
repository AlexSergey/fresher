# Poetry's download cache

**Danger level:** Low · **Rule:** none (the module's code, `modules/dev-caches`) · **Since:** unreleased

**Example:** `~/Library/Caches/pypoetry/artifacts`

## What it is

Copies of the Python packages Poetry downloaded or built, and what it read about them, kept to speed up later installs.
Made by Poetry, a Python package and project manager.

## Where it lives

Fresher checks only [Poetry's default cache folder](https://python-poetry.org/docs/configuration/#cache-dir) on macOS,
`~/Library/Caches/pypoetry`. It does not read environment variables (`POETRY_CACHE_DIR`) or configuration files. Two
folders inside it are offered, each as its own item:

| Folder      | What it holds                                        | Its sign                               |
| ----------- | ---------------------------------------------------- | -------------------------------------- |
| `cache`     | what Poetry read about packages, one folder a source | it holds `repositories`                |
| `artifacts` | the packages themselves                              | the folder above it also holds `cache` |

`artifacts` holds only folders named by a hash, so it has no name of its own to look for. When only `cache` was removed,
`artifacts` is offered again after Poetry's next run makes `cache` again.

The `pypoetry` folder itself is never offered. `virtualenvs`, where Poetry keeps your projects' virtual environments by
default, is never offered: your projects run from it, it is not a cache.

## What happens if you remove it

Nothing is lost: your projects and their virtual environments stay. The next install may take longer or fail offline.
Poetry downloads or builds packages again as needed.

## How the app decides

The module `dev-caches` (code with a data table, `modules/dev-caches/tools.toml`). For each folder, the first answer
that applies:

| # | Situation                                                                            | Result                                            |
| - | ------------------------------------------------------------------------------------ | ------------------------------------------------- |
| 1 | the found item is not a folder (a file, a link, a socket, a pipe)                    | not claimed                                       |
| 2 | the folder's sign is missing (above)                                                 | not claimed                                       |
| 3 | the folder could not be read in full                                                 | not claimed                                       |
| 4 | a socket, a pipe or a device inside                                                  | kept for good: a running program may be using it  |
| 5 | not yours, locked by the system, restricted or locked by you, or something inside is | kept for good: removing it needs an administrator |
| 6 | otherwise                                                                            | **offered**                                       |

A folder that is not claimed is not shown and nothing is said about it. Times are not read: a cache is offered whatever
its age. The folder goes to the Trash; the app never runs the tool's own command, and the tool makes its cache again
when it needs it. A cache the tool holds open when you confirm is skipped.
