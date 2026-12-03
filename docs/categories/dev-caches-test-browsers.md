# Browsers for automated tests

**Danger level:** Low · **Rule:** none (the module's code, `modules/dev-caches`) · **Since:** 0.3.0

**Example:** `~/Library/Caches/ms-playwright`, `~/.cache/puppeteer`

## What it is

Copies of Chromium, Firefox and WebKit that Playwright and Puppeteer downloaded to run web tests, often several versions
of each. Made by Playwright and Puppeteer, tools that drive a browser in automated tests.

## Where it lives

Two places, one finding each: `~/Library/Caches/ms-playwright` (Playwright's browsers, every version in one folder) and
`~/.cache/puppeteer` (Puppeteer's). Only the tools' default places are looked at: the app reads no environment variable
and no config file. Browsers that `PLAYWRIGHT_BROWSERS_PATH` or `PUPPETEER_CACHE_DIR` move elsewhere are not found.

The tools' signs: Playwright's folder holds `.links`, the folder it writes beside the browsers; Puppeteer's holds
`chrome`, the folder of its downloads. Without it the folder is not claimed.

## What happens if you remove it

Nothing of yours is lost. Your tests cannot start a browser until you install it again. Yes, with one command and a
download: `npx playwright install`, or `npx puppeteer browsers install`.

## How the app decides

The module `dev-caches` (code with a data table, `modules/dev-caches/tools.toml`). For each folder, the first answer
that applies:

| # | Situation                                                                            | Result                                            |
| - | ------------------------------------------------------------------------------------ | ------------------------------------------------- |
| 1 | the found item is not a folder (a file, a link, a socket, a pipe)                    | not claimed                                       |
| 2 | the tool's sign is missing (above)                                                   | not claimed                                       |
| 3 | the folder could not be read in full                                                 | not claimed                                       |
| 4 | a socket, a pipe or a device inside                                                  | kept for good: a running program may be using it  |
| 5 | not yours, locked by the system, restricted or locked by you, or something inside is | kept for good: removing it needs an administrator |
| 6 | otherwise                                                                            | **offered**                                       |

A folder that is not claimed is not shown and nothing is said about it. Times are not read: a cache is offered whatever
its age. A folder with another name in `~/Library/Caches` or `~/.cache` (`ms-playwright-old`, `puppeteer-old`, Prisma's
engines) is never offered. The folder goes to the Trash; the app never runs the tool's own command. A cache the tool
holds open when you confirm is skipped.