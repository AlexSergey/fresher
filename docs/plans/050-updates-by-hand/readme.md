# 050 — Updates, by hand

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** core, system, engine, app/tauri,
app/ui, scripts, site, docs

The app makes no network request, so the user checks for a newer version on the website: Settings → Updates shows the
installed version and a button that opens getfresher.app at its download section, and the website shows the version
and its release date at both download buttons. The design, with its decisions and agent's calls:
[`00-design.md`](./00-design.md). Branch `feat/050-updates-by-hand`, squash-merged into `main` once, when plan 01 is
done.

## Plans

| #   | Plan                          | Status         | Depends on | What                                                                     |
| --- | ----------------------------- | -------------- | ---------- | ------------------------------------------------------------------------ |
| 01  | [Build](./01-build/readme.md) | ✔️ done        | —          | the command, the Updates page, the site's release date, the docs, e2e    |

## Finish

- The affected tests; `npm run pre-push`.
- By hand: Settings → Updates shows the build's version; the button opens getfresher.app at the download section in
  the browser; the site's build shows the version and the date under both download buttons.

## Conclusions

**Done on 2026-11-30, after the user's look.** The user's word (translated): "everything works well, let's release".

**What was built** (squash-merged as `978ee140`): Settings → Updates shows the installed version, the Homebrew
command and **Open getfresher.app**, which asks the system to open the website at its install section through the
new command `open_website`, to one fixed address with no tracking mark; the app itself still makes no network request.
The website shows the latest release's version and the day it was published under both download buttons. The privacy
rules, the release guide, the changelog, the notes of 0.2.0 and the test cases say so. Every agent's call was taken as
designed; nothing changed after the look.
