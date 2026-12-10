# 063/02/02 — The decision table and the description

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** modules

## What

Pure code, no I/O, no `SystemFacts`, so it does not wait for 01/02.

- `src/description.rs`:
  - `pub(crate) const INFO_KEYS: [&str; 5] = ["Display Name", "Device Name", "Product Name", "Product Type", "Last Backup Date"];`
  - `pub(crate) struct Description { device: String, model: String, made: Timestamp }`
  - `Description::from_values(values: &BTreeMap<String, PlistValue>) -> Option<Self>`: name = `Display Name` else
    `Device Name`; model = `Product Name` else `Product Type`; date = `Last Backup Date` as a `PlistValue::Date`.
    A value trimmed to nothing counts as missing; a text where a date is wanted (or the reverse) counts as missing.
    `PlistValue` comes from 01/01; until it lands the step may use a local stand-in of the same shape and swap it in 03.
- `src/decide.rs`:
  - `Backup { kind: EntryKind, holds_info: bool, holds_manifest: bool, inside: Option<Inside> }`, `Scan { now, days }`.
  - `Reason::{CannotTell, Special, NotYours, Recent}` with their keys.
  - `Verdict::{NotClaimed, LeftOut(Reason), Held { newest }, Offered { newest }}`.
  - `fn shape(backup: &Backup) -> Result<Inside, Verdict>`: rows 0 to 3 of the design (not a folder; not read in
    full or a signature file missing; special; foreign), before any read.
  - `fn time(inside: &Inside, description: Option<&Description>, scan: &Scan) -> Verdict`: row 4 (no description →
    `CannotTell`), then the time row on `inside.newest_change`, last: unknown or future → `Recent`, within
    `days` → `Held`, otherwise `Offered`.

## Interfaces

Produces `Description`, `INFO_KEYS`, `Backup`, `Scan`, `Reason`, `Verdict`, `shape`, `time` for 03.

## Checks

`src/decide/tests.rs` and `src/description/tests.rs`, negative first, one row each:

- negative: a file, a link and an `Other` entry are not claimed; a folder whose inside is incomplete, or `None`, is
  `cannot-tell`; without `Info.plist`, without `Manifest.plist` → `cannot-tell`; a special entry inside → `special`; a
  foreign entry → `not-yours` (special wins over foreign); no description → `cannot-tell`; the newest change unknown,
  or one second in the future → `recent`; 29 days 23 hours old at 30 days → held, at High in 03; a description
  without a name, with a whitespace name, without a model, without a date, with the date as text → `None`.
- positive: exactly 30 days old → offered; `Display Name` wins over `Device Name`, `Product Name` over `Product
  Type`; only `Device Name` and `Product Type` still describe it; the setting at 90 days moves the edge.
- `cargo nextest run -p fresher-module-device-backups`.
