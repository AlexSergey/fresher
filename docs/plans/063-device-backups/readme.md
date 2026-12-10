# 063 — iPhone and iPad backups

**Status:** ✅ approved · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** core, modules, testing, sandbox, e2e,
docs

Drafted on 2026-12-09 from the idea [iPhone and iPad backups](../../ideas/device-backups.md). The user (2026-12-09,
translated): "take the backups (but I have none on my Mac)". A draft in one file.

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

## Agent's calls (to check)

1. No real backup on the user's Mac: the module is built and tested on fixtures made from the documented file format;
   the release note and the catalogue say it was not yet checked on a real backup, and the first tester with one is
   asked to look. The check stays open in the conclusions until then.
2. A backup modified in the last 30 days (the Settings window for recent items) is held back for now, so it lands in
   Suggestions' "Held back" ([061](../061-suggestions/readme.md)), not in the card.
3. Encrypted backups are listed like the others: their description files are readable without the password.
4. Parallel with 061 and 062: it touches only a new module, its fixtures and docs, plus one row in the module
   registry.

## Decisions

- 2026-12-10, the user: the draft is approved with the agent's calls above as they are (translated: "yes, I approve
  both"). The module goes into the existing group **Files** ("files you downloaded or keep yourself"); no new group
  for one category. Built on 2026-12-11..12 in parallel with 062, released in 0.4.0 on 2026-12-13; if it is not
  ready, 0.4.0 ships without it.
