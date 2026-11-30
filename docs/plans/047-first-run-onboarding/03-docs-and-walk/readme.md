# 047/03 — Docs, test cases and the walk

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** docs

Every doc the plan touched, the cases only a person can run (a real grant of Full Disk Access, macOS's own dialog, a
relaunch), and the user's walk on a release build of the branch. The design: [`../00-design.md`](../00-design.md),
"Risks" and open question 4.

## Steps

| #   | Step                                                  | Status   | Shared files |
| --- | ----------------------------------------------------- | -------- | ------------ |
| 01  | [Docs and test cases](./01-docs-and-test-cases.md)    | ✔️ done | `docs/architecture/{README,permissions}.md`, `docs/testing.md`, `docs/ideas/`, `docs/deferred/`, `docs/plans/014-onboarding/readme.md`, `docs/test-cases/` |
| 02  | [The user's walk and the conclusions](./02-walk.md)   | ✔️ done     | every `readme.md` of the plan, `docs/plans/README.md`, `docs/test-cases/README.md` |

01, then 02.

## Conclusions

- **Built**: the architecture and permissions docs, the testing doc, the idea taken, plan 014 naming the screen 047
  builds, the cases FR-01 to FR-06 ([`first-run.md`](../../../test-cases/first-run.md)).
- **The walk** (the user, 2026-11-28 to 2026-11-30): the FR cases passed, those that need a real grant on a local
  release build; the findings are in the global plan's conclusions.
