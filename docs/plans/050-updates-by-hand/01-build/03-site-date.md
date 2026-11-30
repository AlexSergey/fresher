# 050/01/03 — The release date on the site

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** scripts, site

- `scripts/site-pages.ts` reads the latest release's `published_at` with its version and fills `{{released}}` with the
  date in English ("1 December 2026", UTC). A missing or malformed date fails the build, as a missing version does.
- `site/index.html`: under the hero's download button, "Version {{version}} · released {{released}}"; the install
  section's version line gains the date. `site/styles.css`: the quiet line.

Tests (negatives first): a release without `published_at`, with a malformed one, fails; then the date is written in
English and both lines are filled.

Commit: `feat(repo): the website shows the release date beside the version`.
