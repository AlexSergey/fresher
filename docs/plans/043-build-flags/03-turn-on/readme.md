# 043/03 — High and Largest on for 0.2.0

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-26 · **Modules:** app/tauri (flags only), sandbox,
fixtures, e2e, docs

`flags.toml` turns `high` to `offered` and `largest` to `shown`; what said "High is withheld" says when it is; the High
parts of plan 042's walk become test cases by hand; the user walks them. The design:
[`../00-design.md`](../00-design.md), section 8; agent's call 6.

## Steps

| #   | Step                                                   | Status      | Shared files |
| --- | ------------------------------------------------------ | ----------- | ------------ |
| 01  | [Turn them on](./01-turn-on.md)                        | ✔️ done | `flags.toml`, `crates/sandbox/src/expected.rs`, the `EXPECTED.md` files, `docs/restrictions/deletion-safety.md`, `docs/architecture/README.md`, `docs/changelog.md` |
| 02  | [The test cases](./02-test-cases.md)                   | ✔️ done | `docs/test-cases/{high-and-largest.md,README.md}` |
| 03  | [The user's walk and the conclusions](./03-walk.md)    | ✔️ done     | `docs/plans/043-build-flags/`, `docs/plans/README.md`, `docs/test-cases/README.md` |

01, then 02, then 03.

## Conclusions

- **Built**: `flags.toml` offers High and shows Largest in release and development builds; the sandbox's line, the
  rule's doc and the README say High is offered from 0.2.0 (0.1.0 withheld it); `SandboxMode::withholding_high()`
  keeps `high-withheld.toml` running as a build that withholds High; the cases HL-01 to HL-04
  ([`high-and-largest.md`](../../../test-cases/high-and-largest.md)), written from the UI's texts and the e2e specs.
- **The walk** (the user, 2026-11-26 to 2026-11-30, with plans 044 to 052): High and Largest on, the cases and the
  flags' overrides; it passed after the fixes listed in the global plan's conclusions.
