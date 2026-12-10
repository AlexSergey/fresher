# 063/02/03 — Reading Info.plist, the report and the fixture homes

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** modules, testing, docs

## What

- `src/lib.rs`:
  - a `Gathered` (a `Mutex<Vec<Match>>`-like holder, as `downloads`' and `user-data`'s) that `on_match` fills with
    each match of the interest and `finish` takes, checking `cx.cancel()`.
  - `finish`: for each gathered backup, in path order: `decide::shape`; then, only for a folder that passed it,
    `cx.system().property_list(&folder, "Info.plist", &INFO_KEYS)` → `Description::from_values` (any other
    `PropertyList` answer is no description, logged once by its reason only); then `decide::time` with
    `Scan { now: Timestamp::from_system_time(cx.clock().now()), days: OLDER_THAN.days(cx.settings()) }`.
  - The report: `Offered` → `NewFinding::new(category, folder name, Subject::Path(folder), sizes, title, reason,
    Removal::MoveToTrash)` `.unchanged_since(newest)`; `Held` → the same `.held(Hold::Recent, newest)`; `LeftOut` →
    `out.left_out(LeftOutItem { category, reason, sizes, path, title, subject: None })`, titled by the device's name
    when the description was read, else `device-backups.title-unknown` with the folder's name. The reason text:
    `device-backups.reason` with `model` (`TextArg::Text`) and `date` (`TextArg::Date(made)`).
- Fixture homes `fixtures/homes/device-backups-not-claimed.toml`, `-left-out.toml`, `-held.toml`, `-offered.toml`, as
  the design's "Fixtures" lists them: `Info.plist` as XML `text` with invented values, decoy keys (`Phone Number`,
  `IMEI`, `Serial Number`) and an `Applications` dictionary with `<data>`; `Manifest.plist`, `Status.plist` and
  `Manifest.db` as small files; hashed folders `00/`, `3d/`, `ff/` with files of stated sizes; ages through `age` and
  `changed`. Folder names: a 40-hex id, a `00008110-…` id, an archived `<id>-20250301-101500`.
- `tests/fixtures.rs` and `tests/contract.rs` (all homes): `assert_texts_used`, `check_removals_matched` empty, the
  golden `fixtures/golden/device-backups.json` (`UPDATE_GOLDEN=1`, reviewed: no decoy value, no phone number).
- `docs/architecture/modules.md`: `device-backups` named as the example of a module that reads a property list's
  keys; `docs/architecture/README.md`: the module in the `fresher-module-<id>` row.

## Interfaces

Produces the working module for 03/01.

## Checks

`tests/fixtures.rs`, negative homes first:

- negative: the `.DS_Store` file, the link to a backup elsewhere and the backup-shaped folder under `MobileSync/Other`
  are not claimed (no finding, no left-out); each unreadable description is one `cannot-tell` left-out with the
  folder's path, size and title; an `Info.plist` that is a link is `cannot-tell` and the target is never read; no
  finding, left-out or golden text contains a decoy value.
- held: a backup changed 3 days ago is a finding with `hold() == Some(Hold::Recent)`, danger High, in no category
  total; a settings file asking for 7 days does not offer it (the setting never goes below 30).
- positive: the iPhone backup 40 days old is offered at High, titled "Test iPhone", reason with "iPhone 13" and its
  date, `MoveToTrash` of the folder, `changed_after` its newest change; the iPad backup with only `Device Name` and
  `Product Type` is offered titled by its device name with `iPad13,1`; the archived backup and the "encrypted" one
  are offered like the others.
- The contract test over every home; `cargo nextest run -p fresher-module-device-backups`, clippy, fmt.
