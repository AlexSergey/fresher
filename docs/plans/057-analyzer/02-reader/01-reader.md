# 057/02/01 — The reader

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** tools, scripts

## Files

`tools/analyzer/read.ts`, `tools/analyzer/read.test.ts`, `tools/analyzer/known-places.txt`, `package.json`
(`analysis:read`: `node tools/analyzer/read.ts`).

## What

- Parses the report's sections (design, "The report format"); an unknown section is kept and listed, never fatal; a
  report without `df` or `tree` is refused with what is missing.
- Prints, in plain text: the reconciliation (used, walked, then snapshots, held deleted files, unreadable by reason,
  other accounts, unexplained); the 20 biggest places with *Fresher knows* / *unknown* and each folder's "smaller
  things" part; the 10 folders with the most files; held deleted files; snapshots; accounts; whether Full Disk Access
  was on.
- `known-places.txt`: one glob per line (`~/Library/Caches/*`, `~/Library/Developer/Xcode/DerivedData`, `**/node_modules`,
  …) with a comment naming the module; built from `docs/categories/` and `modules/*` by hand.
- Types are explicit, `type` over `interface`, readonly, no `any`; tests negative first, on the fixture report of
  01/02.

## Done when

`npm run test:scripts` passes; `npm run analysis:read -- tools/analyzer/fixtures/expected-report.txt` prints the
summary.
