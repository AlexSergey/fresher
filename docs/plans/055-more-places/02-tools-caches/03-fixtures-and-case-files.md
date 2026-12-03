# 055/02/03 — Fixtures and case files

**Status:** 🔨 built · **Version:** 0.3.0 · **Date:** 2026-12-03 · **Modules:** testing, sandbox

The fixture homes `fixtures/homes/dev-caches-{similar-names,unsigned,caches,kept}.toml` gain the new places (design
5), the tests of `modules/dev-caches/tests/fixtures.rs` their identities and left-outs, and the golden
`fixtures/golden/dev-caches.json` is rewritten (`UPDATE_GOLDEN=1`) and its diff reviewed. The case files
`fixtures/sandboxes/dev-caches.toml` and `dev-caches-unsigned.toml` gain their cases (negatives first; every path
apart from every other case file's), their header comments name the new places, and their goldens and `EXPECTED.md`
are written by the autotest. Checks: `cargo nextest run -p fresher-module-dev-caches`, `npm run sandbox:test`,
`taplo fmt` of the touched TOML files.

**Built** (`4e0a9c50`): as designed; the four category pages and their catalogue rows came with this commit, and the README's count (45 to 49 kinds) was regenerated.
