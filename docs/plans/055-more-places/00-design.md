# 055 — More places: tools' caches, apps' caches, toolchains, runtimes: the design

**Status:** 🔨 in progress · **Version:** 0.3.0 · **Date:** 2026-12-03 · **Modules:** modules, testing, sandbox,
app/ui, docs

## Intent

Testers expect the many small places of a developer's Mac found ([many small places](../../ideas/many-small-places.md),
[.NET and NuGet](../../ideas/dotnet-nuget-packages.md)), and five deferred items are due after 0.2.0. Most of the work
is new rows in existing tables; no new module. The draft ([`readme.md`](./readme.md)) listed the candidates; the user
approved it on 2026-12-03 with every agent's call taken as recommended, the first being that **only rows checked on a
real install are built**.

## Goals

1. New rows in `dev-caches/tools.toml` and `app-caches/apps.toml` for every candidate found on a real install, each
   pinned in fixtures and a case file.
2. Every row meets the bar of any category: a proven owner, regenerable, a danger level, no "Other".
3. A candidate nobody could check on a real Mac stays deferred, named in its file with the reason "not checked on a
   real install".

## Non-goals

- The candidates not on the developer's Mac (the table below): deferred, each with what doing it needs.
- The tools' own clean commands (`pnpm store prune`, `uv cache clean`, `dotnet nuget locals all --clear`): the module
  never runs a tool's command (call 7).
- Places that need the walk to report a link's target (SDKMAN, fnm), containers, system-wide places: they stay
  deferred.
- NuGet's package versions per project and .NET SDKs: they stay in the idea.

## What was found on a real Mac

Plan 01, read-only, on the developer's Mac on 2026-12-03 (`ls -la`, `du -sh`, `which`; nothing opened but folder
listings, nothing changed, no tool's command run). Sizes are `du -sh`'s.

**Tools' caches** (the draft's `dev-caches` rows):

| Candidate             | Place looked at                                                                         | Found                                                                                                                                                                                                                                        |
| --------------------- | --------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Playwright's browsers | `~/Library/Caches/ms-playwright`                                                        | **yes, 3.6 GB**: `.links/` (four files named by a hash), `chromium-1217` … `chromium-1255`, `chromium_headless_shell-*`, `firefox-*`, `webkit-*`, `ffmpeg-*`; each version folder holds `INSTALLATION_COMPLETE` and `DEPENDENCIES_VALIDATED` |
| node-gyp's headers    | `~/Library/Caches/node-gyp`                                                             | **yes, 339 MB**: six folders named by a Node version (`20.16.0` … `24.15.0`), each holding `include/` and `installVersion`                                                                                                                   |
| TypeScript's types    | `~/Library/Caches/typescript`                                                           | **yes, 419 MB**: seven folders named by a TypeScript version (`5.4` … `6.0`), each holding `package.json`, `package-lock.json` and `node_modules/`                                                                                           |
| Deno                  | `~/Library/Caches/deno`, `~/.deno`                                                      | **yes, 56 KB**, not built (call 17): the first: `dep_analysis_cache_v2`, `node_analysis_cache_v2`, `npm/` (empty); `deno` installed by Homebrew                                                                                                                   |
| ESLint                | `~/Library/Caches/eslint`, `~/.eslintcache`                                             | no                                                                                                                                                                                                                                           |
| pnpm's store          | `~/Library/pnpm/store`, `~/Library/Caches/pnpm`, `~/.local/share/pnpm`, `~/.pnpm-store` | no; no `pnpm`                                                                                                                                                                                                                                |
| Bun                   | `~/.bun/install/cache`                                                                  | no; no `bun`                                                                                                                                                                                                                                 |
| uv                    | `~/.cache/uv`, `~/Library/Caches/uv`                                                    | no; no `uv`                                                                                                                                                                                                                                  |
| Poetry                | `~/Library/Caches/pypoetry`                                                             | no; no `poetry`                                                                                                                                                                                                                              |
| Composer              | `~/Library/Caches/composer`, `~/.composer/cache`                                        | no; no `composer`                                                                                                                                                                                                                            |
| Maven                 | `~/.m2/repository`                                                                      | no; no `mvn`                                                                                                                                                                                                                                 |
| NuGet                 | `~/.nuget`, `~/.local/share/NuGet`                                                      | no; no `dotnet`                                                                                                                                                                                                                              |

