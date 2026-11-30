# 048/03 — The words and the docs

**Status:** 🔨 built, awaiting the user's look · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** site, docs, repo

- The "Open Anyway" first-launch steps leave `README.md` and `site/index.html`.
- `docs/releases/0.2.0.md` (from 0.1.0's): signed and notarized; the new identity, so Full Disk Access is turned on
  again for "Fresher"; where the old data folder is. `docs/changelog.md`'s "Unreleased" says the same in a line.
- `docs/release.md` ("Signing", the environment `release` and its secrets), `docs/goal.md`,
  `docs/architecture/README.md`, `docs/architecture/permissions.md`, `docs/testing.md`, `docs/manual-testing.md`,
  `docs/test-cases/`, `docs/dependencies.md` (`notarytool`, `stapler`, `spctl`), plan 013's readme (01 moved here).

**Done when** `npm run pre-push` passes.
