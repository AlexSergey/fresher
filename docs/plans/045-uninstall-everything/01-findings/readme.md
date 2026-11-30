# 045/01 — The causes, reproduced

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** system, engine

The findings are written into the design ([`../00-design.md`](../00-design.md), "The findings"): the parent's
`sunlnk` read as a lock (cause 1), the cleaner's check 8 never counting a group (cause 2), and the twins' shared data
counted on both rows. This plan adds no fix: one test per cause that reproduces it against today's code, red first,
so each fix of plan 02 is seen turning it green.

## Steps

| #   | Step                                           | Status   | Shared files |
| --- | ---------------------------------------------- | -------- | ------------ |
| 01  | [The red tests](./01-red-tests.md)             | ✔️ done | `crates/system/src/bundle_facts/entry.rs`, `crates/engine/src/apps/{list_tests,footprint_tests}.rs` |

Cause 2 has no test here: today's check 8 reads a real `Metadata` and a test cannot make a root-owned folder, so its
red test is the first thing step 02/02 writes, against the pure seam that step introduces, run red before its fix.

## Conclusions

Each cause was reproduced by a test committed ignored, run red by hand and made green by its fixing step; the red
runs, one line per test, are in plan 02's conclusions
([`../02-core-and-engine/readme.md`](../02-core-and-engine/readme.md)).