Seen beside them, not in the draft: **Puppeteer's browsers**, `~/.cache/puppeteer`, **1.0 GB**: `chrome/` holding
three folders `mac_arm-<version>` (343 to 370 MB each), each holding `chrome-mac-arm64/` (call 6). Also in `~/.cache`:
`prisma` (132 MB) and `gem` (21 MB), and a few folders of a few megabytes: recorded in the idea, not built.

**Apps' caches** (the draft's `app-caches` rows):

| Candidate          | Place looked at                                                                         | Found                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| ------------------ | --------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Cursor             | `~/Library/Application Support/Cursor`                                                  | **yes, 43 MB**, from an install since removed: `Cache/` (21 MB, holding `Cache_Data`), `Code Cache/`, `GPUCache/` (5.6 MB), `DawnGraphiteCache/`, `DawnWebGPUCache/`, `CachedData/` (13 MB, one folder named by a commit hash), beside `Cookies`, `Local Storage/`, `Session Storage/`, `User/`, `Preferences`, `logs/`. The app's id `com.todesktop.230313mzl4w4u92` is the name of its folders in `Caches`, `Preferences` and `Saved Application State`, all made the same day as the support folder (call 11) |
| Microsoft Teams    | `/Applications/Microsoft Teams.app`, `~/Library/Containers/com.microsoft.teams2`        | installed, id `com.microsoft.teams2`, a sandboxed app: its caches are inside its container, which is not read (call 15)                                                                                                                                                                                                                                                                                                                                                                                          |
| Visual Studio Code | `~/Library/Application Support/Code`, `~/Library/Caches/com.microsoft.VSCode`           | no                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Slack              | `~/Library/Application Support/Slack`, `~/Library/Containers/com.tinyspeck.slackmacgap` | no                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Discord            | `~/Library/Application Support/discord`                                                 | no                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Notion             | `~/Library/Application Support/Notion`                                                  | no                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Figma              | `~/Library/Application Support/Figma`                                                   | no                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Edge               | `~/Library/Application Support/Microsoft Edge`, `~/Library/Caches/Microsoft Edge`       | no                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Brave              | `~/Library/Application Support/BraveSoftware`, `~/Library/Caches/BraveSoftware`         | no                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Vivaldi            | `~/Library/Application Support/Vivaldi`, `~/Library/Caches/Vivaldi`                     | no                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Arc                | `~/Library/Application Support/Arc`, `~/Library/Caches/Arc`                             | no                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |

**Toolchains and runtimes**:

| Candidate | Place looked at                            | Found           |
| --------- | ------------------------------------------ | --------------- |
| pyenv     | `~/.pyenv/versions`                        | no; no `pyenv`  |
| asdf      | `~/.asdf/installs`                         | no; no `asdf`   |
| mise      | `~/.local/share/mise/installs`             | no; no `mise`   |
| volta     | `~/.volta/tools/image/node`                | no; no `volta`  |
| Colima    | `~/.colima`, `~/.lima`                     | no; no `colima` |
| Podman    | `~/.local/share/containers/podman/machine` | no; no `podman` |

So five rows are built: Playwright, Puppeteer, node-gyp and TypeScript in `dev-caches`, Cursor in `app-caches`. Deno
was found but is not built (call 17).
Plan 04 (toolchains and runtimes) has nothing checked and is closed; every other candidate stays deferred.

## What the code has today

- **`dev-caches`** (`modules/dev-caches`, plan 018): a table `tools.toml`, one row per offered folder (`id`,
  `category`, `tool`, `folder`, `path`, `sign-at`, `sign`, `comes-back`, `app`, `name`), checked when the module is
  built (`tools.rs`, `ToolsError`); each folder claimed whole and offered only when it holds every name of its sign
  (`decide.rs`, nine rows). Categories and danger levels are code (`categories.rs`, nine today); icons are code
  (`lib.rs`, `icon`). `comes-back` is `download` or `build` and picks the finding's reason
  (`dev-caches.finding.reason-download` / `-build`). A `path` ending in `*` matches one name; a `name` shape
  (`project-hash` only, `name.rs`) filters the matched names and gives the title its `{project}` (Xcode's derived
  data). What the user confirms goes to the Trash (`Removal::MoveToTrash`); the module never runs a tool's command.
