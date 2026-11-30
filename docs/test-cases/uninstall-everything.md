# Uninstall from the Apps list, everything, and two copies of an app

What only a person on a real window and a real Mac can see of an uninstall: the row's **Uninstall…** button, the
choice made in the confirmation, the system's Trash putting back several bundles, and an app in `/Applications` that
belongs to the user. The autotests hold the same screens with a mocked core and the removals in the sandbox's own
Trash; these cases run them on a real scan. Plan [045](../plans/045-uninstall-everything/readme.md).

## Setup

EV-01 to EV-04: from the repository's root, the development build in sandbox mode. The sandbox's own Trash
(`sandbox/uninstall/home/.Trash`) is the one used; nothing outside the sandbox is touched. How sandbox mode works:
[`../testing.md`](../testing.md#sandbox-mode).

```sh
rm -rf sandbox/uninstall && npm run dev:sandbox -- uninstall    # EV-01 to EV-04
```

Its `EXPECTED.md` lists every app and file it plants, with the sizes below. A fresh sandbox asks to accept the short
agreement before its first cleanup: "I understand" goes on. Start each case from a fresh sandbox, or put back what
the case before it moved.

EV-05 and EV-06: a local release build of the branch or the release ([`../release.md`](../release.md)) on the real
Mac, since a development build removes nothing outside a sandbox. They move a real app to the Trash: before them,
check that the app's data is in a backup. Before and after, note `ls -ldO /Applications` (on macOS it reads
`root admin` with the `sunlnk` flag) and `id -G` (the user is in group 80, `admin`).

## Cases

### EV-01 Uninstall from the row

`uninstall`. Scan, open **Apps**. The row of **Keeper** has an **Uninstall…** button at its right end, after its
size, outside the row's open action (its name for a screen reader: "Uninstall Keeper…"). The rows of **Brewed** and
**Rooted** have no button and say why (Homebrew installed it; it needs an administrator). Press Keeper's
**Uninstall…**: the dialog "Choose what goes, then confirm" opens with "Remove the app, keep its settings and data"
chosen, no High tick, and **Yes, move to the Trash** enabled once the list is read. The list shows
`Applications/Keeper.app` with its caches, logs and saved windows. Confirm: those four are in the sandbox's Trash,
Keeper leaves the Apps list, and its settings plist and `Application Support/com.example.Keeper` stay. Cleanups: **Put
back all still in the Trash** returns them.

### EV-02 Everything in the confirmation

`uninstall`. Open **Settings → Permissions** and turn on "Let Fresher look at other apps' data" (the application
scripts are a container). Scan, open **Apps**, press **Uninstall…** on **Runner**, then choose "Remove the app and
everything it left": the list gives way to "Reading the list." with the button off, then comes back at High and
holds `Applications/Runner.app`, `~/Library/LaunchAgents/org.example.runner-updater.plist` (an agent whose program
is inside the bundle, though its name is not the app's id), the ByHost settings
`~/Library/Preferences/ByHost/com.example.Runner.0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D.plist` and
`~/Library/Application Scripts/com.example.Runner`. The High tick "I understand these may be the only copy of my data"
is unchecked and **Yes, move to the Trash** disabled until it is ticked. The two other agents
(`org.example.runner-outside.plist`, `org.example.runner-arguments.plist`) and the look-alike's ByHost file are not
listed. Tick and confirm: the four are in the sandbox's Trash; the three others stay. Cleanups: **Put back all still
in the Trash** returns every file to its place.

### EV-03 Two copies counted once

`uninstall`. Scan, open **Apps**: **Twin** has two rows, next to each other whatever their sizes: first the newer one
(1.1, `Applications/Twin.app`), marked "2 copies", which counts the shared `Application Support/com.example.Twin` in
its size; right under it, set in, the older one (1.0, `home/Applications/Twin.app`), marked in amber "Maybe an old
version", which says "An older copy of Twin 1.0. Its settings are shared and stay." and whose size is its bundle's
alone, "4.1 kB" (4096 bytes in `EXPECTED.md`). A copy of the same version is marked "Another copy". Press **Uninstall…** on the older row: the dialog has one choice, "Remove this copy", as its heading,
with "Moves only this copy to the Trash. The other copy and the settings they share stay."; no High tick. Confirm:
only `home/Applications/Twin.app` is in the sandbox's Trash; `Applications/Twin.app` and the shared folder stay.
Cleanups: put it back.

### EV-04 The copy macOS opens takes everything

`uninstall`. Scan, open **Apps**: **Pair** 2.0 (`Applications/Pair.app`, "8.2 kB" with the shared data, 8192 bytes in
`EXPECTED.md`) and the older **Pair** 1.0 (`home/Applications/Pair.app`). Press **Uninstall…** on Pair 2.0 and choose
"Remove the app and everything it left": the list holds the bundle, then "Another copy of the app"
`home/Applications/Pair.app`, then `~/Library/Application Support/com.example.Pair`, all one item at High. Tick and
confirm: both bundles and the folder are in the sandbox's Trash, and both rows leave the Apps list. Cleanups: **Put back
all still in the Trash** restores both copies and the folder.

### EV-05 A user's app in `/Applications`

Release build, real Mac. Scan, open **Apps**. An app the user dragged into `/Applications` (owned by the user) is
offered: its row has **Uninstall…**, not "Removing this app needs an administrator". Open its dialog with either choice:
no part is left out as needing an administrator, and the row has no "needs an administrator" line. Cancel. An App Store
app (owned by root) still says it needs an administrator, has no **Uninstall…**, and its page offers **Show in Finder**.

### EV-06 The two real copies

Release build, real Mac, with two copies of one app (the same bundle id in `/Applications` and in `~/Applications`).
The rows' order, marks, sizes and lines are as EV-03: the older copy's row right under the newer one's, marked "Maybe
an old version", the shared data on the newer copy's row only, the older copy's line naming its version. **Uninstall…** on the newer copy, "Remove the app and everything it left": the list names the older copy's
bundle right after the newer one's. Tick and confirm, then in Cleanups **Put back all still in the Trash**: both copies
and the data are back, and the app opens with its settings. Then "Remove this copy" on the older copy moves only its
bundle; put it back.
