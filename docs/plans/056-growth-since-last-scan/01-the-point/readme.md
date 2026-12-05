# 056/01 — The point

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-04 · **Modules:** core, store, engine, app/tauri (composition only), e2e

`ScanPoint` in the core, `points.jsonl` in the store, and the engine writing one at the end of a full-scope scan
the user started. The design: [`../00-design.md`](../00-design.md), sections 1 to 4.

## Steps

| #   | Step                                                        | Status      |
| --- | ----------------------------------------------------------- | ----------- |
| 01  | [The point and its port](./01-point-and-port.md)            | ✅ done |
| 02  | [The points file](./02-points-file.md)                      | ✅ done |
| 03  | [The engine builds and writes it](./03-engine-writes.md)    | ✅ done |
| 04  | [End to end on a fixture home](./04-end-to-end.md)          | ✅ done |

01 first; 02 and 03 are independent after it (different crates) and can run in parallel; 04 last.

## Conclusions

Built and reviewed: core (`ScanPoint`, the `ScanPoints` port, `PointsError`, the category revision), store
(`points.jsonl`, the read-only view), engine (the point built before `ScanFinished`, appended after), e2e (a real scan
keeps one point). Cost on the 3M-entry tree: about 4.1 ms to build (about 0.5 ms of it new), about 9.6 ms to append;
the test is `point_of_the_large_tree_is_measured`. The generated bindings did not change. The leftovers and the risks
checked: [`../readme.md`](../readme.md), "Conclusions".