- **`app-caches`** (`modules/app-caches`, plans 030 and 034): `apps.toml`, one row per app (`id`, `category`
  `browsers` or `web-engine`, `bundle-id`, `folder`, `path` with one `*` at most for a profile, `caches`): only a
  folder named in `caches`, only while the app with that id is installed, and only while it and its helpers are
  closed; the folder is emptied into the Trash (`Removal::EmptyFolder`). Adding an app is a row, fixture homes
  (`fixtures/homes/app-caches-tables-*.toml`) and case-file cases; no code.
- **`unused-toolchains`** (plan 024): every manager is code (`pointers/rustup.rs`, `nvm.rs`, `tool_versions.rs`); a
  new manager is a parser, not a row. Nothing to build here (no manager on the Mac).
- **`ToolCommand`** (`fresher-core`, `Removal::ToolCommand`) is run by the cleaner through `CommandRunner`; only the
  `demo` and `trial` modules use it. A real tool's command would need the CLI's place, an access capability, and a
  permanent delete the user did not choose (the Trash is the default, rule 2): not a cheap fit (call 7).
- No other module claims the new places: `app-caches`' and `app-leftovers`' `Caches/*` matches only names shaped as a
  bundle id (`ms-playwright`, `node-gyp`, `typescript`, `deno` are not), and `stale-projects` never looks inside
  `~/Library` or a hidden folder of the home (`place.rs`), so the `node_modules` inside TypeScript's version folders
  stays the row's.

## The design

### 1. Two small additions to `dev-caches`

- **A name shape `version`** (`tools.rs`, `NameShape::Version`; `name.rs`, `fn version(name: &OsStr) -> Option<&str>`):
  two or three groups of ASCII digits joined by `.`, the first of 1 to 3 digits, the others of 1 to 9 (`5.4`,
  `24.15.0`); anything else (`v24.15.0`, `iojs-1.0.0`, `latest`, `5.`, `2024.1`, `1.2.3.4`, a name not UTF-8) does not fit, so it is not claimed (`decide.rs` row 2, unchanged).
  The title of a row with this shape takes `{version}`, the folder's name (`lib.rs`, `title`), as `project-hash` takes
  `{project}`.
- **A way back `install`** (`tools.rs`, `ComesBack::Install`): the folder does not come back by itself; the tool
  downloads it again when the user runs its install command. Its reason key `dev-caches.finding.reason-install`. The
  finding's reason must not say "when it needs it" for a browser that a test cannot start without.

### 2. The new `dev-caches` rows

| Row          | Category                   | Level | Folder       | Path               | Sign                           | Comes back | Name shape |
| ------------ | -------------------------- | ----- | ------------ | ------------------ | ------------------------------ | ---------- | ---------- |
| `playwright` | `dev-caches.test-browsers` | Low   | `app-caches` | `ms-playwright`    | `.links`                       | install    | —          |
| `puppeteer`  | `dev-caches.test-browsers` | Low   | `home`       | `.cache/puppeteer` | `chrome`                       | install    | —          |
| `node-gyp`   | `dev-caches.node-gyp`      | Low   | `app-caches` | `node-gyp/*`       | `installVersion`, `include`    | download   | `version`  |
| `typescript` | `dev-caches.typescript`    | Low   | `app-caches` | `typescript/*`     | `package.json`, `node_modules` | download   | `version`  |

