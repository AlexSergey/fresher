# 056/01/03 — The engine builds and writes it

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-04 · **Modules:** engine, app/tauri (composition only)

`Ports.points: Arc<dyn ScanPoints>`. `crates/engine/src/point.rs`: the builder of design 3 from `Results` (totals,
committed state, `AppPlaces`, volumes) and the registry (names from the dictionary, kinds, revisions, groups), the
ignore lists applied to apps and folders as well as to categories and modules. `session::run`: when the outcome is
`Completed` or `Partial`, a state was committed and the expanded roots include the home, build the point before
`Output::end`, append it after; a failure is one `warn` with the error only. The app's version is the engine's
`CARGO_PKG_VERSION`, the time the engine's clock. The engine's test fixture (`testing.rs`) gets a recording fake that
can fail; `bench.rs` a port that keeps nothing; `app/tauri/src/compose.rs` and `sandbox.rs` give `FileScanPoints` on
their data folders. Measured: the time to build and append a point on the bench's reference tree, before and after,
written in the plan's conclusions (rule 4).

Tests first (`point_tests.rs`), negative first: a cancelled scan, a stopped walk, a failed commit, a scan of
narrower roots write no point; a failing port leaves the outcome as it was and `ScanFinished` is published before the
append; an ignored category, module, group, finding path and top-level folder are in no entry and in no total (an app
whose data are ignored by path has no entry, a folder's total drops an ignored path inside it); no string in the point
holds a `/`; positive: a full scan writes one point with its categories (revision, name, kind, module), modules
(group), apps (bundle id, display name), folders, rest, volume, time and version; a partial scan writes one marked
partial; more than `TOP_APPS` apps and `TOP_FOLDERS` folders keep the largest and sum the rest. Checks:
`cargo nextest run -p fresher-engine -p fresher-app` (the composition), clippy, fmt.
