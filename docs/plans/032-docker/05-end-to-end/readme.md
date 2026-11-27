# 032/05 — End to end

**Status:** ✔️ done · **Version:** 0.1.0 · **Date:** 2026-11-22 · **Modules:** e2e, app/ui

The whole engine with the `docker` module over a fixture home, and the UI over the core mock: no finding, total or
plan item of Docker's, no program but the read, nothing run while a runtime is down or a scan is restored; the
section, the card, the screen and Copy. The design: [`../00-design.md`](../00-design.md), sections 6, 7 and 9.

## Steps

| #   | Step                              | Status      | Shared files                                                                                    |
| --- | --------------------------------- | ----------- | ----------------------------------------------------------------------------------------------- |
| 01  | [The core e2e](./01-core-e2e.md)  | ✔️ done                    | `crates/e2e/Cargo.toml`                                                                         |
| 02  | [The UI e2e](./02-ui-e2e.md)      | ✔️ done                    | `app/ui/e2e/{core-mock.ts,flows.spec.ts,visual.spec.ts,axe.spec.ts}`, `app/ui/e2e/screenshots/` |

01 and 02 in parallel.

## Conclusions

Done with the plan on 2026-11-27: built, shipped in 0.1.0 and covered by its release run by hand. What was
built and what is still open: the plan's [conclusions](../readme.md#conclusions).