`tool`: `Playwright`, `Puppeteer`, `node-gyp`, `TypeScript`. The rows go after `pip` in `tools.toml`; each
carries a comment with what was seen on the real Mac (as `apps.toml` does). `CATEGORIES` grows from 9 to 12, the three
new ones after `dev-caches.pip` and before the Safe ones, all Low (a download is needed: offline, the next install or
build fails, plan 018's reason for Low); icon `Download` for each.

- **Playwright and Puppeteer** are offered whole: one finding per tool, every browser version inside (call 8).
- **node-gyp and TypeScript** are offered one version folder per finding (`node-gyp/24.15.0`, `typescript/5.4`),
  titled by the version (call 9).
- **Deno is not built**: its folder holds user data beside its caches (call 17).

Nothing else changes in `decide.rs`: a link, a file, a folder not read in full, a socket inside, another owner's entry
or a lock keep or leave the place unclaimed as for every row. No row names an app, so no running-apps read is added.

### 3. The `app-caches` row

```toml
# Checked on Cursor's support folder, left by a real install since removed: these caches beside `Cookies`,
# `Local Storage`, `Session Storage` and `User`. Its id is the name of the same install's folders in `Caches`,
# `Preferences` and `Saved Application State`. `CachedData` is not a row's cache yet (deferred).
[[app]]
id = "cursor"
category = "app-caches.web-engine"
bundle-id = "com.todesktop.230313mzl4w4u92"
folder = "app-support"
path = "Cursor"
caches = ["Cache", "Code Cache", "GPUCache", "DawnGraphiteCache", "DawnWebGPUCache"]
```

After `redis-insight`. Its findings are titled by the installed app's name (`Cursor: GPUCache`), emptied into the
Trash while Cursor is closed (the draft's call 2, already the table's rule). No code changes.

### 4. Exact texts

The two category names below are the built ones: `npm run check:texts` shortened them from "Node.js headers for native
packages" and "Type definitions for your editor".

`modules/dev-caches/locales/en.json` (the keys sit beside their neighbours, in the file's order):

| Key                                        | Text                                                                                                                                                       |
| ------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `dev-caches.test-browsers.name`            | `Browsers for automated tests`                                                                                                                             |
| `dev-caches.test-browsers.line`            | `Browsers your test tools downloaded`                                                                                                                      |
| `dev-caches.test-browsers.what`            | `Copies of Chromium, Firefox and WebKit that Playwright and Puppeteer downloaded to run web tests, often several versions of each.`                        |
| `dev-caches.test-browsers.made-by`         | `Playwright and Puppeteer, tools that drive a browser in automated tests.`                                                                                 |
| `dev-caches.test-browsers.if-removed`      | `Nothing of yours is lost. Your tests cannot start a browser until you install it again.`                                                                  |
| `dev-caches.test-browsers.comes-back`      | `Yes, with one command and a download: npx playwright install, or npx puppeteer browsers install.`                                                         |
| `dev-caches.node-gyp.name`                 | `Headers for native packages`                                                                                                                      |
| `dev-caches.node-gyp.line`                 | `Files npm downloads to build native packages`                                                                                                             |
| `dev-caches.node-gyp.what`                 | `Node.js header files that node-gyp downloads to compile packages with native code, one folder per Node version.`                                          |
| `dev-caches.node-gyp.made-by`              | `node-gyp, the tool npm runs to build packages with native code.`                                                                                          |
| `dev-caches.node-gyp.if-removed`           | `Nothing is lost. Packages already built keep working.`                                                                                                    |
| `dev-caches.node-gyp.comes-back`           | `Yes, node-gyp downloads them again the next time it builds a package for that Node version.`                                                              |
| `dev-caches.typescript.name`               | `Types for your editor`                                                                                                                         |
| `dev-caches.typescript.line`               | `Types your code editor downloaded`                                                                                                                        |
| `dev-caches.typescript.what`               | `Type definitions that TypeScript's language service downloads so your editor can suggest code in JavaScript projects, one folder per TypeScript version.` |
| `dev-caches.typescript.made-by`            | `TypeScript's language service, which code editors run for JavaScript and TypeScript.`                                                                     |
| `dev-caches.typescript.if-removed`         | `Nothing is lost. Your projects and their own packages stay.`                                                                                              |
| `dev-caches.typescript.comes-back`         | `Yes, your editor downloads them again when you open a JavaScript project.`                                                                                |
| `dev-caches.title.playwright`              | `Playwright's browsers`                                                                                                                                    |
| `dev-caches.title.puppeteer`               | `Puppeteer's browsers`                                                                                                                                     |
| `dev-caches.title.node-gyp`                | `Node {version} headers`                                                                                                                                   |
| `dev-caches.title.typescript`              | `TypeScript {version} types`                                                                                                                               |
| `dev-caches.finding.reason-install`        | `{tool} downloads it again when you run its install command.`                                                                                              |
| `dev-caches.enabled.description` (changed) | `Finds the download caches of developer tools, test browsers and Xcode's build data. The tools make them again.`                                           |

Every text is within `scripts/check-texts.ts`' limits (name 48, line 50, what 220, made-by 160, if-removed 240,
comes-back 220, title 64, description 200) and uses no banned word. `app-caches` gains no text.

### 5. Tests

Negative cases first in every file, as everywhere.

- **`dev-caches` unit tests** (`src/name.rs`, `src/tools/tests.rs`, `src/decide/tests.rs`, `src/tests.rs`):
  - negative: `version` refuses `v24.15.0`, `iojs-1.0.0`, `latest`, `5`, `5.`, `.5`, `5..4`, `1.2.3.4`, `1.2.3.4.5`, `2024.1`, a group of
    ten digits, a name not UTF-8; a `version` shape on a path not ending in `*` is `ShapeWithoutStar`; a node-gyp
    folder named `latest` holding the sign is not claimed; a TypeScript folder without `node_modules` is not claimed;
    a Playwright folder without `.links` is not claimed;
  - positive: `version` takes `5.4`, `24.15.0`, `999.1.2`; the shipped table parses with 14 rows and 12 categories;
    the descriptor names the 12 categories in order (the test of nine renamed); a node-gyp version folder is offered
    titled `Node {version} headers` with `version = "24.15.0"`, identity `node-gyp/24.15.0`; a Playwright folder is
    offered with the reason `reason-install` and `tool = "Playwright"`.
- **`dev-caches` fixture homes** (`fixtures/homes/dev-caches-*.toml`) and the golden `fixtures/golden/dev-caches.json`:
  `similar-names` gains `Library/Caches/node-gyp/iojs-1.0.0/{installVersion,include/x}`,
  `Library/Caches/typescript/latest/{package.json,node_modules/x}`, `Library/Caches/ms-playwright-old/.links/x`,
  `.cache/prisma/master/x`; `unsigned` gains each new place without its sign; `caches` gains each new place with its
  sign; `kept` gains a TypeScript version folder holding the system's file (left out `not-yours`). The golden is
  rewritten with `UPDATE_GOLDEN=1` and its diff reviewed.
- **`app-caches` table fixtures** (`fixtures/homes/app-caches-tables-*.toml`, golden `app-caches-tables.json`):
  `not-claimed` gains Cursor installed with `Cookies`, `Local Storage/leveldb/x`, `User/settings.json` and
  `CachedData/<hash>/x`, and Cursor's caches with Cursor not installed; `kept` gains Cursor open (left out
  `app-open`); `offered` gains Cursor's `Cache` and `GPUCache`, identities `cursor/Cache`, `cursor/GPUCache`.
