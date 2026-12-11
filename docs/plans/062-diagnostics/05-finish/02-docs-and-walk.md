# 062/05/02 — The docs and the user's walk

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** docs

## What

- `docs/architecture/README.md`: the crate `fresher-diagnostics` (layers and the crates' table); "Data":
  `session.json`, `session.log` and `session.previous.log`, the cache's clear (empty files, nothing deleted);
  "Problems and reasons": the recent problems and `ScanStats`; the commands.
- `docs/restrictions/privacy.md`: the session log (in memory; on disk only by the switch, for one session; `~`, no
  path outside the home, values cut, tested in `fresher-diagnostics`) and the report (shown whole first, the home's
  paths left out by default, written only where the user saves it, never sent).
- `docs/restrictions/deletion-safety.md`: "Clear the scan cache" writes empty files through the store, no deletion.
- `docs/testing.md` (the new tests), `docs/quality.md` (the crate guard's row), `docs/dependencies.md` (`tracing`'s
  users gain `diagnostics`).
- `docs/test-cases/diagnostics.md` (new, in the README's table): DG-01 the Advanced page after a real scan; DG-02
  recording on, the file in the data folder, off at the next launch; DG-03 a report saved with paths left out and
  read; DG-04 an unexpected exit (`kill -9` of the app) and the notice; DG-05 Clear the scan cache, then a scan that
  reads every folder; DG-06 Quit from the menu, the Dock and a relaunch for Full Disk Access each count as clean.
- `docs/changelog.md` "Unreleased": the Advanced page, Save a report…, the session log, Clear the scan cache.
- `docs/deferred/`: `session-log-file.md`, `diagnostics-screen.md`, `bug-report-file.md` and
  `own-data-clearing.md` removed with their rows; `fast-scan-home-run.md` removed when 05/03 is written (its row
  stays until then). Each is linked from the plan's conclusions by its last commit on `main`.
- The conclusions of each plan and of the global plan (`../readme.md`); `docs/plans/README.md`'s row.
- **The user's walk** by hand: DG-01..DG-06 on the development build and once on a release build, with a real scan
  of the home; what it finds is fixed or written to `docs/known-issues/` before the merge.

## Interfaces

Produces: the conclusions; the plan ready to squash-merge.

## Checks

The docs guards (`npm run lint`, `check:readme`, `check:texts`); `npm run pre-push`; the user's walk.

## Conclusions

The docs part is written on 2026-12-11: the architecture (the session files, clearing the cache, the recent problems
and the scan's numbers, the crate's row), the privacy and deletion-safety rules, `testing.md`, `dependencies.md`
(`tracing`'s users, written with the crate), `docs/test-cases/diagnostics.md` with DG-01..DG-06 and its rows, the
changelog's Unreleased, the four deferred files and their rows removed (the links that pointed to them now point to
their last version at `48e06cc8`), and the conclusions of every plan. `quality.md` needed no change: the crate guard's
row is the table in `scripts/check-crate-deps.ts`, which has had `fresher-diagnostics` since 02/01. The step stays 🔨:
the user's walk of DG-01..DG-06 is pending and nothing in these docs says it happened.
