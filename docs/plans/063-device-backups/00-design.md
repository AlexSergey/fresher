# 063 — Design: iPhone and iPad backups

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** core, system, modules, testing,
sandbox, e2e, app/tauri, docs

## Intent

The user (2026-12-09, translated): "take the backups (but I have none on my Mac)". Finder keeps local backups of
iPhones and iPads in `~/Library/Application Support/MobileSync/Backup`, one folder per device, often tens of gigabytes
each, and nothing on the Mac says whose a folder is or how old it is. The idea: [iPhone and iPad
backups](../../ideas/device-backups.md).

## Goals

- A new module `device-backups` in the existing group **Files** ("Your files") with one category,
  `device-backups.local-backups`: one finding per backup folder, titled by the device's name, with its model, the date
  of the backup and its size.
- Danger level **High**; nothing is ticked for the user (as for every item since plan 042); to the Trash like every
  other finding.
- A backup changed within the days set in Settings (30 by default) is held back, so it lands in Suggestions' "Held
  back for now" (plan [061](../061-suggestions/readme.md)), not in the card.
- A backup whose description cannot be read is not claimed: a left-out line "could not tell" on Suggestions.
- Without Full Disk Access the category is limited and says so (plan [006](../006-permissions/readme.md)).
- Fixtures built from the publicly described format of a backup; the catalogue, the changelog and the test cases say
  it was not yet checked on a real backup.

## Non-goals

- Reading a backup's contents (`Manifest.db`, the hashed files, photos, messages) or decrypting anything.
- iCloud backups (they are not on the Mac).
- Marking the device the Mac still syncs with ("your current phone"): an open question of the idea, left there.
- A new icon, a new group or any change to the UI: the module uses the existing `CategoryIcon::Device` and the screens
  render it as they render every module.

## The format, as read

A local backup is a folder `~/Library/Application Support/MobileSync/Backup/<id>`: `<id>` is the device's identifier
(40 hex digits, or `00008110-001A2B3C4D5E801E` on newer devices), with `-YYYYMMDD-HHMMSS` appended for a backup Finder
archived. Inside: `Info.plist`, `Manifest.plist`, `Manifest.db`, `Status.plist` and 256 folders `00`..`ff` of files
named by hash.

- **`Info.plist`** (XML) is the description: among many keys, `Device Name` and `Display Name` (the name the user
  gave the device), `Product Type` (`iPhone14,5`), `Product Name` (`iPhone 13`, absent in some versions), `Last
  Backup Date` (a `<date>`, UTC). It also holds the phone number, IMEI, serial number and the apps' icons and metadata
  as `<data>`, so it can weigh several megabytes.
- **`Manifest.plist`** (binary) says whether the backup is encrypted and holds its key bag. It is the backup's
  signature here: it must be present, and it is **never opened**.
- **`Status.plist`** (binary, small) holds the state of the last snapshot. It is **not read**: what it would tell (a
  backup being made now) the time row already covers, since a backup being written changed in the last minutes.

The module opens only `Info.plist` and keeps only five keys of it: `Display Name`, `Device Name`, `Product Name`,
`Product Type`, `Last Backup Date`. Every other value, the phone number and the serial first, is dropped by the core
before the module sees it.

## The design

### Core: the property-list reader moves to the core and reads dates

- The reader of a property list's top-level dictionary, today `fresher-system`'s private `plist` module (XML and
  binary `bplist00`, strings only), moves to `fresher-core` as `fresher_core::plist`: pure parsing of bytes, no I/O,
  so the core may hold it. `fresher-system` (bundles, receipts, launch agents, the macOS version) calls it from there;
  its behaviour for them does not change (`read_strings`, 1 MiB at most).
- It learns one more value kind: `read_values(bytes, limit) -> BTreeMap<String, PlistValue>`, `PlistValue::Text` or
  `PlistValue::Date(Timestamp)`. A `<date>` in the XML form is read only as `YYYY-MM-DDTHH:MM:SSZ`; a binary date
  (marker `0x33`, a big-endian `f64` of seconds since 2001-01-01 UTC) only when finite and not before 1970. Anything
  else drops its entry, as an undecodable string does today. Every other kind (numbers, booleans, data, arrays,
  nested dictionaries) is still skipped.
