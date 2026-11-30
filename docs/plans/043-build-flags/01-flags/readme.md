# 043/01 — Flags in the core and the shell

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-26 · **Modules:** core, app/tauri, sandbox, app/ui
(bindings and mocks only), docs

The flags' types in the core, `flags.toml` and the build script that turns it into constants, the composition that
reads `high` from them, and `get_app_info` reporting them. Behaviour is unchanged: the file keeps today's values
(`withheld`, `hidden`). The design: [`../00-design.md`](../00-design.md), sections 1 to 4; agent's calls 1 to 3.

## Steps

| #   | Step                                                        | Status      | Shared files |
| --- | ----------------------------------------------------------- | ----------- | ------------ |
| 01  | [The flags' types in the core](./01-core-types.md)          | ✔️ done     | `crates/core/src/{flags.rs,lib.rs}` |
| 02  | [`flags.toml` and the build script](./02-build-script.md)   | ✔️ done     | `flags.toml`, `app/tauri/{build.rs,build/flags.rs,Cargo.toml}`, `app/tauri/src/{flags.rs,lib.rs,compose.rs,sandbox.rs}`, `Cargo.lock`, `docs/dependencies.md`, `docs/architecture/README.md` |
| 03  | [`get_app_info` reports the flags](./03-app-info.md)         | ✔️ done     | `crates/core/src/app_info.rs`, `app/tauri/src/{compose.rs,sandbox.rs,commands.rs,lib.rs,testing.rs}`, `app/tauri/tests/bindings.rs`, `bindings.generated.ts`, the UI's readers of `high`, its mocks and fixtures |

01, then 02, then 03.

## Conclusions

- **Built as designed**: `BuildFlags` with one enum per flag (`HighLevel`, `LargestScreen`) in the core;
  `flags.toml` read by the shell's build script, overridden only by `FRESHER_FLAGS` at build time; the engine composed
  from the flags; `get_app_info` reports them.
- **Changed from the design**: the build script orders the flags by name (the TOML reader sorts tables, and turning
  on `preserve_order` would change the feature set of the whole workspace); the guard keeps the file's order. The test
  shell (`app/tauri/src/testing.rs`) does not manage `BuildFlags`: Tauri keeps the first managed value, so each
  `app_info` test manages its own. Flag names must match `[a-z][a-z0-9]*` and each `type` is a PascalCase name
  (`FlagsError::BadName`, `BadType`), added by the final review.
