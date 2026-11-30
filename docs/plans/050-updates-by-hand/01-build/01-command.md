# 050/01/01 — The command

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** core, system, engine, app/tauri, app/ui

- `SystemUi::open_website(&self)` in `crates/core/src/ports.rs`: opens the product's website, at its download section,
  in the default browser. No argument: the address is the adapter's.
- `MacSystemUi::open_website` (`crates/system/src/system_ui.rs`) runs `/usr/bin/open https://getfresher.app/#install`;
  the address is one constant, pinned by a test (exactly that address, `https` only, no query). `FakeSystemUi` records
  `SystemUiCall::OpenWebsite`.
- `Engine::open_website()` (`crates/engine/src/website.rs`): a failure of the system's interface is `Internal`, logged.
- `open_website` in `app/tauri/src/commands.rs`, `lib.rs`, `build.rs`'s `COMMANDS`, `capabilities/default.json`, and
  the development record's `ACTIONS`. The sandbox sends `/usr/bin/open` to the real runner, as for every other open.
- `openWebsite` in `app/ui/src/ipc/index.ts`. No new type, so the bindings do not change.

Tests (negatives first): the system's failed `open` is a `SystemUiError`; the engine maps a failure to `Internal`; the
address is pinned; the engine reaches the port; the command answers `Ok`.

Commit: `feat(app): open_website opens getfresher.app at its download section`.
