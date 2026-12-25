# Dependencies

Every dependency of the repository, its version and its licence: what the app ships, what only builds and checks it,
and the tools a machine needs. The rules they must follow are in
[`restrictions/dependencies.md`](./restrictions/dependencies.md); this page is the inventory.

A change that adds, removes or updates a dependency updates this page in the same change. Versions are exact
(`Cargo.toml`, `package.json`); the lock files hold the full trees. Checked against `Cargo.lock`,
`package-lock.json` and `cargo metadata` on 2026-11-16 (plan 008).

## Shipped with the app

### Rust crates

Direct dependencies of the workspace. All are taken from `[workspace.dependencies]` except the Tauri crates, which only
`fresher-app` uses. "Used by" names our crates without the `fresher-` prefix.

| Crate                          | Version | Licence                   | Used by                                                                             |
| ------------------------------ | ------- | ------------------------- | ----------------------------------------------------------------------------------- |
| `crc32fast`                    | 1.5.5   | MIT OR Apache-2.0         | store                                                                               |
| `libc`                         | 0.2.191 | MIT OR Apache-2.0         | macos, scanner, testing                                                             |
| `miniz_oxide`                  | 0.9.1   | MIT OR Zlib OR Apache-2.0 | scanner, store                                                                      |
| `objc2`                        | 0.6.5   | MIT                       | macos                                                                               |
| `objc2-foundation`             | 0.3.2   | MIT                       | macos                                                                               |
| `serde`                        | 1.0.230 | MIT OR Apache-2.0         | app, core, e2e, module-ai-assistants, module-app-caches, module-app-leftovers, module-dev-caches, module-docker, module-downloads, module-jetbrains, module-local-ai-models, module-stale-projects, module-unused-toolchains, module-xcode, rules, sandbox, store, testing |
| `serde_json`                   | 1.0.157 | MIT OR Apache-2.0         | app, cleaner, core, e2e, engine, module-app-caches (tests), module-ai-assistants, module-app-leftovers, module-demo, module-dev-caches, module-device-backups (tests), module-docker, module-downloads, module-jetbrains, module-local-ai-models, module-logs (tests), module-stale-projects, module-temp, module-unused-toolchains (tests), module-xcode (tests), store, testing |
| `tauri`                        | 2.12.5  | Apache-2.0 OR MIT         | app                                                                                 |
| `tauri-plugin-dialog`          | 2.8.4   | Apache-2.0 OR MIT         | app (the folder picker, from Rust only; brings `rfd` and `tauri-plugin-fs`)        |
| `tempfile`                     | 3.27.0  | MIT OR Apache-2.0         | app, cleaner, e2e, macos, sandbox, scanner, store, system, testing                  |
| `thiserror`                    | 2.0.21  | MIT OR Apache-2.0         | app, cleaner, core, engine, macos, module-ai-assistants, module-app-caches, module-app-leftovers, module-demo, module-dev-caches, module-device-backups, module-docker, module-downloads, module-jetbrains, module-local-ai-models, module-logs, module-stale-projects, module-temp, module-trial, module-unused-toolchains, module-user-data, module-xcode, rules, sandbox, scanner, store, testing |
| `toml`                         | 1.2.1   | MIT OR Apache-2.0         | app (its build script and the script's tests), module-ai-assistants, module-app-caches, module-app-leftovers, module-dev-caches, module-docker, module-downloads, module-jetbrains, module-local-ai-models, module-stale-projects, module-unused-toolchains, module-xcode, rules, sandbox, testing |
| `tracing`                      | 0.1.44  | MIT                       | app, cleaner, diagnostics, e2e (tests), engine, macos, module-device-backups, module-downloads, scanner, store, system |
| `ts-rs`                        | 12.0.1  | MIT                       | app, core, sandbox                                                                  |

The full tree is `Cargo.lock`: 510 packages for every platform, our own crates included. Every licence in it is on the
allowlist, or is a choice (`A OR B`) that includes an allowed one, except the MPL-2.0 crates that Tauri needs:
`cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext` and `selectors`, accepted by the user on 2026-11-15
([`restrictions/dependencies.md`](./restrictions/dependencies.md), "MPL-2.0 for five crates of Tauri"). `cargo deny
check` checks the whole tree on every push.

### npm packages

The production dependencies of `app/ui`, bundled into the UI.

| Package           | Version | Licence           |
| ----------------- | ------- | ----------------- |
| `@tauri-apps/api` | 2.12.4  | Apache-2.0 OR MIT |
| `lucide-react`    | 1.70.0  | ISC               |
| `react`           | 19.3.1  | MIT               |
| `react-dom`       | 19.3.1  | MIT               |

Their only transitive package is `scheduler` 0.28.0 (MIT). `npm run check:notices` refuses a production package
under a licence outside the allowlist (plan 013/03/01).

### Licence notices

Every build carries the licence texts of the Rust crates and npm packages above, generated by `npm run
notices:generate` into `app/ui/src/screens/settings/notices.generated.json` and shown under Settings → About; the five
MPL-2.0 crates are named there with the address of their source.

## Build and checks only

Never shipped: they build, test and check the code. `fresher-e2e` and `fresher-testing` are our own test crates;
`fresher-testing` and `fresher-sandbox` are also normal dependencies of `fresher-app`, used by its sandbox mode in
debug builds only (`docs/hacks/README.md`, "The demo module linked in release builds"). As normal dependencies they
bring their own (`tempfile`, `toml`, `libc`, `serde_json`) into the release build's dependency graph, though the code
that uses them is compiled out of it. The app now names `serde`, `serde_json` and `tempfile` itself too, for the
development run record (`app/tauri/src/dev_runs/`), compiled in debug builds only.

### Rust crates

| Crate         | Version | Licence           | Used by                                                                       |
| ------------- | ------- | ----------------- | ----------------------------------------------------------------------------- |
| `criterion`   | 0.8.2   | Apache-2.0 OR MIT | the benches of `scanner` (default features off)                               |
| `proptest`    | 1.12.0  | MIT OR Apache-2.0 | tests of `cleaner`, `core`, `diagnostics`, `engine`, `macos`, `module-app-caches`, `module-app-leftovers`, `module-dev-caches`, `module-docker`, `module-downloads`, `module-jetbrains`, `module-logs`, `module-stale-projects`, `module-temp`, `module-xcode`, `rules`, `scanner`, `store` and `system` |
| `tauri-build` | 2.7.4   | Apache-2.0 OR MIT | the build script of `fresher-app`                                             |
| `trybuild`    | 1.0.125 | MIT OR Apache-2.0 | the compile-fail tests of `cleaner` and `core`                                |

### npm packages: the UI (`app/ui`)

| Package                     | Version | Licence    |
| --------------------------- | ------- | ---------- |
| `@axe-core/playwright`      | 4.14.0  | MPL-2.0    |
| `@playwright/test`          | 1.65.1  | Apache-2.0 |
| `@testing-library/dom`      | 10.4.2  | MIT        |
| `@testing-library/jest-dom` | 7.0.1   | MIT        |
| `@testing-library/react`    | 16.3.3  | MIT        |
| `@types/react`              | 19.3.0  | MIT        |
| `@types/react-dom`          | 19.3.0  | MIT        |
| `@vitejs/plugin-react`      | 6.3.0   | MIT        |
| `@vitest/coverage-v8`       | 5.1.0   | MIT        |
| `happy-dom`                 | 21.0.4  | MIT        |
| `typescript`                | 6.0.3   | Apache-2.0 |
| `vite`                      | 8.3.8   | MIT        |
| `vitest`                    | 5.1.0   | MIT        |

### npm packages: the repository (root)

| Package                           | Version | Licence           |
| --------------------------------- | ------- | ----------------- |
| `@commitlint/cli`                 | 21.2.4  | MIT               |
| `@commitlint/config-conventional` | 21.2.4  | MIT               |
| `@eslint-react/eslint-plugin`     | 5.30.2  | MIT               |
| `@eslint/js`                      | 10.0.1  | MIT               |
| `@eslint/json`                    | 2.1.1   | Apache-2.0        |
| `@tauri-apps/cli`                 | 2.12.4  | Apache-2.0 OR MIT |
| `@types/node`                     | 26.6.6  | MIT               |
| `@vitest/eslint-plugin`           | 1.6.28  | MIT               |
| `eslint`                          | 10.15.0 | MIT               |
| `eslint-config-flat-gitignore`    | 2.4.0   | MIT               |
| `eslint-config-prettier`          | 10.1.8  | MIT               |
| `eslint-plugin-check-file`        | 3.3.2   | Apache-2.0        |
| `eslint-plugin-import-lite`       | 0.6.0   | MIT               |
| `eslint-plugin-jsx-a11y-x`        | 0.2.0   | MIT               |
| `eslint-plugin-no-only-tests`     | 3.4.0   | MIT               |
| `eslint-plugin-package-json`      | 1.14.0  | MIT               |
| `eslint-plugin-perfectionist`     | 5.13.0  | MIT               |
| `eslint-plugin-playwright`        | 2.12.2  | MIT               |
| `eslint-plugin-prettier`          | 5.5.7   | MIT               |
| `eslint-plugin-regexp`            | 3.3.3   | MIT               |
| `eslint-plugin-sonarjs`           | 4.2.2   | LGPL-3.0-only     |
| `eslint-plugin-testing-library`   | 7.16.2  | MIT               |
| `eslint-plugin-unicorn`           | 79.0.0  | MIT               |
| `globals`                         | 17.14.0 | MIT               |
| `husky`                           | 9.1.7   | MIT               |
| `knip`                            | 6.45.1  | ISC               |
| `lint-staged`                     | 17.6.0  | MIT               |
| `prettier`                        | 3.10.1  | MIT               |
| `typescript`                      | 6.0.3   | Apache-2.0        |
| `typescript-eslint`               | 8.72.2  | MIT               |

The root `package.json` has an `overrides` entry that gives `@typescript-eslint/typescript-estree`,
`eslint-plugin-jsx-a11y-x` and `eslint-plugin-sonarjs` `minimatch` `^11.0.8`, the major `eslint` uses, because their own
range holds an advisory. Remove it when those plugins raise their `minimatch` range (checked with each dependency
update).

### Licences outside the allowlist, in development packages

The installed npm tree (385 packages) is mostly MIT, Apache-2.0, ISC and BSD. These are not on the allowlist; none of
them ships in the app, so they are allowed as development tools
([`restrictions/dependencies.md`](./restrictions/dependencies.md), "Any open-source licence for development tools"):

| Package                                        | Licence       | Pulled in by                                       |
| ---------------------------------------------- | ------------- | -------------------------------------------------- |
| `eslint-plugin-sonarjs`                        | LGPL-3.0-only | direct                                             |
| `@sonarsource/analyzer-commons-configurations` | LGPL-3.0-only | `eslint-plugin-sonarjs`                            |
| `@axe-core/playwright`                         | MPL-2.0       | direct (the accessibility specs)                   |
| `axe-core`                                     | MPL-2.0       | `eslint-plugin-jsx-a11y-x`, `@axe-core/playwright` |
| `lightningcss`, `lightningcss-darwin-arm64`    | MPL-2.0       | `vite` (CSS transforms at build)                   |
| `minimatch`, `@isaacs/nonrecursive-glob-match` | BlueOak-1.0.0 | the lint tooling                                   |
| `argparse`                                     | Python-2.0    | the lint tooling                                   |
| `caniuse-lite`                                 | CC-BY-4.0     | the build tooling (browser data)                   |
| `spdx-exceptions`                              | CC-BY-3.0     | the lint tooling (licence data)                    |

## Tools on the machine

Installed once per machine ([`quality.md`](./quality.md), "Setting up a machine"); not part of any lock file.

| Tool             | Version  | Licence           | What for                                              |
| ---------------- | -------- | ----------------- | ----------------------------------------------------- |
| Rust toolchain   | pinned   | MIT OR Apache-2.0 | `rust-toolchain.toml`, with `rustfmt`, `clippy`, llvm |
| Node             | `.nvmrc` | MIT               | the UI and the repository scripts                     |
| `cargo-about`    | 0.9.3    | MIT OR Apache-2.0 | the Rust crates' licence notices (`about.toml`)       |
| `cargo-deny`     | 0.20.2   | MIT OR Apache-2.0 | licences, advisories, bans                            |
| `cargo-machete`  | 0.9.2    | MIT               | unused Rust dependencies                              |
| `cargo-nextest`  | 0.9.149  | Apache-2.0 OR MIT | the Rust test runner                                  |
| `cargo-llvm-cov` | 0.9.1    | Apache-2.0 OR MIT | Rust coverage                                         |
| `gitleaks`       | 8.30.1   | MIT               | secrets in staged changes                             |
| `typos-cli`      | 1.51.1   | Apache-2.0 OR MIT | spelling                                              |
| `taplo`          | 0.10.0   | MIT               | TOML formatting                                       |
| `actionlint`     | 1.7.12   | MIT               | GitHub Actions workflows                              |
| `shellcheck`     | 0.11.0   | GPL-3.0-or-later  | lint for shell scripts (`*.sh`); a tool, not linked   |
| `ffmpeg`         | 7.1.1    | GPL-2.0-or-later  | `npm run demo:record` only; never shipped             |
| Xcode's command-line tools: `codesign`, `xcrun notarytool`, `xcrun stapler`, `spctl`, `security` | the macOS runner's | Apple's | signing, notarizing, stapling and checking a release (`.github/workflows/release.yml`, `npm run check:bundle`, plan 048); part of macOS and Xcode, installed by nothing here |
| `rsvg-convert` (librsvg) | 2.62.2 | LGPL-2.1-or-later | renders `assets/social-preview.svg`, the app icons' source from `docs/mockups/0.1.0/logo.svg` and the disk image's background `app/tauri/dmg/background.svg`, by hand; not needed to build or test |

`ffmpeg` is installed by the developer (`brew install ffmpeg`), not by the repository. 7.1.1 is the Homebrew build
checked on 2026-11-22; its licence is GPL-2.0-or-later as Homebrew builds it (LGPL-2.1-or-later without
`--enable-gpl`). Only `npm run demo:record` uses it, to encode the recordings; it is never shipped.

## GitHub Actions

The actions the workflows run (`.github/workflows/`, `.github/actions/setup`), each pinned to a full commit SHA with
its version in a comment ([`quality.md`](./quality.md), "Layer 5"). They run on GitHub's runners; none is shipped.

| Action                            | Version | Licence           | What for                                                       |
| --------------------------------- | ------- | ----------------- | -------------------------------------------------------------- |
| `actions/checkout`                | 7.0.1   | MIT               | every job                                                      |
| `actions/setup-node`              | 7.1.0   | MIT               | Node from `.nvmrc`, the npm cache                              |
| `Swatinem/rust-cache`             | 2.9.3   | LGPL-3.0          | the cargo cache (off in the release workflow)                  |
| `taiki-e/install-action`          | 2.90.5  | Apache-2.0 OR MIT | the cargo tools and typos, checked by checksum                 |
| `actions/upload-artifact`         | 7.0.2   | MIT               | the coverage and e2e reports; the release's files              |
| `actions/download-artifact`       | 8.0.2   | MIT               | the release's files, from the build job to the release job     |
| `actions/attest-build-provenance` | 4.2.2   | MIT               | the release's build provenance (`gh attestation verify`)       |
| `github/codeql-action`            | 4.39.3  | MIT               | CodeQL                                                         |

## The website

What the website, getfresher.app, uses (plan [046](./plans/046-website/readme.md)). None of it is part of the app.

| Dependency  | Version                    | Licence             | What for                                                                                                                                                       |
| ----------- | -------------------------- | ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `lftp`      | Ubuntu's package, unpinned | GPL-3.0-or-later    | uploads the built site to the hosting over FTPS or SFTP in `.github/workflows/site.yml`; installed from the runner's `apt`, never a third-party action         |
| GoatCounter | the hosted service         | EUPL-1.2 (its code) | counts the site's page views and download clicks without cookies; its script `https://gc.zgo.at/count.js` is the only script the site loads from another host |

The site uses the system's fonts: no font file is downloaded or committed. `scripts/site.ts` needs Node alone (no
npm package).

## The Homebrew tap

What the tap `AlexSergey/homebrew-tap` uses (plan [049](./plans/049-homebrew-tap/readme.md)). None of it is part of
the app.

| Dependency   | Version                          | Licence                           | What for                                                                                                                                     |
| ------------ | -------------------------------- | --------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| Homebrew     | the macOS runner's own, unpinned | BSD-2-Clause                      | `brew style` and `brew audit --cask --online` on the cask in `.github/workflows/homebrew.yml`; it installs nothing the app or the build uses |
| `ssh`, `git` | the Ubuntu runner's own          | BSD (OpenSSH), GPL-2.0-only (git) | push the cask to the tap with its deploy key, GitHub's host key pinned in the workflow                                                       |

`scripts/homebrew-cask.ts` needs Node alone (no npm package).
