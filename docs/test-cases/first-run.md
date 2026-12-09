# The first run on a Mac

What only a person can see of the first-run screen (plan [047](../plans/047-first-run-onboarding/readme.md)): a real
grant of Full Disk Access, the System Settings pane it opens, macOS's own offer to quit and reopen Fresher, and a
relaunch. The autotests hold the screen's states with a mocked core (`app/ui/e2e/onboarding.spec.ts`); these cases
run it on a real Mac. No case removes anything.

## Setup

FR-01 to FR-05 need a **local release build**: a development build's grant goes to the terminal or the editor that
started it, not to Fresher ([`../architecture/permissions.md`](../architecture/permissions.md), "Developer builds").
From the repository's root, `npm run build` (output `target/release/bundle/macos/Fresher.app`;
[`../release.md`](../release.md) says how a release is built). Quit every other copy of Fresher first (an installed
one shares the bundle id and the data folder).

Before each case that says so, start from a first run: Full Disk Access reset for Fresher, and the settings file
moved aside, kept to be put back at the end.

```sh
tccutil reset SystemPolicyAllFiles app.getfresher.fresher
D="$HOME/Library/Application Support/app.getfresher.fresher"
[ -f "$D/settings.json" ] && mv "$D/settings.json" "$D/settings.json.mine"   # once, before FR-01
rm -f "$D/settings.json"                                                      # before each later case
open target/release/bundle/macos/Fresher.app
```

The bundle id is `app.getfresher.fresher` from 0.2.0 on (plan [048](../plans/048-signed-releases/readme.md)); 0.1.0
was `io.github.alexsergey.fresher`.

At the end, put the user's own file back: `mv "$D/settings.json.mine" "$D/settings.json"`; Fresher then opens as
before the run.

FR-06 runs in a sandbox with the development build: `rm -rf sandbox/trial && npm run dev:sandbox -- trial`.

## Cases

### FR-01 The first open asks, and starts nothing

A first run (access reset, settings moved aside). The window shows "Give Fresher Full Disk Access" with the line
"Fresher reads your disk only when you press Scan…", three tiles ("Only names and sizes", "Nothing leaves your Mac",
"Nothing goes without you"), **Open System Settings** and **Skip for now** of equal weight, and "You can turn it on
later in Settings, Permissions." No sidebar. No scan starts, and no prompt of macOS appears.

### FR-02 Skip for now

From FR-01, press **Skip for now**: Clean up shows with **Scan** ready, not started. Quit Fresher and open it
again: it opens on Clean up, not on the first-run screen. Press **Scan**: once it ends, Clean up says "Some folders were not
scanned. Suggestions says how to open them." with **Open Suggestions**; Suggestions shows the access notice "Fresher
cannot see every folder" under "Needs a step from you".

### FR-03 Grant, and let macOS reopen Fresher

A first run. Press **Open System Settings**: System Settings opens at Privacy & Security, Full Disk Access. Fresher may
or may not be listed under Full Disk Access: write down which, and add it with **+** if it is not. The screen now says
"Turn on Fresher in the list" with three steps. Turn Fresher on; when macOS offers to quit and reopen it, accept.
Fresher opens on Clean up with **Scan** ready, not on the first-run screen. A scan ends with no access notice. Settings,
Permissions: Full Disk Access says "Allowed". Write down the words of macOS's dialog, and whether it offered one at all.

### FR-04 Grant, come back, Check again

A first run. Press **Open System Settings**; Fresher may or may not be listed under Full Disk Access: write down which,
and add it with **+** if it is not. Turn Fresher on, and decline macOS's offer to quit and reopen ("Later"). Back in
Fresher, press **Check again**. Either "Full Disk Access is on" shows with **Continue**, which lands on Clean up with
**Scan** ready; or "Not on yet. If you turned it on, Fresher sees it after it reopens." shows with **Reopen Fresher**,
which reopens Fresher on Clean up. Write down which one happened, and whether "Full Disk Access is on" showed before Check
again was pressed (the window's focus checks it too).

### FR-05 Already granted

Full Disk Access left on for Fresher (after FR-03 or FR-04), the settings file moved aside: Fresher opens on Clean up, with
no first-run screen.

### FR-06 A fresh sandbox

`npm run dev:sandbox -- trial`: the window opens on the first-run screen, as `sandbox/trial/EXPECTED.md`'s header says
("A fresh sandbox opens on the first-run screen: Skip for now goes on to Clean up."). **Skip for now** goes on to Clean up;
the scan finds the trial's items as `EXPECTED.md` lists them.
