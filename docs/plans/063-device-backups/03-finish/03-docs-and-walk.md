# 063/03/03 — The docs, the release note and the user's walk

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** docs

## What

- `docs/testing.md`, "Sandboxes", the case files: a paragraph for `device-backups.toml` (what is never claimed, what
  is left out and held, what goes to the Trash, built from the format).
- `docs/test-cases/device-backups.md` and its row in `docs/test-cases/README.md`: DB-01 the sandbox walk; DB-02 a real
  Mac without a backup (nothing shown, no error, no step); DB-03 a real Mac without Full Disk Access (the step "Turn
  on Full Disk Access", nothing read); DB-04, open until a tester has one: a real backup, its name, model, date and
  size compared with Finder's Manage Backups, an encrypted one listed, moved to the Trash and put back.
- `docs/changelog.md`, `[Unreleased]`, "What Fresher finds": **iPhone and iPad backups** that Finder keeps on your Mac
  are listed one per device, with its name, model, the date of the backup and its size, at "Only if you are sure";
  nothing is ticked for you, and backups in iCloud are not touched. Built from the published format and not yet
  checked on a real backup: if you have one, tell us what Fresher shows.
- `docs/ideas/device-backups.md` and its row in `docs/ideas/README.md`: taken by plan 063 (marking the current phone
  stays an idea).
- The plan's readme and `00-design.md`: statuses, the conclusions (what was built, the agent's rulings during the
  build, the real-backup check open); the priority table of `docs/plans/README.md` synced (status, modules) when the
  branch is merged.

## Interfaces

Produces the conclusions.

## Checks

- The docs guards of the hooks (links, English, no product names); `npm run pre-push` before the merge.
- **The user's walk:** `npm run dev:sandbox -- device-backups`, every checkbox of `sandbox/device-backups/EXPECTED.md`
  by hand, negatives first: the left-out lines and the held row on Suggestions, the backups' titles, models and dates
  on Clean up, nothing ticked, the High tick in the confirmation, the Trash and put back. The real-backup check (DB-04)
  stays open in the conclusions.
