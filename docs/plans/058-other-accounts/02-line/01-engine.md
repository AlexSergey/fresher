# 058/02/01 — The engine adds the reason

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** engine, testing, app/tauri, e2e

`Ports.accounts` (`crates/engine/src/engine.rs`); `commit` reads the accounts once and `Results::keep_state` keeps
them (`session.rs`, `results.rs`); `Committed.accounts`; `complete` gives them to the home's volume and `volume_map`
adds the reason at `OTHER_ACCOUNTS_FROM` (1 GB) or more (`storage/query.rs`, `storage/volume.rs`, design 5). The app
composes `MacAccounts::new("/Users", current_user())` (`app/tauri/src/compose.rs`); sandbox mode, the tests and the
e2e give `FakeAccounts`. Tests first, negative first: no accounts, a failed read, a remainder under 1 GB, a volume
that does not hold the home, no reason before a commit; the reason second in the list on both remainders, read
again by the next scan. An e2e of a scanned fixture home with two fake accounts. Checks: `cargo nextest run
-p fresher-engine -p fresher-app -p fresher-e2e`, clippy, fmt.
