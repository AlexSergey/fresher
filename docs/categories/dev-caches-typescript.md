# Types for your editor

**Danger level:** Low · **Rule:** none (the module's code, `modules/dev-caches`) · **Since:** 0.3.0

**Example:** `~/Library/Caches/typescript/6.0`

## What it is

Type definitions that TypeScript's language service downloads so your editor can suggest code in JavaScript projects,
one folder per TypeScript version. Made by TypeScript's language service, which code editors run for JavaScript and
TypeScript.

## Where it lives

`~/Library/Caches/typescript/<version>`: one finding per version folder, titled by its version ("TypeScript 6.0 types").
Only the tool's default place is looked at: the app reads no environment variable and no config file.

The tool's sign: the folder's name is a version (digits and dots, as `6.0`) and it holds both `package.json` and
`node_modules`, the two parts the language service writes. Without it the folder is not claimed.

## What happens if you remove it

Nothing is lost. Your projects and their own packages stay. Yes, your editor downloads them again when you open a
JavaScript project.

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
its age. A folder that is no version (`latest`, `next`) is never offered. The folder goes to the Trash; the app never
runs the tool's own command. A cache the tool holds open when you confirm is skipped.