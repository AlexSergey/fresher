# 050/01 — Build

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** core, system, engine, app/tauri,
app/ui, scripts, site, docs

Everything the plan builds, in five steps, each one commit with the workspace green. The design:
[`../00-design.md`](../00-design.md).

## Steps

| #   | Step                                              | Status         | Files |
| --- | ------------------------------------------------- | -------------- | ----- |
| 01  | [The command](./01-command.md)                    | ✔️ done        | `crates/core/src/ports.rs`, `crates/system/src/system_ui.rs`, `crates/testing/src/fake_access.rs`, `crates/engine/src/website.rs` (new), `app/tauri/` (command, lists, capability), `app/ui/src/ipc/index.ts` |
| 02  | [The Updates page](./02-updates-page.md)          | ✔️ done        | `app/ui/src/screens/settings/` (page, sidebar, search), `app/ui/src/state/navigation.ts`, `app/ui/src/locales/en.json`, `app/ui/src/design/icons/icons.ts` |
| 03  | [The release date on the site](./03-site-date.md) | ✔️ done        | `scripts/site-pages.ts` (+ test), `site/index.html`, `site/styles.css` |
| 04  | [The docs](./04-docs.md)                          | ✔️ done        | `docs/restrictions/privacy.md`, `docs/architecture/`, `docs/test-cases/` |
| 05  | [e2e](./05-e2e.md)                                | ✔️ done        | `app/ui/e2e/` (visual, axe), the settings baselines |

In order, one at a time.

## Conclusions

Built in five steps, as designed: the command `open_website` (one fixed address, through the system's port), the
Updates page in Settings (found by the search), the release date beside the version on the site (a release without a
well-formed date is refused), the docs, and the page's baselines and axe checks.
