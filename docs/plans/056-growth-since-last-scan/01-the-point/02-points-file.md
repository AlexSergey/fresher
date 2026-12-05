# 056/01/02 — The points file

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-04 · **Modules:** store

`crates/store/src/points/` (`mod.rs` the `FileScanPoints` and its `ScanPoints` impl, `lines.rs` the file's own
forms and the header, `trim.rs` the rewrite, `tests.rs`), exported `FileScanPoints` and `PointsRead` from `lib.rs`:
design 2. `points.jsonl`, `0600`, header `{"format":"scan-points","version":1}`; `LIMIT = 1_048_576`,
`POINT_LIMIT = 65_536`. `new` reads nothing. Append when it fits, else the atomic trim through `atomic::write_atomic`
dropping only the oldest points needed; the file as found (missing, broken → `points.broken.jsonl`, newer → never
written, older → migrated into the rewrite, unreadable → nothing written); `read()` skips and counts broken lines.
`own_files.rs`: `points.jsonl` joins `atomically_written_files`. The appender may reuse the journal's `Appender` and
`inspect` by moving them where both use them, if it stays a small move; otherwise a points-own copy of the few lines.

Tests first, negative first (design 4, store): a newer file is not written or renamed and `append` says
`NewerVersion`; a broken header is renamed, never deleted; an unreadable file writes nothing; a point over
`POINT_LIMIT` is `TooLarge` and the file is byte for byte as it was; a read-only folder fails with no path and leaves
the file; a broken line is skipped on read and gone after the next trim; a torn last line is closed; a proptest of
hundreds of appends of random sizes: the file never passes `LIMIT` and holds the newest points in order; one point
nearly `LIMIT` replaces the whole history; a trim keeps `0600` and leaves no temporary file. Positive: round trip of a
full point, append order, the header, the footprint counts the file, `atomically_written_files` names it. Checks:
`cargo nextest run -p fresher-store`, clippy, fmt.
