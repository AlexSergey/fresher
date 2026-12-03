# 054/03/02 — The case file

**Status:** 🔨 built, closes after the user's walk · **Version:** 0.3.0 · **Date:** 2026-12-03 · **Modules:** sandbox, testing

`fixtures/sandboxes/stale-projects.toml`: the negatives and positives of the design, section 8, in the file's shape
(every folder dated, a project per case under `home/Code/<case>`, negatives first); `fill = "cachedir-tag"` for a
valid tag, `fill = "data"` for an unsigned one. The golden `fixtures/golden/sandbox-stale-projects.json` and
`EXPECTED.md` as the autotest writes them. Checks: `npm run sandbox:test`, `taplo fmt`.

## As built

Commit `36c7ea37`.

- As designed; the golden `fixtures/golden/sandbox-stale-projects.json` follows the autotest.

- Final review (2026-12-03, calls 20 to 24): four negative cases (a tagged `data` keeps its project, a `vendor` without `autoload.php`, a `vendor` and a tagged `.cache` holding a repository, a CMake and Dart `build` without `CMakeCache.txt`), the Node tools' case tagged, `old-php/vendor/autoload.php`; the golden follows (new tree entries, one more left-out `node_modules`, `old-php/vendor` 4096 bytes larger, the totals).