- `SystemFacts::property_list(folder, name, keys) -> PropertyList` reads one file a module's matches showed through
  the existing `SmallFiles` port (one bounded no-follow read, a regular file only; no new port, so no composition
  root changes) up to `PROPERTY_LIST_LIMIT` (64 MiB), and returns only the asked `keys`:
  `Values(BTreeMap<String, PlistValue>)`, `Missing`, `NotAFile`, `TooLong`, `Malformed` or `Unreadable`. Read anew at
  each call; the bytes and the values are never logged or kept in the scan cache (the file tree only) by the core.
  Only the name, model and date reach a finding's title and reason; the cleanup journal keeps those of a removed
  backup, as it keeps every removed item's path and reason. Every other value never leaves the core.

### The module `device-backups`

```
modules/device-backups/
├── Cargo.toml          fresher-module-device-backups; fresher-core, thiserror
├── locales/en.json     every text, keys `device-backups.…`
├── src/lib.rs          descriptor, interest, Module (on_match gathers, finish decides)
├── src/description.rs  the device's name, model and backup date from Info.plist's values
├── src/decide.rs       the decision table, pure
└── tests/              contract.rs, fixtures.rs
```

- **Descriptor:** id `device-backups`, `ModuleGroup::Files`, one category `device-backups.local-backups` at
  `DangerLevel::High`, `CategoryIcon::Device`, `Need::sees_more(Capability::AllFiles)`. One setting,
  `device-backups.older-than-days`: `DaySetting::new("older-than-days", 30, 3650, 30)`, never below 30 days.
- **Interest:** `Pattern::Under(KnownFolder::AppSupport, "MobileSync/Backup/*")`, `Claim::Whole`, holding
  `Info.plist` and `Manifest.plist`. `MobileSync` and `Backup` themselves are never claimed, and `Application
  Support` is a protected folder of the cleaner anyway.
- **When it reads:** `on_match` only gathers the match; `finish` decides each, and reads `Info.plist` only for a
  folder that passed every cheaper row, so the walk is never slowed by a read.
- **The decision table** (`decide.rs`), each backup folder once, the time row last as in every module since 061:

| #   | Row                                                                                     | Verdict                                  |
| --- | --------------------------------------------------------------------------------------- | ---------------------------------------- |
| 0   | not a folder (a file such as `.DS_Store`, a link, a socket)                             | not claimed, nothing said                |
| 1   | not read in full (`inside.complete` false), or `Info.plist` or `Manifest.plist` missing | left out, `cannot-tell` (needs a step)   |
| 2   | a socket, a pipe or a device inside (`inside.special`)                                  | left out, `special` (kept for good)      |
| 3   | an entry inside not the user's, locked or the system's (`inside.foreign`)               | left out, `not-yours` (administrator)    |
| 4   | `Info.plist` not read, or it lacks a name, a model or a valid `Last Backup Date`        | left out, `cannot-tell` (needs a step)   |
| 5   | the newest change inside unknown or in the future                                       | left out, `recent`                       |
| 6   | the newest change inside within the days                                                | held finding (`Hold::Recent`), at High   |
| 7   | otherwise                                                                               | offered, at High                         |

- **The description** (`description.rs`): the name is `Display Name`, else `Device Name`; the model is `Product
  Name`, else `Product Type` as it is (`iPhone14,5`: no table of models, which would age); the date is `Last Backup
  Date`. All three are needed; an empty or whitespace-only name or model counts as missing. The date shown is the
  backup's own; the time row uses the newest change the walk saw inside, which also covers a backup Finder is writing
  now.
- **The finding:** identity the folder's name (the device's id); subject the folder; sizes the walk's; title
  `device-backups.title` = `{device}`; reason `device-backups.reason` with `{model}` and `{date}` (`TextArg::Date`);
  removal `MoveToTrash` of the folder; `unchanged_since(newest change inside)`, so the cleaner skips a backup that
  changed after the scan. A held one is `.held(Hold::Recent, newest)`.
