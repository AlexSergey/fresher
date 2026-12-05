# 055/03/01 — Cursor's row

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-03 · **Modules:** modules, testing, sandbox

The row `cursor` after `redis-insight` in `apps.toml`, with its comment (design 3). The table fixtures
`fixtures/homes/app-caches-tables-{not-claimed,kept,offered}.toml` gain Cursor's cases and the tests of
`modules/app-caches/tests/tables.rs` their identities and left-outs; the golden `app-caches-tables.json` is rewritten
and reviewed. `fixtures/sandboxes/app-caches-browsers.toml` gains the negative "Cursor's own data is never claimed" and
the positive "Cursor's cache is emptied"; its golden and `EXPECTED.md` from the autotest. Checks: `cargo nextest run
-p fresher-module-app-caches`, `npm run sandbox:test`, `taplo fmt` of the touched TOML files.

**Built** (`35940680`): as designed; Cursor's "not installed" negative is its own test, apart from the other rows' tests.
