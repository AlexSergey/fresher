# 063/01/02 — `SystemFacts::property_list`

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** core, docs

## What

- `crates/core/src/system/property_list.rs`:
  - `pub const PROPERTY_LIST_LIMIT: usize = 64 * 1024 * 1024;`
  - `pub enum PropertyList { Values(BTreeMap<String, PlistValue>), Missing, NotAFile, TooLong, Malformed, Unreadable }`
  - a `judge` like `small_file.rs`'s: `ReadError::Vanished` → `Missing`, `Replaced` → `NotAFile`, the other read
    errors → `Unreadable`, more than the limit → `TooLong`, a `PlistError` → `Malformed`.
- `SystemFacts::property_list(&self, folder: &Path, name: &str, keys: &[&str]) -> PropertyList`: one read through the
  existing `ports.files.head(folder, name, PROPERTY_LIST_LIMIT + 1)` (no new port: `SystemPorts` and its composition
  sites do not change), parsed with `plist::read_values`, keeping only `keys`. Read anew at each call; nothing logged
  or kept.
- Re-exported from the core's `lib.rs` next to `SmallFile`.
- Docs, same commit: `docs/architecture/modules.md`, the system facts' table gets `property_list(folder, name, keys)`
  (only for a file the module's own matches showed, at most 64 MiB, only the asked keys, strings and dates);
  `docs/restrictions/privacy.md`, "Local data only", a rule: a module may read the asked keys of a property list its
  matches showed, never logged, cached or stored, enforced by the fact's contract and its tests, and, as used, the
  `device-backups` module's five keys of `Info.plist`.

## Interfaces

Produces `SystemFacts::property_list`, `PropertyList`, `PROPERTY_LIST_LIMIT` for [02/03](../02-module/03-reading-and-report.md).

## Checks

Tests in `crates/core/src/system/property_list.rs` (a counting `SmallFiles` fake as in `small_file.rs`), negative
first:

- negative: a missing file → `Missing`; a link or a folder → `NotAFile`; a read refused → `Unreadable`; one byte over
  the limit → `TooLong` (the fake returns `limit + 1` bytes; nothing of 64 MiB is written); bytes that are not a
  property list → `Malformed`; a key not asked (`Phone Number`) is never in `Values`; an asked key of another kind
  (a number) is absent.
- positive: the asked keys of an XML and of a binary list, a text and a date; the port is asked once per call with
  `PROPERTY_LIST_LIMIT + 1`.
- `cargo nextest run -p fresher-core`, clippy, fmt.
