# 057/01 — The collector

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** tools, scripts

`tools/analyzer/analyze.sh` as the design says, tested on a fixture tree with fake system tools.

| #   | Step                                        | Status      | What                                                          |
| --- | ------------------------------------------- | ----------- | ------------------------------------------------------------- |
| 01  | [The script](./01-script.md)                | ✔️ done  | the sections, the walk and its fold, privacy, the output file  |
| 02  | [Tests and shellcheck](./02-tests.md)       | ✔️ done  | fixture tree, fake tools, expected report; `shellcheck` in hooks |

## Conclusions

Built as designed. After the tester's run the snapshots are read from the walked volume, not `/` (the global plan's [conclusions](../readme.md#conclusions)).
