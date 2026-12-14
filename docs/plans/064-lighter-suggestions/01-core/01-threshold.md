# 064/01/01 — The threshold, zero lines and notable lines

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** core, engine, app/tauri, app/ui

Design: [`../00-design.md`](../00-design.md), "The numbers".

## What

- `crates/core/src/settings/core_schema.rs`: `SUGGESTIONS_MIN_SIZE = "core.suggestions.min-size"`, right after the two
  Largest settings, reusing `MIN_SIZES`, `MIN_SIZE_DEFAULT` and `min_size_of`; its label, description and options in
  `crates/core/locales/en.json`. Description: "Smaller suggestions are folded under one line, never removed from the
  total." Follow `docs/writing.md`.
- `crates/core/src/command.rs`: `notable: u32` in `SuggestionTotal` and `SuggestionsTotal`; `suggestions_min_size: ByteSize` in
  `Overview`, documented.
- `crates/core`: one documented method on `Sizes` that says "takes nothing on the disk, known in full"
  (`allocated == 0` and complete), used everywhere a zero line is judged.
- `crates/engine/src/settings.rs`: `suggestions_min_size()`. `crates/engine/src/suggestions.rs`: `totals` takes the threshold,
  drops the zero lines and counts the notable ones; `together` adds `notable`. The byte arithmetic of held findings (no byte
  counted twice) stays as it is.
- `get_findings`, set `held-back`: without zero lines; `total` and the offsets count what is left.
- Regenerate `bindings.generated.ts` the way the repository does it (see `app/tauri/tests/bindings.rs`); give the UI's test
  data and e2e mocks the new fields so `npm run lint:ts` and the UI tests pass. In the shared fixtures, `notable`
  is the count the core would give at 100 MB. No visible change of the interface in this step, but the settings row: check that the
  settings screen draws the new setting from the schema, and that the interface asks the overview again when the setting
  changes (an effect-`Now` change publishes an event); fix it if it does not.

## Checks

Negative first, then positive, in `crates/engine/src/suggestions_tests.rs` and the settings tests:

- negative: a needs-a-step count, a recent count, a held finding and an Only-you reason of complete zero bytes add no line
  and leave no section; a section of only zero lines is absent; an incomplete zero keeps its line and is not notable; an
  unknown choice in the settings file is the default; a held finding of zero is in neither the page nor its total.
- positive: a line exactly at the threshold is notable, one byte less is not, and both are in `lines` and `sizes`; a
  coverage step is notable; small tools, holders and Only-you reasons are notable; changing the setting changes `notable` and
  `suggestions_min_size` with no new scan; `together` sums `notable`.
- `cargo nextest run -p fresher-core -p fresher-engine`, the bindings test, `npm run lint:ts`, `npm run check:texts`, the
  affected vitest files.