- **Case files**: `fixtures/sandboxes/dev-caches.toml` (negatives: the look-alike names above; positives, one case
  each: Playwright's folder, Puppeteer's folder, a node-gyp version, a TypeScript version, each
  `danger = "low"`, `after-cleanup = "in-trash"`); `fixtures/sandboxes/dev-caches-unsigned.toml` (each new place
  without its sign); `fixtures/sandboxes/app-caches-browsers.toml` (negative "Cursor's own data is never claimed";
  positive "Cursor's cache is emptied", `after-cleanup = "emptied"`). Their goldens (`sandbox-*.json`) and
  `EXPECTED.md` as the autotest writes them. Every path apart from every other case file's.
- **No new core e2e flow and no UI component** (call 14): the rows ride paths plans 018 and 034 already test end to
  end; the UI's test icon table (`app/ui/src/test/category-icons.ts`) gains the three categories (`download`).

### 6. Docs

- `docs/categories/`: new `dev-caches-test-browsers.md`, `dev-caches-node-gyp.md`, `dev-caches-typescript.md`
  (the shape of `dev-caches-npm.md`), their rows in `README.md`; `app-caches-web-engine.md`'s
  table gains Cursor.
- `docs/architecture/modules.md`: `dev-caches`' paragraph says a folder comes back by a download, a build or the
  tool's install command, and names the `version` shape.
