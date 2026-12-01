# 057/03/01 — The docs

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** docs

## Files

`CLAUDE.md` (the repository map: `tools/`), `docs/restrictions/repository.md` (what `tools/` may hold: tools for the
developers, never shipped in the app), `docs/restrictions/privacy.md` (what the report holds; it never leaves the Mac
by the script), `docs/quality.md` (`shellcheck`), `docs/testing.md` (the script's tests), `docs/dependencies.md`
(`shellcheck` 0.11.0, GPL-3.0, a tool, not linked), `docs/architecture/README.md` (one line: the analyzer is outside
the app), `tools/analyzer/README.md` is not written: the script's `--help` and this plan say how to run it (every
document lives under `docs/`).

## Done when

The docs say what `tools/` is and the hooks' docs name `shellcheck`.
