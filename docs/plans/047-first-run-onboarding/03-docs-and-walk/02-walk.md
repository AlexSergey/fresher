# 047/03/02 — The user's walk and the conclusions

**Status:** ✅ approved · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** docs

The user walks a fresh sandbox and a local release build of the branch with Full Disk Access reset; the agent writes
what was found and the conclusions of every level. The design: [`../00-design.md`](../00-design.md), "Risks" and
open question 4; [`../../README.md`](../../README.md), "Format".

## Read first

Every commit of the branch; `docs/test-cases/first-run.md`; `docs/manual-testing.md`;
[`../../../release.md`](../../../release.md) (how a local release build is made); `docs/architecture/permissions.md`,
"The places and the probes" (what is still unverified about the relaunch and the pane).

## The walk (the user)

1. `npm run dev:sandbox -- trial`: FR-06.
2. A local release build of the branch; before it, `tccutil reset SystemPolicyAllFiles <bundle id>` and the settings
   file moved aside (kept, to be put back): FR-01, FR-02.
3. The settings file moved aside again: FR-03 (macOS reopens Fresher).
4. Full Disk Access reset and the settings file moved aside again: FR-04 (Check again, then Reopen Fresher if asked).
5. Full Disk Access left on, the settings file moved aside: FR-05.
6. The user's own settings file put back; Fresher opens as before (its answer is the user's, not the walk's).

## Files

- `docs/deferred/` (a record and its `README.md` row, as plan 045's walk was) — written by the controller before the
  plan's conclusions: the walk (FR-01 to FR-06), left for the user; plan 047's conclusions stay open until it is
  done.
- `docs/plans/047-first-run-onboarding/00-design.md`, "The user's decisions" — the mockup's approval and the tiles'
  form (open question 5) were recorded by 03/01 (the user, 2026-11-27, "good"); the walk records only what it finds.
- `docs/plans/047-first-run-onboarding/readme.md`, each plan's `readme.md` and each step's file — "Conclusions": what
  was built, what changed from the design, the calls taken while building, the walk's findings (whether macOS
  applied the grant without a relaunch, the words of its dialog, whether the pane opened at Full Disk Access);
  statuses ✔️ done once the user has looked.
- `docs/architecture/permissions.md` — the relaunch and the pane, as measured (if the grant applies at once, the
  text "If you turned it on, Fresher sees it after it reopens." is a finding for plan 006, not changed here).
- `docs/plans/README.md` — 047's row: ✔️ done.
- `docs/test-cases/README.md` — the walk is not a release's column: the cases stay empty under 0.2.0 until the
  release runs them; a failure found by the walk is fixed (with its autotest) before this step closes, or written to
  `docs/known-issues/`.

## Checks

- The user's word that the walk passed, recorded (translated) in the global plan's conclusions.
- `npm run pre-push` on the branch's last commit before the squash-merge ([`../../../workflow.md`](../../../workflow.md)).
- `cargo clean` after the squash-merge (the global plan is done).

Commit: `docs(docs): plan 047 conclusions`.
