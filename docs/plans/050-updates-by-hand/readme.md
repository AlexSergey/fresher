# 050 — Updates, by hand

**Status:** 🔨 in progress · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** core, system, engine, app/tauri,
app/ui, scripts, site, docs

The app makes no network request, so the user checks for a newer version on the website: Settings → Updates shows the
installed version and a button that opens getfresher.app at its download section, and the website shows the version
and its release date at both download buttons. The design, with its decisions and agent's calls:
[`00-design.md`](./00-design.md). Branch `feat/050-updates-by-hand`, squash-merged into `main` once, when plan 01 is
done.

## Plans

| #   | Plan                          | Status         | Depends on | What                                                                     |
| --- | ----------------------------- | -------------- | ---------- | ------------------------------------------------------------------------ |
| 01  | [Build](./01-build/readme.md) | 🔨 in progress | —          | the command, the Updates page, the site's release date, the docs, e2e    |

## Finish

- The affected tests; `npm run pre-push`.
- By hand: Settings → Updates shows the build's version; the button opens getfresher.app at the download section in
  the browser; the site's build shows the version and the date under both download buttons.

## Conclusions

To be written when plan 01 is done and the user has looked at the result.
