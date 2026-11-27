# 045/02/03 — The refused part is named

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** core, cleaner, engine, app/tauri,
app/ui (bindings only)

When the guard refuses one part of an item of several paths, the left-out line names that part. Goal 4. The design:
[`../00-design.md`](../00-design.md), section 3; agent's call 11.

## Read first

02/02's commit; `crates/core/src/cleanup/{plan.rs,outcome.rs}` (`LeftOut`, `SkipReason`);
`crates/cleaner/src/guard/mod.rs:127-160` (the parts loop, `Unverified`); where `LeftOut::new` is called in the
engine (`crates/engine/src/cleanup/`); `app/ui/src/product/left-out-lines/`.

## Files

- `crates/core/src/cleanup/plan.rs` — `LeftOut.part: Option<PathBuf>` with `LeftOut::of_part(finding, reason, part)`
  and `part()`; serialized `part` (camelCase, `null` when none).
- `crates/core/src/cleanup/port.rs` — `Rehearsal::SkippedPart { reason, part }` beside `Skipped(SkipReason)` (kept for
  single items), so the part crosses the port to the engine; every match on `Rehearsal::Skipped` (testing, cleaner,
  e2e, engine) handles it.
- `crates/cleaner/src/guard/mod.rs` — the parts loop's refusal carries the refused path (`Unverified::Part { path,
  reason }` or a field beside the reason; the loop's other results unchanged); the rehearsal's left-out of a
  `RemoveTogether` item names it.
- The engine's left-out builder passes it on.
- `crates/core/locales/en.json` — nothing (the UI joins the reason and the part, 03/02).
- `app/tauri/tests/bindings.rs`, `bindings.generated.ts` — regenerated.

## Interfaces produced

- `LeftOut.part`: 03/02 renders it in the dialog's left-out line.

## Tests (negatives first)

`crates/cleaner/src/guard/mod.rs`:
- `mod negative`: `a_single_item_names_no_part`, `a_refused_part_refuses_the_whole_item` (new).
- `mod positive`: `the_refused_part_of_parts_is_named` (the second of three parts a link: its path).

`crates/engine/src/apps/uninstall_tests.rs`:
- `a_part_the_rehearsal_refuses_leaves_the_whole_app_out` (existing, `uninstall_tests.rs:413`) gains an assertion that
  the left-out's `part()` is the refused path; no new test with the same setup.

## Checks

- `cargo nextest run -p fresher-core -p fresher-cleaner -p fresher-engine -p fresher-app -p fresher-testing -p fresher-e2e`
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`, `npm run lint:ts` (the bindings)

## Docs

None yet (04/01).

Commit: `feat(cleaner): a refused part of an item is named`.
