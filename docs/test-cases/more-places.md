# More places of developer caches and Cursor

What only a person can see of plan 055's rows: the browsers Playwright and Puppeteer downloaded for tests, node-gyp's
Node headers and TypeScript's type downloads one finding per version, and Cursor's web-engine caches
emptied while Cursor is closed. The autotests hold the rows with fixture trees; these cases run them on sandboxes and on
the developer's Mac. MP-04 removes nothing.

## Setup

From the repository's root, the development build in sandbox mode, one sandbox at a time:

```sh
rm -rf sandbox/dev-caches && npm run dev:sandbox -- dev-caches                            # MP-01
npm run dev:sandbox -- dev-caches-unsigned                                                # MP-02
rm -rf sandbox/app-caches-browsers && npm run dev:sandbox -- app-caches-browsers          # MP-03
```

MP-04 needs the developer's Mac with Playwright, Puppeteer, node-gyp, TypeScript caches and runs with
`npm run dev` (a dry run: nothing is confirmed). Quit the window before starting the next one. Each sandbox's
`EXPECTED.md` is its checklist, negatives first.

## Cases

### MP-01 The new developer caches of a sandbox

`dev-caches`. Scan; walk `EXPECTED.md`, negatives first: no look-alike is offered (a version folder named `latest`, a
tool's folder without its sign). Offered, each at Low: Playwright's and Puppeteer's browsers in "Browsers for automated
tests", a node-gyp version titled "Node 24.15.0 headers" in "Headers for native packages", a TypeScript version titled
"TypeScript 6.0 types" in "Types for your editor". Select them, confirm: they go to the Trash. Put
them back from Cleanups: each is in its own place again.

### MP-02 Without the signs, nothing is offered

`dev-caches-unsigned`. Scan. Nothing of the new places is offered and nothing is left out.

### MP-03 Cursor's caches are emptied, its data stays

`app-caches-browsers`. Scan; negatives first: Cursor's own data (`Cookies`, `Local Storage`, `Session Storage`, `User`,
`Preferences`, `CachedData`) is not offered. Cursor's `GPUCache` is offered at Low, titled with the app and the folder.
Confirm to the Trash: the `GPUCache` folder is still there and empty; the rest of Cursor's folder is untouched.

### MP-04 The developer's Mac, a dry run

`npm run dev` (the real home), scan, Cursor closed. Offered, each at Low and checked against `du`: Playwright's browsers
(about 3.6 GB), Puppeteer's browsers (about 1 GB), six node-gyp versions, seven TypeScript versions.
Nothing under `~/.cache/prisma` or `~/.cache/gem` is offered. Cursor's leftover caches are not offered by app-caches on a Mac where Cursor is not installed: expected, not
a bug. Nothing is removed.
