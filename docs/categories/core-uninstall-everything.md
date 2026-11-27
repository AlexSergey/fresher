# Apps and their data

**Danger level:** High · **Rule:** none (the core's code, `crates/engine/src/apps/uninstall.rs`; made by no module: the
user chooses it in an app's uninstall dialog) · **Since:** 0.1.0

**Example:** `<name>.app` with its `~/Library/Application Support/<id>`

## What it is

One installed app, chosen with "Remove the app and everything it left" in its uninstall dialog (opened by
**Uninstall…** on its row on Apps or on its page): everything the keep-data choice takes
([`core-uninstall-keep-data.md`](./core-uninstall-keep-data.md)) and the settings, the website data, the support
folder, the containers, the application scripts and the group container the app keeps for the user. One finding of one
item, whose paths move to the Trash together. Of an app installed twice, only the copy macOS opens offers it, and it
then takes the other copies and the data they share too (below).

| Text          | Key                              | Wording |
| ------------- | -------------------------------- | ------- |
| Name          | `core.uninstall-everything.name`        | Apps and their data |
| Line          | `core.uninstall-everything.line`        | The app and everything it left |
| What it is    | `core.uninstall-everything.what`        | An app you chose to uninstall, with every file of it Fresher found: caches, logs, settings, sign-ins and the files it keeps for you. |
| Made by       | `core.uninstall-everything.made-by`     | You installed the app; it made the rest while it ran. |
| If removed    | `core.uninstall-everything.if-removed`  | All of it goes to the Trash, and if you install the app again it starts fresh, with no settings or sign-ins. |
| Comes back    | `core.uninstall-everything.comes-back`  | No. You can put it back from Cleanups until you empty the Trash. |

The finding is titled by the app's name and gives the reason "{app} and every file of it Fresher found: {size}."
(`core.uninstall.reason.everything`).

## Where it lives

The paths of one installed app on its page (the Apps screen), never on Scan: the app's bundle (`<name>.app` directly in
`/Applications` or `~/Applications`, or one folder below) and the first-level folders and files named exactly by its
bundle id or a helper's in `~/Library`:
the keep-data places plus `~/Library/Preferences/<id>.plist`,
`~/Library/Preferences/ByHost/<id>.<host id>.plist` (the host id a UUID or the 12 hex digits of the older form),
`~/Library/HTTPStorages/<id>`, `~/Library/WebKit/<id>`, `~/Library/Cookies/<id>.binarycookies`,
`~/Library/Application Support/<id>`, `~/Library/Containers/<id>`, `~/Library/Application Scripts/<id>` and
`~/Library/Group Containers/<team id>.<anything>`. A container, the application scripts or a group container go only
when the access to other apps' data is granted, and a group container only when it carries the app's own team id and
no other installed app shares it. Small files there (a settings plist of a few KiB) are parts like any other.

**Two copies of one app** (the same bundle id at two paths): on the copy macOS opens (the newest version, at equal
versions the one in `/Applications`), this choice also takes each other copy's bundle ("Another copy of the app",
listed right after the bundle) and the data the copies share, in the same item, only while every other copy can be
removed now; else the shared data stays. It also takes a launch agent that runs from another copy's bundle. On the
other copies this choice is not offered and is refused.

## What happens if you remove it

Everything goes to the Trash as one item and comes back as one item. If the app is installed again it starts fresh:
its settings, sign-ins and the files it kept for you are gone once the Trash is emptied. High: the support folder and
the containers may hold what the user made and cannot make again.

## How the app decides

As for keep-data: the user chooses in the uninstall dialog, the engine builds the finding at that moment, the same
refusals and kept parts, the same two judgements at prepare and at confirm, always the Trash (no permanent delete is
offered or accepted). At confirm the copy macOS opens is chosen again: when it changed, or another copy it takes is no
longer offered or not as listed, the plan is gone and nothing moves. Files an app keeps under its name rather than its
id are not found (the page says so); a name table is deferred
([`../deferred/uninstall-system-files.md`](../deferred/uninstall-system-files.md)).
