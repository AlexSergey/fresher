# 045/04 — Docs, test cases and the walk

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** docs

What changed, written where it is looked for; the cases a person runs every release; the user's walk with the two
real copies of the app that started the plan; the conclusions. The design: [`../00-design.md`](../00-design.md);
open questions 2 and 3.

## Steps

| #   | Step                                                    | Status   | Shared files |
| --- | ------------------------------------------------------- | -------- | ------------ |
| 01  | [Docs and test cases](./01-docs-and-test-cases.md)      | ✔️ done | `docs/architecture/`, `docs/categories/`, `docs/restrictions/deletion-safety.md`, `docs/deferred/`, `docs/test-cases/` |
| 02  | [The user's walk and the conclusions](./02-walk.md)     | ✔️ done     | `docs/plans/045-uninstall-everything/`, `docs/plans/README.md`, `docs/test-cases/README.md` |

01, then 02.

## Conclusions

- **Built**: the architecture, the categories, the deletion-safety rule and the deferred items as built; the cases
  EV-01 to EV-06 ([`uninstall-everything.md`](../../../test-cases/uninstall-everything.md)); the known issue of a part
  kept for another reason counted on the older copy's row.
- **The walk** (the user, 2026-11-27 to 2026-11-30, with the two real copies of the app that started the plan): it
  passed. It changed the Apps list: the copies of one app stay together and are marked (`40d94769`, `78d616e7`), and an
  "Added {date}" line was tried and taken back. Both are in the global plan's conclusions.
