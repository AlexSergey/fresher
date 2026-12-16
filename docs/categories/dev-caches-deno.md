# Deno's caches

**Danger level:** Low · **Rule:** none (the module's code, `modules/dev-caches`) · **Since:** unreleased

**Example:** `~/Library/Caches/deno/remote`

## What it is

Copies of the modules and npm packages scripts import, and the code Deno compiled from them, kept to speed up later
runs. Made by Deno, a JavaScript and TypeScript runtime.

## Where it lives

Fresher checks only Deno's default folder on macOS, `~/Library/Caches/deno`. It does not read environment variables
(`DENO_DIR`) or configuration files. Three folders inside it are offered, each as its own item:

| Folder   | What it holds                             | Its sign                       |
| -------- | ----------------------------------------- | ------------------------------ |
| `remote` | modules downloaded from the web           | it holds `https`               |
| `npm`    | npm packages                              | it holds `registry.npmjs.org`  |
| `gen`    | the code Deno compiled from those modules | it holds `https`               |

The signs carry no version number, so they stay the same when Deno changes its format. A `gen` folder holding only the
code compiled from your own files (`gen/file`) is not offered.

The `deno` folder itself is never offered. `location_data`, where scripts keep their saved data (local storage and
key-value databases), is never offered: it is the user's data, not a cache. Deno's own files at the folder's root and
its `registries` folder are not offered either.

## What happens if you remove it

Nothing is lost: your scripts and their saved data stay. The next run may take longer or fail offline. Deno downloads
modules and packages again and compiles them when a script needs them.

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
