# 053/01/02 — The folders the walk saw

**Status:** 🔨 in progress · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** core, engine, testing

`SystemFacts::set_walk(Arc<dyn DiskWalk>)` (set once, after a walk that was not cancelled, beside `set_projects`) and
`SystemFacts::walked_folder(&Path) -> bool` (`DiskWalk::subtrees` with no skip; `false` before it is set) (design 6).
The engine sets it in `session.rs` after the walk; `run_module` sets it the same way. Tests first, negative first: no
walk set answers `false`; a file, a path never walked and a folder inside a whole claim answer `false`; a walked
folder answers `true`; a second `set_walk` changes nothing. Checks: `cargo nextest run -p fresher-core
-p fresher-engine -p fresher-testing`, clippy, fmt.
