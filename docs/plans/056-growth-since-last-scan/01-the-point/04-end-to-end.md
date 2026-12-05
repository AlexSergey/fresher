# 056/01/04 — End to end on a fixture home

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-04 · **Modules:** e2e

`crates/e2e/tests/points.rs`: an engine composed like the app's over a fixture home in a temporary folder and a
temporary data folder: a scan writes one point to `points.jsonl` (read back through `FileScanPoints::read`) with the
fixture's categories and top-level folders and nothing under them; a second scan appends a second; a cancelled scan
and a scan of a narrower root add none; an ignored category set in the settings before the scan is in no entry.
Checks: `cargo nextest run -p fresher-e2e --test points`, clippy, fmt.
