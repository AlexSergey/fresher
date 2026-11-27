# More of the uninstall: system-wide files, other names, package managers

**Agreed:** 2026-11-22, by the user's delegation of plan [036](../plans/036-uninstall/readme.md); extended
2026-11-27 by plan [045](../plans/045-uninstall-everything/readme.md) ·
**Due at:** when the user asks for it after the first release

## What is postponed

Plan 036 moves an app's bundle and the files of the user's `~/Library` named by its bundle id. Postponed:

| Part | Why not in plan 036 | What doing it needs |
| ---- | ------------------- | ------------------- |
| An app's system-wide files: `/Library/LaunchDaemons`, `/Library/PrivilegedHelperTools`, `/Library/Application Support/<id>` | they need an administrator, and the app never elevates ([`../restrictions/deletion-safety.md`](../restrictions/deletion-safety.md)) | shown on the app's page with their sizes and "needs an administrator", never offered; the user removes them in Finder; a place each in the footprint table |
| Files kept under the app's name rather than its id (`Application Support/Editor`) | the rules tie a folder to an app by id only, and a name can be another app's | a table of names to ids, the same one [`installed-app-caches-more-places.md`](./installed-app-caches-more-places.md) needs, each row checked on a real install |
| Package managers beyond Homebrew casks, and running their own uninstall command | only the cask link is read, and Fresher runs no command that removes anything | a reader per manager, and a decision on whether Fresher may run a manager's uninstall for the user (today it shows the command to copy) |
| Watch mode's growing apps | plan [010](../plans/010-history/readme.md) is not built | the history compares the Apps list's numbers when it is built |

## Files kept under the app's name, left out of "everything" (plan 045)

Plan 045 made "Remove the app and everything it left" take every kind it can prove by the app's bundle id or by its
bundle's path (the `ByHost` settings, the application scripts, the launch agents whose `Program` is inside the
bundle). These kinds cannot be proved that way, so they stay out of it:

| Part | Why it is not proved today | What doing it needs |
| ---- | -------------------------- | ------------------- |
| Caches, support folders and logs named after the app's display name, and crash reports `Logs/DiagnosticReports/<Name>_*` | a name is not an id, and look-alike names are common | the table of names to ids above, each row checked on a real install |
| `Preferences/<id>.<more>.plist` and `Caches/<id><suffix>` | `<id>.<more>` may be another app's id (`.Pro`, `.Beta`) | the installed list asked for each `<id>.<more>` and a rule for an id no installed app has |
| The per-user cache folder `/private/var/folders/<xx>/<hash>/C/<id>` | outside the home, protected but for the user's `T` ([`../restrictions/deletion-safety.md`](../restrictions/deletion-safety.md)), and the temporary files' module's ground | a carve-out of `C/<id>` in the protection, decided with the temporary files' module |
| A launch agent whose program is named only in `ProgramArguments` | the system crate's property list reader reads top-level strings only | an array of strings read from the plist, its first element held to the same rule as `Program` |
