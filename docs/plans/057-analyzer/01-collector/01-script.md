# 057/01/01 — The script

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** tools

## Files

`tools/analyzer/analyze.sh` (executable, `#!/bin/bash`, Bash 3.2, `set -euo pipefail`).

## What

- Options: `--threshold-mb <n>`, `--help`. Environment, for tests only: `ANALYZE_BIN` (folder of the system tools,
  default: each tool's own system folder), `ANALYZE_ROOT` (default `/System/Volumes/Data`), `ANALYZE_OUT` (default
  `$HOME/Downloads`), `ANALYZE_NOW` (`YYYYMMDD-HHMMSS`, default the clock).
- Prints first what the report holds and where it goes; a line per section while it runs (to stderr); at the end the
  report's path and "read it before sending it".
- Sections in the order of the design's table; a tool that fails writes `failed: <tool> <exit code>` in its section
  and the script goes on.
- The walk: `du -x -k -a <root> 2>errors`; `awk` computes the threshold (from the `df` row of the root, or the walk's
  total when none), keeps folders and files at or above it with sizes, and counts the items (files, links, empty folders) under every kept folder
  (one pass, folders' counts summed from their children). Rows: `kind \t kb \t items \t path`.
- `unreadable`: the walk's "Permission denied" / "Operation not permitted" paths, folded to the highest ones, with
  the reason word.
- Paths: `$HOME` prefix becomes `~`; `/Users/<other>` becomes `/Users/account-N` (N by the accounts section's order),
  in every section.
- Output: `fresher-analysis-<now>.txt` in the output folder; written to a temporary name there, then renamed; never
  over an existing file (`-2`, `-3` suffix).

## Done when

`shellcheck tools/analyzer/analyze.sh` is clean; a run on a temporary tree with `ANALYZE_BIN` set writes a report.
