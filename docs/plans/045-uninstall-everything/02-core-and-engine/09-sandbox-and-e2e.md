# 045/02/09 — The sandbox's cases and the Rust e2e

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** sandbox, testing, e2e, fixtures

The cases a person walks in the sandbox and the end-to-end tests of the whole path. The causes 1 and 2 are not here:
the sandbox cannot state a root-owned `sunlnk` folder nor the user's groups (the design, "The sandbox cannot state
them"). The design: [`../00-design.md`](../00-design.md), section 10.

## Read first

02/01 to 02/08's commits; `fixtures/sandboxes/uninstall.toml` and its `EXPECTED.md`; `crates/sandbox/src/{uninstall.rs,
expected.rs}` (`[case.uninstall]`); `app/tauri/tests/sandboxes/`; `crates/e2e/tests/{uninstall.rs,uninstall_home/mod.rs}`.

## Files

- `crates/sandbox/src/uninstall.rs`, `expected.rs` — `[case.uninstall]` gains `size` (the row's allocated size, as
  bytes) and `summary = "older-copy" | "other-copy"`; the harness checks them through `apps`; `EXPECTED.md`'s lines
  for them.
- `fixtures/sandboxes/uninstall.toml` — negatives first: "an agent whose program is outside the bundle
  stays"; "an agent with only program arguments stays"; "a look-alike id's ByHost settings stay". Then positives: "the
  copy macOS opens takes the shared data and the other copy with everything" (both bundles and
  `Application Support/com.example.Twin` trashed; nothing else); "everything takes the ByHost settings, the
  application scripts and the agent that runs from the bundle" (parts of 4 KiB). The existing "the user's copy of a
  twin goes alone" (rewritten in 02/06) stays, and with its pair carries the older copy: it also states `choice =
  "everything"` refused, `size` its bundle's, `summary = "older-copy"`. The generated `sandbox/uninstall/` follows.
- `crates/e2e/tests/uninstall.rs` and `uninstall_home/mod.rs` — `a_second_copy_keeps_the_data` becomes
  `the_older_copy_keeps_the_data` and `the_carrier_s_everything_takes_both_copies`; `put_back_restores_both_copies`;
  `a_byhost_plist_and_an_agent_go_with_everything`.

## Interfaces produced

- The sandbox's cases 04/01's test cases and 04/02's walk use.

## Tests (negatives first)

The cases above, negatives first in the file; the e2e tests negatives first in their file.

## Checks

- `npm run sandbox:test`; `cargo nextest run -p fresher-e2e -p fresher-sandbox -p fresher-app`
- The generated `sandbox/uninstall/EXPECTED.md` read: the twins' rows and the new parts as the cases say (the GUI
  pass is the user's, 04/02)
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`

Commit: `test(sandbox): two copies of an app and the new parts of everything`.
