# 053/02/05 — Fixtures and registration

**Status:** 🔨 in progress · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** modules, testing, app/tauri, e2e,
docs

`fixtures/homes/ai-assistants-*.toml` (negatives first: the never-offered places, recent, open, in use, cannot
tell; then old sessions in found and not-found projects, with `{dashed:...}` names), `fixtures/golden/ai-assistants.json`,
`tests/contract.rs` and `tests/fixtures.rs` through `fresher-testing`; the module registered in
`app/tauri/src/compose.rs`'s `modules()` and in `app/tauri/Cargo.toml`, `crates/e2e/Cargo.toml`; the workspace
member. Docs in the same change: `docs/dependencies.md` (the new crate in the used-by columns; no new dependency),
`docs/architecture/README.md` (the crate list), `docs/architecture/modules.md` (the module among the examples).
Checks: `cargo nextest run -p fresher-module-ai-assistants -p fresher-app`, clippy for the workspace, fmt.
