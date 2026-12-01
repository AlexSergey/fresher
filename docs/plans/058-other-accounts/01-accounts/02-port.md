# 058/01/02 — The `Accounts` port

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** core, system, testing

The port `Accounts` (`crates/core/src/system/accounts.rs`, exported beside `RunningApps`), the fake `FakeAccounts`
(`crates/testing/src/system_fakes.rs`: the names it is given, or an error), the adapter `MacAccounts`
(`crates/system/src/accounts.rs`): `/Users`' entries by their own metadata, filtered by a pure function (design 4).
Tests first, negative first: the current user's folder, an owner below 501, a name starting with `.` or `_`,
`Shared`, `Guest`, a file, a link and a second folder of one owner are never named; a missing folder is an error;
other owners' folders are named, sorted. Checks: `cargo nextest run -p fresher-core -p fresher-system
-p fresher-testing`, clippy, fmt.
