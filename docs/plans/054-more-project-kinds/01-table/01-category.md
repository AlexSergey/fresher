# 054/01/01 — The category and its texts

**Status:** 🔨 built, closes after the user's walk · **Version:** 0.3.0 · **Date:** 2026-12-03 · **Modules:** modules, docs

`modules/stale-projects`: `Category::ToolCaches` (`tool-caches`, id `stale-projects.tool-caches`, **Safe**), fifth in
`Category::ALL`, accepted by `of_table`; `report.rs` builds its descriptor (icon `Project`) and its reason key.
`locales/en.json`: the category's six texts, and the changed `dependencies.what`, `dependencies.made-by`,
`build-output.what` and `enabled.description` (design, section 6). The contract wants the category's page:
`docs/categories/stale-projects-tool-caches.md` (Safe), its catalogue row and `README.md`'s catalogue (`npm run
readme:generate`) come in this step. No row names the category yet, so its reason key comes with the first row (02/01):
the contract refuses a text no run uses.

Tests first, negative first: `of_table("rust-build-cache")` is still `None`; positive: `of_table("tool-caches")`,
the category is Safe and the only Safe one, `no_category_needs_a_capability` counts 5, the contract test passes with
the new texts. Checks: `cargo nextest run -p fresher-module-stale-projects`, clippy, fmt, `npm run check:texts`.

## As built

Commit `81b30458`.

- As designed. The reason key `stale-projects.reason.tool-caches` came with the first row (02/01), as planned.
