# Bun's download cache

**Danger level:** Low · **Rule:** none (the module's code, `modules/dev-caches`) · **Since:** unreleased

**Example:** `~/.bun/install/cache`

## What it is

Copies of the packages Bun downloaded, so the next install needs no download. Made by Bun, a JavaScript runtime and
package manager.

## Where it lives

Fresher checks only [Bun's default cache folder](https://bun.com/docs/pm/global-cache), `~/.bun/install/cache`, offered
whole. It does not read environment variables (`BUN_INSTALL`, `BUN_INSTALL_CACHE_DIR`) or configuration files
(`bunfig.toml`).

The names inside the cache are the packages' own, so it has no name of its own to look for. The tool's sign is above
it: `~/.bun` also holds `bin`, where Bun's installer puts the `bun` program and Bun puts the launchers of the packages
installed for every project. Without it the folder is not claimed: a Bun installed another way (Homebrew, npm) that
never installed a package for every project has no `bin`, and its cache is not found.

The `.bun` folder itself is never offered. `bin`, with the `bun` program, and `install/global`, the packages you
installed for every project, are never offered.

## What happens if you remove it

Nothing is lost. On macOS Bun puts a copy of each package into the project, so your projects and the packages in them
keep working. Bun downloads each package again when a project installs it.

Two settings, both off unless you turn them on, make a project use the cache itself instead of a copy: Bun's
[global store](https://bun.com/docs/pm/global-store) (`globalStore`, kept in the cache's `links` folder) and the
`symlink` backend. Such a project does not find its packages until you run `bun install` in it again.

## How the app decides

The module `dev-caches` (code with a data table, `modules/dev-caches/tools.toml`). For the folder, the first answer that
applies:

| # | Situation                                                                            | Result                                            |
| - | ------------------------------------------------------------------------------------ | ------------------------------------------------- |
| 1 | the found item is not a folder (a file, a link, a socket, a pipe)                    | not claimed                                       |
| 2 | the tool's sign is missing (above)                                                   | not claimed                                       |
| 3 | the folder could not be read in full                                                 | not claimed                                       |
| 4 | a socket, a pipe or a device inside                                                  | kept for good: a running program may be using it  |
| 5 | not yours, locked by the system, restricted or locked by you, or something inside is | kept for good: removing it needs an administrator |
| 6 | otherwise                                                                            | **offered**                                       |

A folder that is not claimed is not shown and nothing is said about it. Times are not read: a cache is offered whatever
its age. The folder goes to the Trash; the app never runs the tool's own command, and the tool makes its cache again
when it needs it. A cache the tool holds open when you confirm is skipped.
