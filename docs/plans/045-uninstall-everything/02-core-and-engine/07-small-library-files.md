# 045/02/07 — Small Library files become nodes

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** engine, scanner, e2e, fixtures

The apps view's file places are kept as nodes by the walk, so a settings plist or a launch agent of a few KiB is a
part. The deferred item it closes: [`../../../deferred/uninstall-small-library-parts.md`](../../../deferred/uninstall-small-library-parts.md).
The design: [`../00-design.md`](../00-design.md), section 7.

## Read first

The deferred file; `crates/engine/src/{places.rs,session.rs:60-183}` (`all_interests`, how the engine registers the
projects' interest); `crates/scanner/src/tree/fold.rs` (`KEEP_THRESHOLD`, a matched file is kept);
`crates/engine/src/apps/places.rs`; [`../../../testing.md`](../../../testing.md), "Timing bars"; plan 004's budget run.

## Files

- `crates/engine/src/session.rs` (`all_interests`, 176-183) and `crates/core/src/ids.rs` (`ModuleId::apps()`, beside
  `system()`) — an interest of the apps view under that id, `on_match` dropping its matches like an unplanned owner's, over
  `~/Library/Preferences`, `Preferences/ByHost`, `LaunchAgents`, `HTTPStorages`, `Cookies`: their direct files are
  kept as nodes; it claims nothing (no category, no finding).
- `crates/engine/src/apps/footprint.rs` — nothing but its tests: a small file is now a part.
- `fixtures/golden/` — the goldens that gain nodes rewritten with `UPDATE_GOLDEN=1`, each diff read before it is kept.
- Any e2e (`every_part()`) or sandbox `trashed` expectation that gains a small-file part is updated, each diff read.

## Interfaces produced

- Small files of the apps' places as nodes: 02/08's ByHost and launch agents rely on them.

## Tests (negatives first)

The session's tests (`crates/engine/src/session.rs`) and an e2e or scanner test over a `FixtureTree` (a stated state
shows nothing of a walk):
- `mod negative`: `a_small_file_outside_the_places_is_still_folded`, `the_interest_makes_no_finding` (session).
- `mod positive`: `a_small_settings_plist_is_a_part`, `a_small_launch_agent_is_a_part` (a 4 KiB file in the walk).

## Checks

- Plan 004's budget run before and after on the `LARGE` tree (scan time, heap a node); the numbers in plan 02's
  conclusions. If a bar moves, the step stops and reports.
- `cargo nextest run -p fresher-engine -p fresher-scanner -p fresher-e2e`, `npm run sandbox:test`
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`

## Docs

`docs/deferred/uninstall-small-library-parts.md` removed and its row in `docs/deferred/README.md` (done; plan 045); the sentence at `docs/testing.md:620` that links it is rewritten (small files are now parts).

Commit: `feat(engine): an app's small Library files are parts of it`.
