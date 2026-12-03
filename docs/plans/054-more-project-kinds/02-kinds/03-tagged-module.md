# 054/02/03 — Tagged folders in the module

**Status:** 🔨 built, closes after the user's walk · **Version:** 0.3.0 · **Date:** 2026-12-03 · **Modules:** modules

`modules/stale-projects`: a `MarkerFile("CACHEDIR.TAG")` interest, last; `Gathered` keeps the folders whose tag is
`Valid`; `decide_group` decides each member's tagged folders after its artifacts, with `decide::artifact`, in
`tool-caches`, not claimed when it holds a project root or is named `dist`, `.next`, `.nuxt`, `.turbo` or
`.parcel-cache`; `Item.command` becomes `Option<&str>`, and `None` takes `stale-projects.reason.tagged`
(`locales/en.json`, design section 6), with a tagged `.cache` of a stale project in
`fixtures/homes/stale-projects-offered.toml` and the golden regenerated.

Tests first, negative first: an invalid tag, a tagged `dist` and `.turbo`, a tagged folder holding a project, a
tagged folder of an active group (left out `recent`) and of an unread one (`unread`). Positive: a tagged folder of a
stale group is offered at Safe with the `tagged` reason naming the date, titled `<project> · <folder>`; the
interests end with `CACHEDIR.TAG`. Checks: `cargo nextest run -p fresher-module-stale-projects`, clippy, fmt,
`npm run check:texts`.

## As built

Commit `e0c228f1`.

- `decide_tagged` carries `#[expect(clippy::too_many_arguments)]` with its reason: one group's decision read from the scan's state.
- `Item.command` is `Option<&str>`; a tagged folder takes the reason `stale-projects.reason.tagged`.

- Final review (2026-12-03, calls 21 and 22): framework output is checked on every folder between the project and the tagged folder, with `.angular` and `.nx` added to `FRAMEWORK`; an artifact, a Rust cache or a tagged folder holding a `.git` entry anywhere inside is not claimed, learned from `FolderName(".git")` and `MarkerFile(".git")` interests (`Matched.repositories`).
