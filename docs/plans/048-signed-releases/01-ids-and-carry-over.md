# 048/01 — The new id and the carry-over

**Status:** 🔨 built, awaiting the user's look · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** app/tauri, engine, modules,
sandbox, store, scripts, fixtures

- `app/tauri/tauri.conf.json` and `tauri.dev.conf.json`: `app.getfresher.fresher` and `app.getfresher.fresher.dev`.
- Fresher's own id in one place each: `fresher-engine`'s `apps::list::OWN`, `modules/app-caches/exclude.toml`, the
  sandbox's `APP_IDENTIFIERS`; the tests name the new id, and show the old one is an ordinary app now (listed, its
  caches not excluded).
- The fixtures and golden files that name the id; `scripts/dev-fresh.test.ts`.
- `app/tauri/src/former_data.rs`: on the first start of the release id, `settings.json` and `cleanups.jsonl` are
  copied from `io.github.alexsergey.fresher/` (a temporary name, then a rename that never replaces a file); a failure
  is logged and the app starts without that file. Tested on temporary folders.

**Done when** the affected crates' tests and `cargo clippy --workspace --all-targets -- -D warnings` pass.
