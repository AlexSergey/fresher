# 056/01/01 — The point and its port

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-04 · **Modules:** core

`crates/core/src/point.rs`: `ScanPoint`, `PointOutcome`, `PointVolume`, `PointCategory`, `PointModule`,
`PointApp`, `PointFolder`, `PointSize`, `PointRest` as in design 1, plain data with no serde; the consts
`TOP_APPS = 30` and `TOP_FOLDERS = 20`; the port `ScanPoints` (`append`) and `PointsError` (`thiserror`: `TooLarge`,
`NewerVersion`, `Unreadable`, `NoSpace`, `Failed { reason }`, none holding a path), exported from `lib.rs`.
`CategoryDescriptor` gets `revision: u32` (1 by default), `with_revision(n)` and `revision()`, kept off its
serialized and generated forms (`serde(skip)`, `ts(skip)`), so the generated types do not change.

Interfaces for later steps: the types above, `ScanPoints`, `CategoryDescriptor::revision`.

Tests first, negative first: a descriptor without `with_revision` is revision 1 and serializes as before (no
`revision` key); positive: `with_revision(3)` reads back 3; the errors' texts hold no path. Checks:
`cargo nextest run -p fresher-core`, clippy, fmt; `app/ui/src/ipc/bindings.generated.ts` unchanged (the bindings
test compares it byte for byte).
