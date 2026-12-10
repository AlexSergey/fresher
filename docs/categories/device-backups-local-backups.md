# iPhone and iPad backups

**Danger level:** High · **Rule:** none (the module's code, `modules/device-backups`) · **Since:** 0.4.0

**Example:** `…/MobileSync/Backup/…`, the backup of "Anna's iPhone"

## What it is

Copies of an iPhone's or iPad's photos, messages, settings and app data that Finder (iTunes on older macOS) saved on
this Mac. Made by Finder, when you back up a device connected to this Mac. One finding per backup, titled by the
device's name, with its model, the date of its backup and its size.

## Where it lives

`~/Library/Application Support/MobileSync/Backup/<id>`, one folder per device; Finder adds `-YYYYMMDD-HHMMSS` to the
folder of a backup it archived. `MobileSync` and `Backup` themselves are never claimed.

## What happens if you remove it

The backup goes to the Trash. It may be the only copy of that device's photos and messages: once you empty the Trash,
you cannot restore the device from it. A backup in iCloud is a separate copy and is not touched. It comes back only
when you back up that device to this Mac again.

## How the app decides

The module `device-backups` (code, `modules/device-backups`). It opens only the backup's `Info.plist` and keeps only the
device's name (`Display Name`, else `Device Name`), its model (`Product Name`, else `Product Type` as it is) and the
`Last Backup Date`; every other value in it, such as the phone number and the serial number, is dropped before the
module sees it. The name, model and date appear in the finding's title and reason, so the cleanup journal keeps them for
a removed backup (History, put back), as it keeps every removed item's path and reason. It never opens `Manifest.plist`
(it must only be present), `Status.plist`, `Manifest.db` or any backed-up file, and it neither knows nor says whether a
backup is encrypted. Each backup folder is decided once, in order:

- not a folder (a file such as `.DS_Store`, a link): not claimed;
- not read in full, or `Info.plist` or `Manifest.plist` missing: left out, `cannot-tell` (look at it in Finder, Manage
  Backups);
- a socket, a pipe or a device inside: left out, `special`, kept;
- something inside that is not yours, is locked or is the system's: left out, `not-yours`, only an administrator can
  remove it;
- `Info.plist` unreadable, or without a name, a model or a valid backup date: left out, `cannot-tell`;
- the newest change inside unknown or in the future: left out, `recent`;
- the newest change inside within the days set in Settings (30 by default, never fewer): held back, shown on
  Suggestions under "Held back for now", never in the category's card or its total;
- otherwise **offered**, at High; nothing is ticked, and the folder goes to the Trash only if nothing inside changed
  after the scan.

Without Full Disk Access macOS refuses `MobileSync`: the category is limited, and the scan's coverage says so, with the
step "Turn on Full Disk Access".

Built from the published format of a backup and not yet checked on a real one; if you have one, tell us what Fresher
shows.
