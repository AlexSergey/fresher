# 063/03/01 — Registration and the case file device-backups.toml

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** app/tauri, sandbox, fixtures

## What

- `app/tauri/Cargo.toml`: `fresher-module-device-backups = { path = "../../modules/device-backups" }`.
- `app/tauri/src/compose.rs`: a `ComposeError::DeviceBackups(#[from] DeviceBackupsError)` variant and one line in
  `modules()`, after `downloads` (the Files group together): `Box::new(fresher_module_device_backups::DeviceBackupsModule::new()?)`.
- `fixtures/sandboxes/device-backups.toml`, `module = "device-backups"`, its header comment saying the backups are
  built from the published format and not checked on a real one. Every `Info.plist` an XML `text` with invented
  values. Negative cases first:
  1. a `.DS_Store` beside the backups and a backup-shaped folder under `MobileSync/Other` are never claimed;
  2. a folder without `Info.plist` is left out (`[[case.left-out]]`, `device-backups.left-out.cannot-tell`, 1 item);
  3. an `Info.plist` without `Last Backup Date` is left out (`cannot-tell`, 1 item);
  4. a backup changed 3 days ago is held back (`[[case.held]]`, 1 item).
  Then the positive cases, each `[case.expect]` with `category = "device-backups.local-backups"`, `danger = "high"`,
  `after-cleanup = "in-trash"`:
  5. an old iPhone backup (40 days) goes to the Trash;
  6. an "encrypted" iPad backup goes like any other;
  7. an archived backup (its folder named with the date) goes too.
- `app/tauri/tests/sandboxes.rs`: the line `device_backups => "device-backups"`; the golden
  `fixtures/golden/sandbox-device-backups.json` written with `UPDATE_GOLDEN=1` and reviewed (no decoy value).
- `npm run sandbox -- device-backups` writes `sandbox/device-backups/` with its `EXPECTED.md` (generated from the
  case file: one checkbox per case, negatives first); the names stay apart from every other case file's, so
  `npm run sandbox -- all` leaves none out.

## Interfaces

Produces the registered module and the case file for 02 and 03.

## Checks

- `cargo nextest run -p fresher-app --test sandboxes` (every case file has a test, every registered module has a case
  file, the device-backups autotest passes and matches its golden); `npm run sandbox -- device-backups` then
  `npm run sandbox -- all` write without leaving the file out; `cargo nextest run -p fresher-sandbox`.
- `cargo nextest run -p fresher-app` (the composition's tests), clippy, fmt.
