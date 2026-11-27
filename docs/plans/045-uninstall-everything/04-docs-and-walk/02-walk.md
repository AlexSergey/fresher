# 045/04/02 — The user's walk and the conclusions

**Status:** ✅ approved · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** docs

The user walks the build, the sandbox and then the two real copies of the app that started the plan; the agent
writes what was found and the conclusions of every level. The design: [`../00-design.md`](../00-design.md), open
question 2; [`../../README.md`](../../README.md), "Format".

## Read first

Every commit of the branch; `docs/test-cases/uninstall-everything.md`; `EXPECTED.md` of `uninstall`;
`docs/manual-testing.md`; [`../../../release.md`](../../../release.md) (how a local release build is made);
plan 02's budget numbers.

## The walk (the user)

1. `npm run dev:sandbox -- uninstall`: walk its `EXPECTED.md` and EV-01 to EV-04.
2. `npm run dev` on the real home: the newer copy in `/Applications` is offered (cause 1), both rows' sizes and the
   older copy's line (EV-03's shape); nothing is removed (a development build removes nothing outside a sandbox).
3. A local release build of the branch (open question 2): EV-05; then EV-06 with the two real copies: everything on
   the newer one, Move to Trash, Put back from Review, the app opens; then "Remove this copy" on the older one, Put
   back. Before it, the user checks that the app's data is in a backup.
4. Before and after step 3: `ls -ldO /Applications` and `id -G` noted in the conclusions (the facts the pure tests
   modelled).

## Files

- `docs/plans/045-uninstall-everything/readme.md`, each plan's `readme.md` and each step's file — "Conclusions": what
  was built, what changed from the design, the calls taken while building, the red runs of 01/01 and 02/02, the
  scan's budget before and after 02/07, the walk's findings; statuses ✔️ done once the user has looked.
- `docs/plans/README.md` — 045's row: ✔️ done.
- `docs/test-cases/README.md` — the walk is not a release's column: the cases stay empty under 0.2.0 until the
  release runs them; a failure found by the walk is fixed (with its autotest) before this step closes, or written to
  `docs/known-issues/`.

## Checks

- The user's word that the walk passed, recorded (translated) in the global plan's conclusions.
- `npm run pre-push` on the branch's last commit before the squash-merge ([`../../../workflow.md`](../../../workflow.md)).
- `cargo clean` after the squash-merge (the global plan is done).

Commit: `docs(docs): plan 045 conclusions`.
