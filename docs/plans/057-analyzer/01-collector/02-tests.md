# 057/01/02 — Tests and shellcheck

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** tools, scripts

## Files

`tools/analyzer/analyze.test.ts` (`node --test`), `tools/analyzer/fixtures/bin/` (fake `du`-free tools: `df`,
`diskutil`, `plutil`, `tmutil`, `sysctl`, `lsof`, `dscl`, `sw_vers`, `uname`, printing fixed outputs),
`tools/analyzer/fixtures/expected-report.txt`, `package.json` (`test:scripts` takes `tools/**/*.test.ts`),
`.lintstagedrc.cjs` (`*.sh` → `shellcheck`), `tsconfig.json` and `knip.json` (the `tools` folder).

## What

- The test builds a temporary tree (a big folder of many small files, one big file, small files under the threshold,
  an unreadable folder, a link out of the root that is not followed), sets `HOME`, `ANALYZE_*` to temporary paths
  and the fake tools, runs the script with a threshold in MB that fits the tree, and compares the report.
- Negative cases first: an unknown option fails with usage; a tool that fails leaves its `failed:` line and the rest of
  the report; an existing report name is not overwritten; nothing outside the output folder is written; a small file
  is never named; another account's name never appears.
- Positive: the many-small-files folder is kept with its count; the big file is kept; `~` and `account-1` replace the
  names; the sections are in order.

## Done when

`npm run test:scripts` passes; the pre-commit hook runs `shellcheck` on a staged `.sh`.
