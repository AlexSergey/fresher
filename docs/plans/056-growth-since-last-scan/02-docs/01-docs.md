# 056/02/01 — Docs and conclusions

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-04 · **Modules:** docs

- `docs/restrictions/privacy.md`, "Local data only": a point holds names of categories, modules, apps and top-level
  folders of the home with their ids, sizes, a time and versions; never a deeper path, a file's content, an item's
  name or another account's name; enforced by the builder's and the store's tests.
- `docs/architecture/README.md`: `fresher-store`'s new file and the `ScanPoints` port in the crates, ports and data
  sections; the data flow at a scan's end (built before `ScanFinished`, appended after).
- `docs/categories/README.md`: a category's revision, raised by a change that alters what it claims.
- `docs/changelog.md`, Unreleased: "Fresher now remembers each scan's totals, for the history coming later."
- `docs/plans/README.md` and this plan's readmes: 🔨 in progress (built; closes after the user's look), the
  conclusions with the measured time and the risks checked.

Checks: the hooks' docs checks (`npm run check:repo`, `npm run check:typos`), then `npm run pre-push` once for the
whole plan.
