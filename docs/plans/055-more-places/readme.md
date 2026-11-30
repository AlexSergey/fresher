# 055 — More places: tools' caches, apps' caches, toolchains, runtimes

**Status:** 📝 draft · **Version:** 0.3.0 · **Date:** 2026-11-30 · **Modules:** modules, core, testing, sandbox, e2e,
app/ui, docs

A one-file draft: the design in short, with the recommended decisions taken as agent's calls. Plans, steps and
`00-design.md` are written when the draft is approved.

## Intent

Testers expect the many small places of a developer's Mac found ([many small places](../../ideas/many-small-places.md),
[.NET and NuGet](../../ideas/dotnet-nuget-packages.md)), and five deferred items are due after 0.2.0. Most of the work
is new rows in existing tables; no new module.

## Goals

1. New rows in `dev-caches/tools.toml`, `app-caches/apps.toml` and `unused-toolchains/toolchains.toml`, each checked
   on a real install before it is pinned in fixtures.
2. Every row meets the bar of any category: a proven owner, regenerable, a danger level, no "Other".
3. A row nobody can check on a real Mac stays deferred, named in its file.

## Non-goals

- Places that need the walk to report a link's target (SDKMAN, fnm), containers, system-wide places: they stay
  deferred.
- NuGet's package versions per project and .NET SDKs: they need reading every project's `project.assets.json` and
  `global.json`; they stay in the idea.

## Design

| Table                  | New rows                                                                                         | Level |
| ---------------------- | ------------------------------------------------------------------------------------------------ | ----- |
| `dev-caches/tools.toml` | NuGet (`~/.nuget/packages` is not one: only `http-cache`, `plugins-cache`, `v3-cache`), pnpm store, Bun, uv, Poetry, Deno, Composer, Maven `~/.m2/repository`, Playwright browsers, node-gyp, TypeScript's and ESLint's caches under `~/Library/Caches` | Safe / Low |
| `app-caches/apps.toml`  | web-engine apps' `Cache`, `Code Cache`, `GPUCache`: Visual Studio Code, Cursor, Slack, Discord, Microsoft Teams, Notion, Figma; browsers: Edge, Brave, Vivaldi, Arc | Safe, only while the app is closed |
| `unused-toolchains/toolchains.toml` | pyenv (a version no `.python-version`, global file or virtualenv's `pyvenv.cfg` points at), asdf and mise installs (`.tool-versions`, `mise.toml`), volta's Node versions | Medium |
| `docker/runtimes.toml`  | Colima and Podman machines, only if a Mac with them can be checked read-only | — |

- Where a tool has its own clean command (`pnpm store prune`, `uv cache clean`, `dotnet nuget locals all --clear`),
  the row prefers it through the cleaner's tool commands when the CLI is installed, as Docker's rows do.
- pyenv: a version used by a virtualenv outside the scanned folders cannot be seen, so the category says so and stays
  Medium; a version with any `pyvenv.cfg` pointing at it is kept.
- Each table's case file gains its rows; the deferred files `other-toolchain-versions`, `installed-app-caches-more-places`
  and `docker-other-runtimes` lose the rows this plan builds.

## Plans (after approval)

| #   | Plan                 | What                                                                       |
| --- | -------------------- | -------------------------------------------------------------------------- |
| 01  | The places, checked  | each candidate read on a real install; what is not checkable stays deferred |
| 02  | Tools' caches        | `dev-caches` rows, own commands, fixtures, texts                           |
| 03  | Apps' caches         | `app-caches` rows, fixtures, texts                                         |
| 04  | Toolchains, runtimes | pyenv, asdf, mise, volta; Colima and Podman if checked                     |
| 05  | Docs and walk        | the catalogue, deferred files, test cases, the sandbox walks               |

02, 03 and 04 are independent and can run in parallel after 01.

## Ideas and deferred items this touches

[Many small places](../../ideas/many-small-places.md), [.NET and NuGet](../../ideas/dotnet-nuget-packages.md) (caches
only), [unused toolchain versions](../../ideas/unused-toolchain-versions.md), [caches of installed
apps](../../ideas/installed-app-caches.md); deferred
[other toolchains](../../deferred/other-toolchain-versions.md),
[more places of apps' caches](../../deferred/installed-app-caches-more-places.md),
[Docker's other runtimes](../../deferred/docker-other-runtimes.md).

## Decisions

None yet.

## Agent's calls (to check)

1. **Only rows checked on a real install are built**; the rest stay deferred with their reason.
2. **Web-engine apps' caches only while the app is closed**, like the browsers'.
3. **pyenv, asdf, mise and volta at Medium**; SDKMAN, fnm, JDKs and the Android SDK stay deferred.
4. **`~/.nuget/packages` is not offered whole**: it is every project's restore source; only NuGet's caches.
5. **The logs' deferred parts wait**: an installed app's logs under its id need a change in `app-leftovers`' claim.

## Conclusions

Not written yet.
