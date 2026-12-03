# 055/02/02 — The rows, categories and texts

**Status:** 🔨 built · **Version:** 0.3.0 · **Date:** 2026-12-03 · **Modules:** modules, app/ui

The rows `playwright`, `puppeteer`, `node-gyp`, `typescript` in `tools.toml` after `pip`, each with a comment
of what was seen on the real Mac (design 2); `CATEGORIES` from 9 to 12 (`test-browsers`, `node-gyp`, `typescript`,
all Low, after `pip`); `icon` gives each `Download`; every text of design 4 in `locales/en.json`, and
`dev-caches.enabled.description` changed; the module's doc comment names the new places. The UI's test icon table
(`app/ui/src/test/category-icons.ts`) gains the three categories as `download`.

Tests first: the shipped table parses with 14 rows; the descriptor names the 12 categories in order (the test of nine
renamed); every row's title key and every category's six keys are in the locale file (the existing contract test).
Checks: `cargo nextest run -p fresher-module-dev-caches`, clippy, fmt, `npm run check:texts`,
`npx vitest run app/ui/src/product/category-icon`.

**Built** (`af437418`): as designed, with two category names shortened by `npm run check:texts`: "Headers for native packages" (node-gyp) and "Types for your editor" (TypeScript). The UI test icon table was a separate commit (`cc982ead`).

**Fixed after the final review**: the `deno` row, its category, texts and icon were removed (its folder holds user data,
design call 17); the `version` shape takes two or three groups, the first of 1 to 3 digits.