- **Encrypted backups** are listed like the others: `Info.plist` is not encrypted, and the module never opens
  `Manifest.plist`, so it neither knows nor says which backups are.
- **A left-out line** carries the folder's path, its size and the title its finding would have had: the device's name
  when `Info.plist` gave one, else the folder's name (`device-backups.title-unknown` = `Backup {id}`).
- **Logging:** only the reason of a failed read, never a path, a name or a value.

### Texts (`locales/en.json`)

| Key                                             | Text                                                                                                                                                                                                                                 |
| ----------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `device-backups.local-backups.name`             | iPhone and iPad backups                                                                                                                                                                                                              |
| `device-backups.local-backups.line`             | Backups Finder made of your devices                                                                                                                                                                                                  |
| `device-backups.local-backups.what`             | Copies of an iPhone's or iPad's photos, messages, settings and app data that Finder (iTunes on older macOS) saved on this Mac.                                                                                                       |
| `device-backups.local-backups.made-by`          | Finder, when you back up a device connected to this Mac.                                                                                                                                                                              |
| `device-backups.local-backups.if-removed`       | The backup goes to the Trash. It may be the only copy of that device's photos and messages: once you empty the Trash, you cannot restore the device from it. A backup in iCloud is a separate copy and is not touched.            |
| `device-backups.local-backups.comes-back`       | Only when you back up that device to this Mac again.                                                                                                                                                                                 |
| `device-backups.enabled.label`                  | iPhone and iPad backups                                                                                                                                                                                                              |
| `device-backups.enabled.description`            | Finds backups of iPhones and iPads that Finder keeps on this Mac, with each device's name and backup date. Backups in iCloud are not touched.                                                                                        |
| `device-backups.older-than-days.label`          | Offer backups unchanged for                                                                                                                                                                                                          |
| `device-backups.older-than-days.description`    | A backup made or changed more recently is held back. It cannot be set below 30 days.                                                                                                                                                 |
| `device-backups.title`                          | {device}                                                                                                                                                                                                                             |
| `device-backups.title-unknown`                  | Backup {id}                                                                                                                                                                                                                          |
| `device-backups.reason`                         | A backup of {model}, made {date}. It may be the only copy of this device's photos and messages.                                                                                                                                     |
| `device-backups.left-out.cannot-tell`           | Fresher could not read this backup's description, so it cannot tell whose it is. Look at it in Finder: select your device, then Manage Backups.                                                                                     |
| `device-backups.left-out.cannot-tell.step`      | Check this backup in Finder to free {size}                                                                                                                                                                                           |
| `device-backups.left-out.special`               | A running program may be using it, so it is kept.                                                                                                                                                                                    |
| `device-backups.left-out.not-yours`             | Some of it belongs to macOS or another user, or is locked, so only an administrator can remove it.                                                                                                                                  |
| `device-backups.left-out.recent`                | Made or changed within the days set in Settings. A scan after those days offers it.                                                                                                                                                  |

Kinds (`with_kinds`): `special` kept for good, `not-yours` needs an administrator, `recent` recent, `cannot-tell`
needs a step.

### Full Disk Access

macOS refuses `MobileSync` without Full Disk Access and does not prompt (like Mail and Messages, which plan 061 reads
the same way), so the folder is not added to the guarded places' table. Without the permission the walk cannot list
`Backup`: nothing is matched, the category is `Limited` (its `sees_more` need), and the scan's coverage counts the
folder as unread for Full Disk Access, which Suggestions shows as the step "Turn on Full Disk Access". In sandbox mode
Full Disk Access is `Unknown`, so the category is limited there too and still reads the sandbox's home.

### Fixtures, from the format

