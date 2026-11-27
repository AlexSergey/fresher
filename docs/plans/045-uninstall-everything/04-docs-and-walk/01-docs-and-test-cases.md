# 045/04/01 — Docs and test cases

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** docs

Every doc the plan touched, updated, and the cases only a person can see (the real `/Applications`, the Trash's put
back of two bundles). The design: [`../00-design.md`](../00-design.md), sections 1 to 10 and "Deferred".

## Read first

Every commit of the branch; `docs/architecture/README.md` (the apps view, the ports' table, the cleaner's checks);
`docs/categories/{README,core-uninstall-everything,core-uninstall-keep-data}.md`;
`docs/restrictions/deletion-safety.md` (check 8, "No administrator rights"); `docs/deferred/{README,
uninstall-system-files}.md`; `docs/test-cases/{README,high-and-largest}.md`; `docs/manual-testing.md`;
`fixtures/sandboxes/uninstall.toml` and its `EXPECTED.md`.

## Files

- `docs/architecture/README.md` — the apps view: the carrier and `SharedWithCopy`, `OtherCopy`, the older copy's
  row; the footprint's new places and the launch agents in the system facts; the apps view's interest for small
  files; the ports' table gains `UserGroups` (`IdGroups`); `LeftOut.part`.
- `docs/restrictions/deletion-safety.md` — check 8: the rule of `fresher_core::entry_facts` (the group's bit for a
  member, the parent's lock set without `SF_NOUNLINK`, the entry's own `SF_NOUNLINK` protected), "Enforced by"
  `crates/core/src/stat_access.rs`; "No administrator rights" unchanged, with a line that a bundle in `/Applications`
  of the user's, in the `admin` group, is offered.
- `docs/categories/core-uninstall-everything.md` — what goes (the new places; the launch agents by program; on the
  copy macOS opens, the other copies and the shared data, listed); `core-uninstall-keep-data.md` — "Remove this copy"
  on an older copy is this category; `README.md` — offered from an app's row and its page.
- `docs/deferred/uninstall-system-files.md` — the "Deferred" list of the design (names, `<id>.<more>` variants, the
  per-user cache folder, `ProgramArguments`); `docs/deferred/README.md` its row.
- `docs/test-cases/uninstall-everything.md` (new) — setup: `npm run dev:sandbox -- uninstall` for EV-01 to EV-04, a
  release build of the branch on the real Mac for EV-05 and EV-06 (open question 2); the cases:
  - **EV-01 Uninstall from the row** (`uninstall`): an offered row has Uninstall…; it opens the confirmation with
    "Remove the app, keep its settings and data" chosen; Confirm moves the listed files to the Trash and Review shows
    them; a not-offered row has no button.
  - **EV-02 Everything in the confirmation** (`uninstall`): switching to everything shows the High mark, lists the
    bundle, the support folder, the ByHost settings, the application scripts and the agent that runs from the bundle;
    the High tick is asked; after the removal Put back returns every file.
  - **EV-03 Two copies counted once** (`uninstall`): the newer copy's size holds the shared data, the older copy's is
    its bundle only and says "An older copy of Twin 1.0. Its settings are shared and stay."; the older copy offers
    only "Remove this copy", which moves its bundle alone.
  - **EV-04 The copy macOS opens takes everything** (`uninstall`): everything on Twin 1.1 lists Twin 1.0's bundle and
    the shared data; after it both bundles are in the Trash; Put back restores both.
  - **EV-05 A user's app in `/Applications`** (release build, real Mac): the app in `/Applications`, owned by the
    user, is offered (not "needs an administrator"); its confirmation leaves nothing out; an App Store app still says
    it needs an administrator and offers Show in Finder.
  - **EV-06 The two real copies** (release build, real Mac): the rows' sizes as EV-03; everything on the newer copy
    lists the older one; Move to Trash, then Put back from Review restores both copies and the data; the app opens.
- `docs/test-cases/README.md` — the file's row in "Files"; rows EV-01 to EV-06 in "Results", "—" under 0.1.0, empty
  under 0.2.0. `high-and-largest.md`'s "an uninstall of everything" case points at EV-02.

## Interfaces produced

- The cases 04/02's walk runs and the 0.2.0 release runs again.

## Tests

None (documentation). Each case is checked against `EXPECTED.md` and the e2e specs of 03/04, so a case asks nothing
the app does not do.

## Checks

- `npm run check:readme`, `npx prettier --check docs`
- The generated `sandbox/uninstall/EXPECTED.md` read to confirm EV-01 to EV-04's names and sizes (the GUI pass is the
  user's, 04/02)

Commit: `docs(docs): the uninstall of everything and two copies of an app`.
