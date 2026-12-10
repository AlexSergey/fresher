# 063/01/01 — The reader moves to the core and reads dates

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** core, system

## What

- Move `crates/system/src/plist/` (`mod.rs`, `xml.rs`, `binary.rs`, `tests.rs`, `tests/writer.rs`) to
  `crates/core/src/plist/` with `git mv`, so history follows. Pure parsing of bytes: no I/O, no new dependency.
- Public API of `fresher_core::plist` (documented, kept small):
  - `read_strings(bytes) -> Result<BTreeMap<String, String>, PlistError>`: unchanged behaviour, `MAX_PLIST` (1 MiB)
    checked inside, for `fresher-system`.
  - `read_values(bytes, limit) -> Result<BTreeMap<String, PlistValue>, PlistError>`: the same walk of the top-level
    dictionary, `TooLarge` above `limit`; `read_strings` is `read_values(bytes, MAX_PLIST)` keeping the texts.
  - `PlistValue::{Text(String), Date(Timestamp)}`, `PlistError`, `MAX_PLIST`.
- Dates: XML `<date>` only as `YYYY-MM-DDTHH:MM:SSZ` (a small days-from-civil conversion, leap years, no time zone
  other than `Z`); binary marker `0x33`, a big-endian `f64` of seconds since 2001-01-01 UTC (978 307 200 after the
  epoch), taken only when finite and at or after 1970, whole seconds. A date that does not fit drops its entry, as an
  undecodable string does; it never fails the read.
- The binary reader's decode budget (`MAX_DECODED`) becomes four times the input's length, not of `MAX_PLIST`, so a
  64 MiB file is bounded the same way.
- `fresher-system`: `bundle.rs`, `installs.rs`, `launch_agents.rs`, `macos_version.rs` import from
  `fresher_core::plist`; `mod plist;` leaves `lib.rs`. The test writer stays the core's (`#[cfg(test)]`); the system's
  tests that wrote binary receipts or a binary launch agent with `dict_of_strings` write the XML form instead, or a
  small binary file as a byte constant in the test (the binary form itself is now the core's to test).
- `docs/architecture/README.md`: the `fresher-system` row says its readers use the core's property-list reader; the
  `fresher-core` row names `plist`.

## Interfaces

Produces `fresher_core::plist::{read_strings, read_values, PlistValue, PlistError, MAX_PLIST}` for 01/02.

## Checks

- Every moved test passes in `fresher-core` (`cargo nextest run -p fresher-core plist`), `fresher-system`'s tests
  pass unchanged in what they check (`cargo nextest run -p fresher-system`).
- New tests in `crates/core/src/plist/tests.rs`, negative first:
  - negative: a `<date>` with a time zone offset, without seconds, with fractions, with letters, month 13, day 32,
    February 29 of a year that is not leap, before 1970, an empty `<date/>`; a binary date that is NaN, infinite,
    before 1970; each drops its key and keeps the other entries; `read_values` above its `limit` is `TooLarge`;
    `read_strings` never returns a date.
  - positive: an XML and a binary dictionary with a string and a date give both, the date as seconds since the epoch
    (2001-01-01T00:00:00Z is 978307200, 2024-02-29T12:00:00Z checked); a `<date>` nested in a skipped dictionary is
    not returned; a large skipped `<data>` before the wanted keys does not stop the read.
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt`, the crate guard.
