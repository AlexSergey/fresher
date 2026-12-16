# uv's package cache

**Danger level:** Low · **Rule:** none (the module's code, `modules/dev-caches`) · **Since:** unreleased

**Example:** `~/.cache/uv`

## What it is

Copies of Python packages and build files that uv keeps to speed up later installs.

## Where it lives

Fresher checks only [uv's default cache location](https://docs.astral.sh/uv/reference/storage/#cache-directory)
on macOS, `~/.cache/uv`. It does not read environment variables or configuration files.

A valid `CACHEDIR.TAG` and uv's `.gitignore` must both be present. The folders inside carry uv's format version
(`sdists-v11`) and change with it, so they are not used as the sign.

## What happens if you remove it

uv downloads or builds packages again as needed. The next install may take longer or fail offline.

## How the app decides

The module `dev-caches` (code with a data table, `modules/dev-caches/tools.toml`). For the folder, the first answer that
applies:

| # | Situation                                                                            | Result                                       |
| - | ------------------------------------------------------------------------------------ | -------------------------------------------- |
| 1 | the found item is not a folder (a file, a link, a socket, a pipe)                    | not claimed                                  |
| 2 | the tool's sign is missing (above)                                                   | not claimed                                  |
| 3 | the folder could not be read in full                                                 | not claimed                                  |
| 4 | a socket, a pipe or a device inside                                                  | kept for good: a running program may be using it  |
| 5 | not yours, locked by the system, restricted or locked by you, or something inside is | kept for good: removing it needs an administrator |
| 6 | otherwise                                                                            | **offered**                                  |

A folder that is not claimed is not shown and nothing is said about it. Times are not read: a cache is offered whatever
its age. Installed packages and virtual environments are never offered. The folder goes to the Trash; the app never runs
the tool's own command, and the tool makes its cache again when it needs it. A cache the tool holds open when you
confirm is skipped.
