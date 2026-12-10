# 063/02/01 — The crate, its descriptor, texts and catalogue page

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** modules, docs

## What

- `modules/device-backups/Cargo.toml`: `fresher-module-device-backups`, workspace `version`, `edition`,
  `rust-version`, `publish`, `license`, `[lints] workspace = true`; dependencies `fresher-core`, `thiserror`;
  dev-dependency `fresher-testing`. The workspace takes it through `modules/*`.
- `src/lib.rs` (`#![forbid(unsafe_code)]`, a module doc saying what it reads and never reads):
  - `DeviceBackupsError` (`thiserror`: `Id`, `TextKey`, `Descriptor`, `Interest`, `Setting`).
  - `DeviceBackupsModule::new()`: id `device-backups`; `ModuleGroup::Files`; the category
    `device-backups.local-backups`, `DangerLevel::High`, `CategoryIcon::Device`,
    `with_needs(vec![Need::sees_more(Capability::AllFiles)])`; the setting
    `OLDER_THAN: DaySetting = DaySetting::new("older-than-days", 30, 3650, 30)`; problems `cannot-tell`, `special`,
    `not-yours`, `recent` with their kinds (`with_problems`, `with_kinds`).
  - The interest: `Pattern::Under(KnownFolder::AppSupport, "MobileSync/Backup/*")`, `Claim::Whole`,
    `.holding(vec!["Info.plist", "Manifest.plist"])`.
  - `Module` with `on_match` and `finish` that do nothing yet (03 fills them).
- `locales/en.json`: every text of the design's table.
- `docs/categories/device-backups-local-backups.md` (the contract test needs it): danger High, rule none (the
  module's code), since 0.4.0, the example, what it is, where it lives, what happens if removed (the only copy; iCloud
  is a separate copy, untouched), how the app decides (the decision table in words: what is read, the four left-out
  reasons, held back on Suggestions, Full Disk Access), and the line "Built from the published format of a backup and
  not yet checked on a real one; if you have one, tell us what Fresher shows."
- `docs/categories/README.md`: the catalogue row, and the module's row in the reasons table (`special` /
  `not-yours` / `recent` / `cannot-tell`), and `device-backups` added to the modules whose recent items are held
  findings.
- `docs/dependencies.md`: `module-device-backups` added to the users of `thiserror` (no new dependency).

## Interfaces

Produces the crate, `DeviceBackupsModule`, `DeviceBackupsError` and the category id for 02 and 03.

## Checks

- `tests/contract.rs` with no fixture home yet: `assert_module_contract(&module, &Catalogue::Required(docs))` passes
  (texts, category page, danger level, icon,
  setting texts, kinds).
- Unit tests in `src/tests.rs`, negative first: the interest refuses nothing it should take
  (`MobileSync/Backup/<id>` matches), `MobileSync/Backup` itself and `MobileSync/<id>` do not; the setting cannot go
  below 30; then the descriptor's group, danger and need.
- `cargo nextest run -p fresher-module-device-backups`, clippy, fmt, the crate guard.
