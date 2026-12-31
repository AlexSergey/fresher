# Composer's download cache

**Danger level:** Low · **Rule:** none (the module's code, `modules/dev-caches`) · **Since:** unreleased

**Example:** `~/Library/Caches/composer`

## What it is

Copies of the PHP packages Composer downloaded, and what it read about them, kept to speed up later installs. Made by
Composer, a package manager for PHP.

## Where it lives

Fresher checks only [Composer's default cache folder](https://getcomposer.org/doc/06-config.md#cache-dir) on macOS,
`~/Library/Caches/composer`, offered whole. It does not read environment variables (`COMPOSER_CACHE_DIR`,
`COMPOSER_HOME`) or configuration files. It holds:

| Folder  | What it holds                                                               |
| ------- | --------------------------------------------------------------------------- |
| `files` | the archives of the packages                                                |
| `repo`  | what Composer read about packages, one folder a source                      |
| `vcs`   | clones of the repositories packages came from; missing when none did so     |

The tool's sign: the folder holds both `files` and `repo`. Without them the folder is not claimed.

`~/.composer`, with the programs you installed for every project, Composer's settings and your credentials, is never
offered. Old versions kept the cache there, in `~/.composer/cache`; it is not looked at. With its default settings, a
current version tries to move it to the place above when that folder is not there yet.

## What happens if you remove it

Nothing is lost. Your projects and the packages in them keep working. Composer downloads each package again when a
project installs it.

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
