# iPhone and iPad backups

**Since:** 2026-12-09 · **Plan:** taken by plan [063](../plans/063-device-backups/readme.md), for 0.4.0 (marking the current phone stays an idea)

## Problem

Finder keeps local backups of iPhones and iPads in `~/Library/Application Support/MobileSync/Backup`, one folder per
device, often tens of gigabytes each. A backup of a phone sold years ago stays forever, and nothing on the Mac says
whose it is or how old it is. [`system-data-analyzer.md`](./system-data-analyzer.md) links to such a category, but none
exists.

## Direction

- One finding per backup: the device's name and model, the date of the backup and its size, read from the backup's own
  description files; a backup whose description cannot be read is not claimed.
- Danger level **High** and never ticked: a backup may be the only copy of a phone's photos and messages. The
  description says so and says that a backup in iCloud is a separate copy this does not touch.
- Removed to the Trash like everything else; reading the folder needs Full Disk Access, and without it the category
  says what access it needs instead of showing nothing.

Open questions:

- Show the device that the Mac still syncs with differently ("your current phone") from devices not seen for a year?
- Encrypted backups: their description is still readable; check on a real one.
