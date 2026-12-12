# 063 — iPhone and iPad backups

**Status:** ✔️ done · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** core, system, modules, testing,
sandbox, e2e, app/tauri, docs

Drafted on 2026-12-09 from the idea [iPhone and iPad backups](../../ideas/device-backups.md). The user (2026-12-09,
translated): "take the backups (but I have none on my Mac)". The detailed design and its steps followed on
2026-12-10.

## Goals

- A new module `device-backups` (group Files: files the user keeps), one category: local backups
  in `~/Library/Application Support/MobileSync/Backup`, one finding per backup with the device's name and model, the
  backup's date and size, read from the backup's own description files (`Info.plist`, `Manifest.plist`, `Status.plist`).
- Danger level **High**, never ticked by default. The description: a backup may be the only copy of a phone's photos
  and messages; a backup in iCloud is a separate copy this does not touch. To the Trash like everything else.
- A backup whose description cannot be read is not claimed (rule 1 of [`../../rules.md`](../../rules.md)); it is a
  left-out line "could not tell".
- The folder needs Full Disk Access; without it the category is limited and says so (plan
  [006](../006-permissions/readme.md)).
- The catalogue page in [`../../categories/`](../../categories/README.md), a case file
  `fixtures/sandboxes/device-backups.toml`, fixtures built from the documented format.

## Non-goals

- Reading a backup's contents (photos, messages) or decrypting anything.
- iCloud backups.

## Plans

The design: [`00-design.md`](./00-design.md).

| #   | Plan                                                                                          | Status      | Modules                            |
| --- | --------------------------------------------------------------------------------------------- | ----------- | ---------------------------------- |
| 01  | [Property lists in the core](./01-property-lists/readme.md)                                   | ✔️ done | core, system, docs                 |
| 02  | [The module device-backups](./02-module/readme.md)                                            | ✔️ done | modules, testing, docs             |
| 03  | [Registration, the case file, the e2e, the docs and the walk](./03-finish/readme.md)          | ✔️ done | app/tauri, sandbox, e2e, docs      |

Eight steps, in waves that subagents can run in parallel:

1. [01/01](./01-property-lists/01-reader-in-core.md) the reader in the core ∥ [02/01](./02-module/01-crate-and-texts.md)
   the crate, texts and catalogue page.
2. [01/02](./01-property-lists/02-property-list-fact.md) `SystemFacts::property_list` ∥
   [02/02](./02-module/02-decision-table.md) the decision table.
3. [02/03](./02-module/03-reading-and-report.md) reading `Info.plist`, the report, the fixture homes.
4. [03/01](./03-finish/01-registration-and-case-file.md) registration and the case file.
5. [03/02](./03-finish/02-e2e.md) the e2e ∥ [03/03](./03-finish/03-docs-and-walk.md) the docs; then the user's walk,
   `npm run dev:sandbox -- device-backups`.

## Agent's calls (to check)

1. No real backup on the user's Mac: the module is built and tested on fixtures made from the documented file format;
   the release note and the catalogue say it was not yet checked on a real backup, and the first tester with one is
   asked to look. The check stays open in the conclusions until then.
2. A backup modified in the last 30 days (the Settings window for recent items) is held back for now, so it lands in
   Suggestions' "Held back" ([061](../061-suggestions/readme.md)), not in the card.
3. Encrypted backups are listed like the others: their description files are readable without the password.
4. Parallel with 061 and 062: it touches only a new module, its fixtures and docs, plus one row in the module
   registry.

The design adds seven calls of its own (the reader moves to the core, only `Info.plist` is opened, name, model and
date required, a `SeesMore` need, the setting's floor of 30 days, a 64 MiB read limit, the time row on the newest
change inside): [`00-design.md`](./00-design.md), "Agent's calls".

## Decisions

- 2026-12-10, the user: the draft is approved with the agent's calls above as they are (translated: "yes, I approve
  both"). The module goes into the existing group **Files** ("files you downloaded or keep yourself"); no new group
  for one category. Built on 2026-12-11..12 in parallel with 062, released in 0.4.0 on 2026-12-13; if it is not
  ready, 0.4.0 ships without it.

