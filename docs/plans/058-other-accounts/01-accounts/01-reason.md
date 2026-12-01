# 058/01/01 — The reason and its texts

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** core, app/ui (bindings)

`RemainderReason::OtherAccounts { names }` (`crates/core/src/storage/map.rs`), no longer `Copy`, its key
`core.storage.reason.other-accounts` with the forms `.one` and `.other` in `crates/core/locales/en.json` (design 1);
`PartKind::description_key` answers `core.storage.remainder.outside.without-others.description` for an outside
remainder that holds it (design 2); the texts test (`crates/core/src/texts.rs`) holds both forms with `count`, `names`
and `size`; the bindings regenerated. Tests first, negative first: the outside remainder without the reason and the
not-measured one keep their descriptions, no `core.storage` text says "Other"; the outside remainder with the reason
answers the new key, the reason serializes as `{ "kind": "other-accounts", "names": [...] }`. Checks: `cargo nextest
run -p fresher-core`, `UPDATE_BINDINGS=1 cargo nextest run -p fresher-app --test bindings`, `npm run check:texts`,
clippy, fmt.
