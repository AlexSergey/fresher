# 051/01/01 — The node target and Browse

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** engine, app/tauri, app/ui (bindings)

`IgnoreTarget::Node { node }` in `crates/core/src/command.rs`; `Engine::ignore` resolves it with the helper `reveal_node` uses (`crates/engine/src/reveal.rs`); `own_place` leaves ignored rows out of the page and the total (`crates/engine/src/largest/place.rs`, `Ground::hidden_children`); the bindings regenerated (`UPDATE_BINDINGS=1 cargo nextest run -p fresher-app --test bindings`). Tests first, negative first: before a scan, another state's node, an unknown index, the home and outside it are refused and nothing is saved; an ignored file and folder leave Files, Folders and Browse and the findings under them leave Scan; a parent's size is unchanged; a restore brings them back. Checks: `cargo nextest run -p fresher-engine -p fresher-core -p fresher-app`, clippy, fmt.