## Conclusions

**Built on 2026-12-10** on `feat/063-device-backups`, step by step, each reviewed. **Done on 2026-12-12, after
the user's walk** (translated: "I checked all the cases, everything works, no remarks"). The check on a real backup
(DB-04) was closed the same day, not run: the user has no iPhone.

What was built, per step:

- 01/01 `1dbb0748 refactor(core): move the property-list reader to the core and read dates`: the reader lives in
  `fresher-core` and reads dates.
- 01/02 `31ff68b6 feat(core): read the asked keys of a property list through the system facts`:
  `SystemFacts::property_list`, only the asked keys, a 64 MiB read limit.
- 02/01 `b781d776 feat(modules): add the device-backups module with its descriptor, texts and catalogue page`.
- 02/01 tests `f6426fc2 test(modules): walk a fixture tree to check what the device-backups interest matches` and
  `f9c8e178 test(modules): check the device-backups claim and held files again`.
- 02/02 `542c961c feat(modules): add the device-backups decision table and description`.
- 02/03 `9d6818ef feat(modules): read the backups' descriptions and report device backups`, with the fixture homes and
  their goldens, and `16cd7eef fix(modules): keep the model and date in a held device backup's reason`.
- 03/01 `950682c1 feat(app): register the device-backups module with its case file and golden`: the registry row,
  `fixtures/sandboxes/device-backups.toml`.
- 03/02 `0614acb4 test(e2e): device backups end to end`: `crates/e2e/tests/device_backups.rs` over
  `fixtures/homes/device-backups-flow.toml`.
- 03/03 the docs: the case-file paragraph in [`testing.md`](../../testing.md), the cases
  [`device-backups.md`](../../test-cases/device-backups.md), the changelog line, the idea's status, and the
  `thiserror` row of [`dependencies.md`](../../dependencies.md) now naming `module-device-backups`.

**The user's walk** (done on 2026-12-12): `npm run dev:sandbox -- device-backups` and every checkbox of
`sandbox/device-backups/EXPECTED.md`, negatives first (DB-01), then DB-02 (a Mac without a backup) and DB-03 (a Mac
without Full Disk Access), in [`../../test-cases/device-backups.md`](../../test-cases/device-backups.md).
**DB-04, the check on a real backup, is closed without a run** (the user, 2026-12-12: no iPhone to check with): no real backup has been seen, the module is built from the
published format, and the release note and the catalogue say so.

The controller's rulings during the build:

- A held backup keeps the reason text with its model and date (`device-backups.reason`). The recent left-out text is
  only for a backup whose newest change is unknown or in the future. Why: on Suggestions the user needs the model, the
  date and the only-copy warning to judge a held backup.
- The design's sentence "keeps only four keys" listed five keys. The module keeps five (`Display Name`, `Device Name`,
  `Product Name`, `Product Type`, `Last Backup Date`); the design now says "five".
- A failed description is logged once per backup, with its reason only, never a path, a name or a value.
- The left-out fixture home also covers the special, not-yours and recent reasons, so every declared reason is given by
  a fixture run.
- The e2e flow registers only `device-backups`, since no other module reads `MobileSync`, and it has its own flow home
  `fixtures/homes/device-backups-flow.toml`.
- A review found a gap fixed here: the `thiserror` row of `docs/dependencies.md` did not list `module-device-backups`.
- The final review: the privacy rule said the values are never stored, but the cleanup journal keeps a removed
  backup's title and reason (name, model, date), as it keeps every removed item's path and reason for History and put
  back. The behaviour stays; the rule now says what the code does: the values are never logged or kept in the scan
  cache, and the phone number, IMEI, serial number and every other value never leave the core.
- The final review: the binary reader's decode budget is four times the read's limit (4 MiB for the system's readers,
  as before the move; 256 MiB for `property_list`), not four times the input's length, which had changed the system's
  behaviour for small lists with shared strings.
- The final fix wave (`931ebc72`, `771db694`, `922c5f5c`): the budget fix with its tests, the 30-day floor's test that
  now fails without the floor, the privacy wording, a shorter catalogue example, and `thiserror` dropped from
  `fresher-system`, which no longer uses it.
