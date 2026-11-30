# 050/01/02 — The Updates page

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** app/ui

- A settings page `updates` between Permissions and About: the sidebar, the page's title, the navigation's
  `SettingsPage`.
- `updates-group.tsx`: one `Surface` with the installed version large ("Fresher 0.2.0", from `getAppInfo`), the
  paragraph on why the app never looks for updates, the primary button **Open getfresher.app** with an external-link
  icon (`openWebsite`), a separator, and the quiet Homebrew line with `brew upgrade --cask fresher` and a Copy button
  (the insight screen's `copyText`, its words announced).
- The search finds the page by "update" (its name) and by "version" (a section may carry a description the search
  looks through; only Updates has one).
- Texts in `app/ui/src/locales/en.json`; a story in the gallery is not needed: the page is a screen part, as About is,
  photographed by `visual.spec.ts` (step 05).

Tests (negatives first): no version shown until the core answers; a refused open shows nothing broken; a failed copy
says so; then the button calls `open_website`, Copy writes the command, the search finds the page by "version".

Commit: `feat(ui): settings has an updates page that opens the website`.
