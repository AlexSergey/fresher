# Apps, keeping their data

**Danger level:** Medium · **Rule:** none (the core's code, `crates/engine/src/apps/uninstall.rs`; made by no module: the
user chooses it in an app's uninstall dialog) · **Since:** 0.1.0

**Example:** `<name>.app` in `/Applications` and its `~/Library/Caches/<id>`

## What it is

One installed app, chosen with "Remove the app, keep its settings and data" (the default choice) in its uninstall
dialog (opened by **Uninstall…** on its row on Apps or on its page): the bundle with the caches, logs, saved windows
and launch agents (login items) the app made. One finding of one item, whose paths move to the Trash together. On a
copy of an app installed twice that macOS does not open, it is the one choice and reads "Remove this copy": "Moves
only this copy to the Trash. The other copy and the settings they share stay." (`core.uninstall.choice.this-copy.*`).

| Text          | Key                              | Wording |
| ------------- | -------------------------------- | ------- |
| Name          | `core.uninstall-keep-data.name`        | Apps, keeping their data |
| Line          | `core.uninstall-keep-data.line`        | The app, with its data kept |
| What it is    | `core.uninstall-keep-data.what`        | An app you chose to uninstall, with the caches, logs, saved windows and login items it made. |
| Made by       | `core.uninstall-keep-data.made-by`     | You installed the app; it made the rest while it ran. |
| If removed    | `core.uninstall-keep-data.if-removed`  | The app and those files go to the Trash. Its settings and the files it keeps for you stay, so it starts where it left off if you install it again. |
| Comes back    | `core.uninstall-keep-data.comes-back`  | Only if you install the app again. You can put it back from Cleanups until you empty the Trash. |

The finding is titled by the app's name and gives the reason "{app} and the caches, logs, saved windows and login items
it made: {size}. Its settings and files stay." (`core.uninstall.reason.keep-data`).

## Where it lives

The paths of one installed app on its page (the Apps screen), never on Scan: the app's bundle (`<name>.app` directly in
`/Applications` or `~/Applications`, or one folder below) and the first-level folders and files named exactly by its
bundle id or a helper's in `~/Library`:
`~/Library/Caches/<id>`, `~/Library/Logs/<id>`, `~/Library/Saved Application State/<id>.savedState` and
`~/Library/LaunchAgents/<id>.plist` (or `<id>.<x>.plist`), and any launch agent in `~/Library/LaunchAgents` whose
`Program` is an absolute path inside the app's bundle. Its settings, website data, support folder, containers and
group containers are listed on the page and stay. On an app installed twice, the data the copies share stays with
this choice on either copy.

## What happens if you remove it

The bundle and those files go to the Trash as one item and come back as one item (Cleanups, or Put Back). The app is
gone from the Apps list; its settings, sign-ins and files stay, so installing it again starts where it left off.
Medium, not Safe: the app itself goes, and a launch agent it installed goes with it.

## How the app decides

It does not decide: the user chooses, in the uninstall dialog. The engine builds the finding from the app's footprint at
that moment (`prepare_uninstall`), never in a scan and never selected on Scan. Only an offered app can be chosen (not
Apple's, not a package manager's, not one that needs an administrator or is open, not Fresher's own); a part another
installed app may share (the same bundle id, a group container of a shared team), a link, a part not read in full and an
ignored path are kept and never in the plan. More than 64 paths are refused, never cut. The plan is judged again at
prepare and at confirm (the app must not have been opened, the bundle must be as listed); it always goes to the Trash:
the confirmation offers no permanent delete and the engine refuses one. See
[`core-uninstall-everything.md`](./core-uninstall-everything.md) for the other choice.
