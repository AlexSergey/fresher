# 032/02 — The module

**Status:** ✔️ done · **Version:** 0.1.0 · **Date:** 2026-11-22 · **Modules:** modules, testing, docs

`modules/docker` (`fresher-module-docker`, group Development): its table of runtimes, its texts, the reading of
Docker's answer, the decision of when a runtime is asked, the insight it describes, its fixtures and golden. It is
registered in the app in 04/03, with its case files (the app's test wants a case file for every registered module).
The design: [`../00-design.md`](../00-design.md), sections 2 to 5.

## Steps

| #   | Step                                                        | Status      | Shared files                          |
| --- | ----------------------------------------------------------- | ----------- | ------------------------------------- |
| 01  | [The crate, the table and the texts](./01-crate.md)         | ✔️ done                    | `Cargo.lock`, `docs/dependencies.md`  |
| 02  | [The answer, the decision and the insight](./02-decision.md) | ✔️ done                    | `modules/docker/` only                |
| 03  | [Fixtures, golden and the contract](./03-fixtures.md)       | ✔️ done                    | `Cargo.lock`                          |

In order: 01, then 02, then 03.

## Conclusions

Done with the plan on 2026-11-27: built, shipped in 0.1.0 and covered by its release run by hand. What was
built and what is still open: the plan's [conclusions](../readme.md#conclusions).
