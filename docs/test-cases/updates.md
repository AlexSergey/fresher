# Updates, by hand

What only a person can see of Settings → Updates (plan [050](../plans/050-updates-by-hand/readme.md)): the real
browser the button opens, the website it lands on, and the clipboard. The autotests hold the page with a mocked core
(`app/ui/src/screens/settings/settings-screen.test.tsx`, `app/ui/e2e/visual.spec.ts`) and the fixed address
(`crates/system/src/system_ui.rs`); these cases run it on a real Mac. No case removes anything.

## Setup

A development build in a sandbox is enough: `rm -rf sandbox/trial && npm run dev:sandbox -- trial`. The sandbox runs
`/usr/bin/open` for real, so the button opens the real browser. UP-04 needs the released build of this version, from
getfresher.app.

## Cases

### UP-01 The page shows the installed version

Settings → **Updates** (between Permissions and About). The page shows "Installed version" and "Fresher X.Y.Z" in large
type, the version of the build (the same as About's "Version X.Y.Z"), the heading "Check the website for a newer
version", and the paragraph that says Fresher never connects to the internet, not even to look for updates.

### UP-02 Open getfresher.app

Press **Open getfresher.app**. The default browser opens `https://getfresher.app/#install`, scrolled to the Install
section, with no `?` part in the address. Fresher's own window stays as it was: it never shows the website.

### UP-03 The Homebrew command

On the Updates page, the line "Installed with Homebrew? Update it from Terminal:" shows `brew upgrade --cask fresher`.
Press **Copy**: "Copied." shows beside it, and pasting in Terminal gives exactly `brew upgrade --cask fresher`. Nothing
runs by itself.

### UP-04 The website shows the same version and its date

On getfresher.app, under the hero's **Download for macOS** and beside the Install section's **Download the .dmg**, the
line "Version X.Y.Z · released D Month YYYY" names the latest release and the day it was published. With the release
build installed, Settings → Updates shows the same X.Y.Z.

### UP-05 The search finds the page

In Settings, type `update`, then `version`, in the search: each lists **Updates**; a click on it opens the page.