- Deferred: `installed-app-caches-more-places.md` loses Cursor and names the apps not checked (with Teams under the
  containers' row); `other-toolchain-versions.md` and `docker-other-runtimes.md` say plan 055 found none on the Mac and
  keep the draft's rules for later; a new `dev-caches-more-tools.md` (pnpm, Bun, uv, Poetry, Composer, Maven, NuGet,
  ESLint; the tools' own commands), its row in `docs/deferred/README.md`.
- Ideas: `many-small-places.md`, `developer-environment-cleaner.md` (Composer: not on the Mac),
  `dotnet-nuget-packages.md`, `installed-app-caches.md`, and their rows.
- `docs/test-cases/more-places.md` (MP-01 to MP-04) and its rows; `docs/manual-testing.md`'s walk items;
  `docs/changelog.md`, "## [Unreleased]".

## Open questions

None: the user delegated every choice (2026-12-03); the calls below answer what came up.

## Decisions

The user, 2026-12-03 (translated): **work autonomously and take the recommended decisions** — the draft is approved
with every agent's call (1 to 5) as written.

## Agent's calls (to check)

The draft's, accepted with it:

1. **Only rows checked on a real install are built**; the rest stay deferred with their reason. *(Accepted.)*
2. **Web-engine apps' caches only while the app is closed**, like the browsers'. *(Accepted; the table's rule.)*
3. **pyenv, asdf, mise and volta at Medium**; SDKMAN, fnm, JDKs and the Android SDK stay deferred. *(Accepted; none
   was on the Mac, so the level waits in the deferred file.)*
4. **`~/.nuget/packages` is not offered whole**: it is every project's restore source; only NuGet's caches.
   *(Accepted; NuGet was not on the Mac.)*
5. **The logs' deferred parts wait**: an installed app's logs under its id need a change in `app-leftovers`' claim.
   *(Accepted.)*

New, from the read of the Mac and the code:

6. **Five rows are built, what the developer's Mac has**: Playwright, Puppeteer, node-gyp and TypeScript in
   `dev-caches`, Cursor in `app-caches`. Puppeteer was not in the draft but was found beside the others (1.0 GB) and
   is the same kind as Playwright. Every other candidate, its layout documented by its tool but absent here, is
   deferred with "not checked on a real install". Prisma's engines and RubyGems' cache in `~/.cache` are recorded in
   the idea, not built.
7. **No tool's own clean command.** The module moves to the Trash, as plan 018 chose: put back works and the user
   chooses a permanent delete. `Removal::ToolCommand` would need each CLI's place, an access capability and a delete
   that cannot be put back; deferred with the tools not checked (`dev-caches-more-tools.md`).
8. **Playwright and Puppeteer share one category, "Browsers for automated tests", Low, offered whole.** A new way back
   `install`: the browsers do not come back by themselves; a test fails until the install command runs, which the
   reason and the category's text say. One finding per tool keeps the row simple; a browser version per finding would
   need a shape per tool and Playwright's `.links` read.
9. **node-gyp and TypeScript offered one version folder per finding**, through a new name shape `version` and the
   version in the title: their root holds nothing but version folders, so there is no sign for the whole, and a
   version per finding lets the user keep the current one.
10. **Deno's sign was `dep_analysis_cache_v2`**, the one name seen on the real Mac; superseded by call 17, Deno is not
    built.
11. **Cursor's row is built from a real install since removed**: its support folder's layout was read, and its id is
    the name of the same install's folders in `Caches`, `Preferences` and `Saved Application State`. The row claims
    only while an app with that id is installed, so a wrong id only keeps. `CachedData` stays deferred, as before.
    Visual Studio Code shares the layout but is not on the Mac: deferred.
12. **Plan 04 (toolchains and runtimes) is closed**: no pyenv, asdf, mise, volta, Colima or Podman on the Mac. The
    draft's rules for them (Medium; a pyenv version any `pyvenv.cfg` points at is kept; the category says a
    virtualenv outside the scanned folders cannot be seen) are written into the deferred files for when one is checked.
13. **pnpm's store and Maven's repository stay among the "never claimed" negatives of plan 018's case file**: beyond
    not being on the Mac, pnpm's store is hard-linked into projects' `node_modules` (removing it frees little while
    projects use it; only pnpm's own prune knows what is unused) and Maven's repository holds what `mvn install` put
    there, which no download brings back. Each needs more than a row; the deferred file says so.
14. **No new core e2e flow, no UI change but the test icon table**: the rows go through the same `decide`, finding and
    removal as plan 018's and 034's rows, whose core e2e and UI paths already run end to end; the module's fixtures,
    the case files and the sandbox autotest pin the new places.
15. **Microsoft Teams stays out**: installed on the Mac, but a sandboxed app whose caches live in its container, which
    Fresher does not read; with the containers' row of the deferred file.
16. **All new categories are Low, none Safe**: each needs a download to come back (plan 018's line between Low and
    Safe), and Playwright's and Puppeteer's need a command.
17. **Deno is not built: its folder holds user data.** `DENO_DIR` (`~/Library/Caches/deno`) also holds `location_data/`
    (the scripts' localStorage) and possibly a default KV database, which no download brings back; a sign that the
    folder has a cache cannot tell that it has nothing else. Offering it needs a "must not hold" sign, so Deno moves to
    `docs/deferred/dev-caches-more-tools.md` (the final review's ruling, 2026-12-03).

## Conclusions

Not written yet.
