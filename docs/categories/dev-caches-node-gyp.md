# Headers for native packages

**Danger level:** Low · **Rule:** none (the module's code, `modules/dev-caches`) · **Since:** 0.3.0

**Example:** `~/Library/Caches/node-gyp/24.15.0`

## What it is

Node.js header files that node-gyp downloads to compile packages with native code, one folder per Node version. Made by
node-gyp, the tool npm runs to build packages with native code.

## Where it lives

`~/Library/Caches/node-gyp/<version>`: one finding per version folder, titled by its version ("Node 24.15.0 headers").
Only the tool's default place is looked at: the app reads no environment variable and no config file. A cache that
`npm_config_devdir` moves elsewhere is not found.

The tool's sign: the folder's name is a version (digits and dots, as `24.15.0`) and it holds both `installVersion` and
`include`, the two parts node-gyp writes. Without it the folder is not claimed.

## What happens if you remove it

Nothing is lost. Packages already built keep working. Yes, node-gyp downloads them again the next time it builds a
package for that Node version.

## How the app decides

The module `dev-caches` (code with a data table, `modules/dev-caches/tools.toml`). For the version folder, the first
answer that applies:

| # | Situation                                                                            | Result                                            |
| - | ------------------------------------------------------------------------------------ | ------------------------------------------------- |
| 1 | the found item is not a folder (a file, a link, a socket, a pipe)                    | not claimed                                       |
| 2 | the folder's name is not a version (`24.15.0`, `5.4`)                                | not claimed                                       |
| 3 | the tool's sign is missing (above)                                                   | not claimed                                       |
| 4 | the folder could not be read in full                                                 | not claimed                                       |
| 5 | a socket, a pipe or a device inside                                                  | kept for good: a running program may be using it  |
| 6 | not yours, locked by the system, restricted or locked by you, or something inside is | kept for good: removing it needs an administrator |
| 7 | otherwise                                                                            | **offered**                                       |

A folder that is not claimed is not shown and nothing is said about it. Times are not read: a cache is offered whatever
its age. A folder named like a Node fork (`iojs-1.0.0`) is not a version and is never offered. The folder goes to the
Trash; the app never runs the tool's own command. A cache the tool holds open when you confirm is skipped.