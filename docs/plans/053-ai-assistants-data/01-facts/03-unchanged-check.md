# 053/01/03 — Check 12: unchanged since the scan

**Status:** 🔨 in progress · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** core, cleaner, app/ui (bindings, texts)

`NewFinding::unchanged_since(Timestamp)` (opt-in, not serialized), carried by `PlanItem::new`; `SkipReason::Changed`
and `SkipCode::Changed` with `core.cleanup.skip.changed` and `.how`; the cleaner's check 12 after check 11, at
`Depth::Full`: the newest modification time of the item (every part of an item of several) and everything inside it,
read beneath the held handles, later than `unchanged_since` skips the item (design 7). The size walk of check 11 also
returns the newest modification time. Docs in the same change: `docs/architecture/removal.md` (the checks table, the
risks table) and `docs/restrictions/deletion-safety.md`, "Re-check before delete".

Tests first, negative first: a file written after the scan is skipped `Changed`; a file inside a folder written after
the scan skips the folder; one part of several written skips the whole item and moves nothing; a finding without
`unchanged_since` is never skipped for a write; positive: an unchanged file and folder go; a status change alone (a
permission changed) does not skip. Checks: `cargo nextest run -p fresher-core -p fresher-cleaner`, the bindings
(`UPDATE_BINDINGS=1 cargo nextest run -p fresher-app --test bindings`), `npm run check:texts`, clippy, fmt.
