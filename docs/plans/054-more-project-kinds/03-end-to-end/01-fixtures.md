# 054/03/01 — The module's fixtures

**Status:** 🔨 built, closes after the user's walk · **Version:** 0.3.0 · **Date:** 2026-12-03 · **Modules:** testing, modules

`fixtures/homes/stale-projects-not-claimed.toml`: a `.venv` without `pyvenv.cfg`, a CMake `build` without
`CMakeCache.txt`, the Node tools' caches, a tagged `dist`, an unsigned tag, a `vendor` beside `composer.json` alone,
a .NET `bin` beside `App.csproj` with no restored `obj`. `…-kept.toml`: an active project's tool cache and tagged
folder (`recent`). `…-offered.toml`: one stale project per new kind with its folders (the `.pytest_cache` and the
tagged `.cache` came with 02/01 and 02/03). The golden `fixtures/golden/stale-projects.json` is regenerated
(`UPDATE_GOLDEN=1`) and its diff reviewed; `modules/stale-projects/tests/fixtures.rs` counts the new categories and
reasons. Checks: `cargo nextest run -p fresher-module-stale-projects`.

## As built

Commit `9cf06ae1`.

- As designed; the golden `fixtures/golden/stale-projects.json` was regenerated and its diff reviewed.

- Final review (2026-12-03, calls 20 to 24): the not-claimed home gains tagged `.angular/cache`, `.nx/cache` and `.next/cache`, a `vendor` without `autoload.php`, a `vendor` and a tagged `.cache` holding a git repository and a CMake and Dart `build` without `CMakeCache.txt`; the kept home `lab`, whose tagged `data` got a file 3 days ago; the offered home `php-old/vendor/autoload.php` and `dotnet-repo`, whose `bin` holds a repository. The golden diff: `lab`'s `node_modules` left out as recent, `dotnet-repo/obj` offered, `php-old/vendor` 512 bytes larger.
