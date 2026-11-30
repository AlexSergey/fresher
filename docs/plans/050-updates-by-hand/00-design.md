# 050 — Updates, by hand: design

**Status:** ✅ approved · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** core, system, engine, app/tauri,
app/ui, scripts, site, docs

The design the steps argue from; drafted and approved as one file on 2026-11-30, moved here unchanged when the plan
was started.

## Intent

The user, 2026-11-30 (translated): the app makes no network requests, but people still need a way to update it. Add
an "Updates" part to Settings that says the app does not talk to the network, for safety, so the latest version is
checked on the website, with a good-looking button that opens the website. The website shows the version at its
download button.

## Goals

1. **Settings → Updates**, a page of its own in the settings sidebar, next to About. It shows:
   - the installed version, large ("Fresher 0.2.0");
   - one short paragraph: Fresher never connects to the internet, not even to look for updates, so nothing about
     your Mac leaves it; to see whether a newer version is out, compare this number with the website's;
   - a primary button **"Open getfresher.app"** with an arrow-out icon, which opens the website's download section in
     the default browser;
   - a quiet line: installed with Homebrew? `brew upgrade --cask fresher` (shown once 049 is built; a copy button
     beside it, like the other shown commands).
2. **The website shows the version at every download button**: under the hero's "Download for macOS" a quiet line
   "Version 0.2.0 · released 1 December 2026", the same at the install section (which already shows the version; the
   date is added). Both come from the latest release at site build time, as the version does now.
3. **The words of the promise stay true.** `docs/restrictions/privacy.md` loses "(until an update mechanism is agreed
   with the user)": the agreed mechanism is the user, by hand. The checks of the no-network rule do not change.

## Non-goals

- Any check for updates by the app: no request, no "a new version is out" badge, no feed, no download, no install.
- A reminder by time ("you have not checked for 3 months"): it would need the clock and a stored date, for little use.
- A tracking mark in the opened address (`?from=app`): the app adds nothing that tells the website it was opened
  from the app.

## Design, in short

- **The address is the core's, never the UI's.** A new command `open_website` takes no argument; the core holds the
  one fixed address `https://getfresher.app/#install` and opens it with `/usr/bin/open`, the same way
  `open_access_settings` opens a fixed System Settings pane. The webview's navigation guard and the Content Security
  Policy do not change: the window never loads the website, the browser does, as a separate program. The app's
  executable still imports no networking call (`scripts/check-bundle.ts` keeps passing unchanged).
- **The address is pinned by a test** (exactly `https://getfresher.app/#install`, `https` only), and the sandbox mode
  records the open instead of running it, like every other `open`.
- **The UI** reads the version from `getAppInfo` (as About does) and calls `openWebsite` from the typed IPC module.
  The button is the design system's primary button with an external-link icon; the page is a `Surface` with the big
  version, the text and the button, in the style of the settings pages.
- **The site**: `scripts/site-pages.ts` already reads the latest release for the version; it also reads its
  `published_at` (date only, written in English, e.g. "1 December 2026") and fills `{{released}}`. Its tests cover a
  missing or malformed date (the build fails, as for a missing version).

## Files

`crates/system/src/system_ui.rs` (the open of the fixed address) and its tests, the engine's call, `app/tauri/src/commands.rs`
+ `lib.rs` (the command), `app/tauri/src/sandbox/` (recorded open), `app/ui/src/ipc/` (the call; bindings regenerated),
`app/ui/src/screens/settings/updates-group.tsx` (+ test, + story), the settings sidebar and search, `app/ui/src/locales/en.json`,
`scripts/site-pages.ts` (+ test), `site/index.html`, `site/styles.css`, `docs/restrictions/privacy.md`,
`docs/architecture/` (the command), `docs/test-cases/` (a case for the Updates page), the README's privacy line if it
names updates.

## Finish

- The affected tests; `npm run pre-push`.
- By hand: Settings → Updates shows the build's version; the button opens getfresher.app at the download section in
  the browser; the site's build shows the version and the date under both download buttons.

## Open questions

None.

## Decisions

The user, 2026-11-30 (translated): updates are checked by the user on the website; the app keeps making no network
request; a Settings section explains this and has a button that opens the website; the website shows the version at
the download button.

The user, 2026-11-30 (translated): the draft is approved as written, the agent's calls included.

## Agent's calls (to check)

1. **A page of its own, "Updates"**, not a line in About: easy to find, and the search in Settings finds it by
   "update" and "version".
2. **The button opens the download section** (`#install`), where the version and the date stand beside the button,
   so the comparison is one look.
3. **The release date is shown next to the version on the site**: "is mine old?" is easier to answer by a date.
4. **The Homebrew line** appears in the Updates page once 049 is built (in the same release, or added by 049).
5. **No tracking mark** in the address the app opens.
