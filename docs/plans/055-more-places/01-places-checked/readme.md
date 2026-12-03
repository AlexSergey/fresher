# 055/01 — The places, checked

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-03 · **Modules:** docs

Each candidate place of the draft read on the developer's Mac, read-only, before any row is written (the draft's call
1). The design: [`../00-design.md`](../00-design.md), "What was found on a real Mac".

## Steps

| #   | Step                                         | Status  |
| --- | -------------------------------------------- | ------- |
| 01  | [The read of the Mac](./01-real-mac-read.md) | ✔️ done |

## Conclusions

**Done on 2026-12-03.** Six places found, five built in plans 02 and 03: Playwright's browsers (3.6 GB), Puppeteer's
browsers (1.0 GB, not in the draft), node-gyp's headers (339 MB), TypeScript's types (419 MB),
Cursor's support-folder caches (from an install since removed). Deno's cache (56 KB) was found but is not built (its folder holds user data; deferred). Not on the Mac, so deferred: pnpm, Bun, uv, Poetry,
Composer, Maven, NuGet, ESLint; Visual Studio Code, Slack, Discord, Notion, Figma, Edge, Brave, Vivaldi, Arc; pyenv,
asdf, mise, volta; Colima, Podman. Microsoft Teams is installed but sandboxed (its container is not read).