- `fixtures/homes/device-backups-*.toml`, negative homes first: a file and a link beside the backups, a backup-shaped
  folder outside `Backup`, a folder without `Info.plist`, one without `Manifest.plist`, an `Info.plist` that is not a
  property list, one without a name, without a model, without a date or with a date in another form, an `Info.plist`
  that is a link; then a backup changed lately (held), and the offered ones: an iPhone with every key, an iPad with
  only `Device Name` and `Product Type`, an archived backup's folder, an "encrypted" backup (its `Manifest.plist` text
  says `IsEncrypted` true, which nothing reads). Every `Info.plist` is XML text in the `text` of a file, holds decoy
  keys (`Phone Number`, `IMEI`, `Serial Number` with made-up values) and an `Applications` dictionary with `<data>`,
  and every value is invented. The hashed folders hold a few files with stated sizes.
- The binary form of `Info.plist` is covered by the core's reader tests, not by fixture homes.
- The golden report `fixtures/golden/device-backups.json` holds no decoy value.

### The honest note

No backup exists on the user's Mac, so the module is built and tested on fixtures made from the format as described
above. The catalogue page, the changelog line and the test case say it was not yet checked on a real backup, and the
first tester with one is asked to compare what Fresher shows with Finder's Manage Backups. The check stays open in
the conclusions until then.

### Schedule and conflicts

Built on 2026-12-11..12 by subagents in parallel with plan 062 (another worktree), released in 0.4.0 on 2026-12-13;
if it is not ready, 0.4.0 ships without it. To stay out of 062's way it touches its own module, its fixtures and docs,
the core's new `plist` module and fact (new files, plus a line each in `crates/core/src/lib.rs` and
`system/mod.rs`), `fresher-system`'s imports, and one row each in `app/tauri/src/compose.rs`, `app/tauri/Cargo.toml`
and `app/tauri/tests/sandboxes.rs`. Shared docs (`changelog.md`, `categories/README.md`, `testing.md`) get appended
rows only; the priority table of [`../README.md`](../README.md) is synced when the plan is merged.

## Plans

See [`readme.md`](./readme.md).

## Open questions

None.

## Decisions

- 2026-12-10, the user: the draft is approved with the agent's calls above as they are (translated: "yes, I approve
  both"). The module goes into the existing group **Files** ("files you downloaded or keep yourself"); no new group
  for one category. Built on 2026-12-11..12 in parallel with 062, released in 0.4.0 on 2026-12-13; if it is not
  ready, 0.4.0 ships without it.
- Settled with the draft (the user, 2026-12-09..10): one category, danger High, never ticked by default, to the Trash
  like everything else; no reading of a backup's contents, no decryption, no iCloud backups; fixtures built from the
  format, since the user has no backup.

## Agent's calls (to check)

The draft's four calls stand as approved (not checked on a real backup; held back when changed in the last 30 days;
encrypted backups listed like the others; parallel with 062). This design adds:

1. **The plist reader moves to `fresher-core`** and learns dates, and the core gets `SystemFacts::property_list`
   through the existing `SmallFiles` port: a module may depend only on the core, the reader exists already, and a new
   port would touch 37 composition sites. No new dependency.
2. **Only `Info.plist` is opened**; `Manifest.plist` must be present but is never opened (it holds the encryption key
   bag), and `Status.plist` is neither needed nor read (the time row covers a backup being made). The draft named all
   three as the description files.
3. **Name, model and date are all required**, else "could not tell"; the model is `Product Name` or the raw `Product
   Type`, with no table of model names.
4. **`sees_more(AllFiles)`, not `required`**: the category runs, limited, without Full Disk Access (and in sandbox
   mode, where that access is always `Unknown`), and the coverage's step says what to turn on. It is the first module
   to declare a `SeesMore` need. `MobileSync` is not added to the guarded places, as Mail and Messages are not.
5. **The setting `device-backups.older-than-days`** defaults to 30 and cannot go below 30.
6. **64 MiB** is the most of `Info.plist` read (an `Info.plist` carries the apps' icons); larger is "could not tell".
7. **The time row uses the newest change inside the folder**, not `Last Backup Date`, which is only shown.
