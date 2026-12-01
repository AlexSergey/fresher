# 058/02/03 — The sandbox's accounts

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** sandbox, app/tauri

`[[case.account]]` in a case file, `[[account]]` in `world.toml`, `World::accounts` as a `FakeAccounts`
(`crates/sandbox`); `SandboxPorts.accounts` from the world, never the Mac's (`app/tauri/src/sandbox.rs`); the case file
`fixtures/sandboxes/other-accounts.toml` with two accounts and its line in `EXPECTED.md`; its paragraph in
`docs/testing.md`, "Sandboxes". Tests first, negative first: a world without accounts answers none, an account
without a name is refused; stated accounts read back sorted. Checks: `cargo nextest run -p fresher-sandbox
-p fresher-app`, `npm run sandbox:test`, clippy, fmt.
