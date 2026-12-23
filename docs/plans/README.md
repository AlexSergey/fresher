# Plans

Every plan of the repository lives here. Before writing a plan, read [goal.md](../goal.md), [rules.md](../rules.md),
[architecture/](../architecture/README.md) and [restrictions/](../restrictions/README.md).

## Format

- A **global plan** is a numbered folder `NNN-<name>/` with `readme.md` (header, goal, its plans in order,
  conclusions) and `00-design.md` (the design it argues from).
- Inside it, each **plan** is a folder `NN-<name>/` with `readme.md` (header, its steps in order, conclusions) and one
  file per **step**: `NN-<name>.md`.
- Every global plan, plan and step opens with the same header:

  ```
  **Status:** <status> · **Version:** <target version> · **Date:** YYYY-MM-DD · **Modules:** <what it touches>
  ```

- Statuses: 📝 draft · ✅ approved · 🔨 in progress · ⏸ hold · ✔️ done · 🔒 closed (stopped, with the reason) ·
  ❌ failed (tried, did not work; linked to `../postmortem/`).
- A plan that adds or changes a module or a category lists its case file, `fixtures/sandboxes/<feature>.toml`, among
  its files, and its finish runs `npm run dev:sandbox -- <feature>` and walks `EXPECTED.md` by hand
  ([`../testing.md`](../testing.md), "Sandboxes").
- A step is small enough for one session and one commit: the files, the interfaces it produces for later steps, the
  checks that prove it is done.
- Every global plan runs in one branch `feat/NNN-<name>` and is squash-merged into `main` once, when it is done
  ([`../workflow.md`](../workflow.md)).

## Design

`00-design.md` covers the intent (the user's task, translated into English), goals, non-goals, the design itself, and
ends with:

- **Open questions** — what cannot be decided without the user.
- **Decisions** — the user's answers, dated. Not revisited.
- **Agent's calls (to check)** — choices made without the user, each waiting for a confirm or an overrule.

Only ✅ approved plans are implemented. A plan is ✔️ done when its **Conclusions** section is written (what was
measured, decided, learned) and the user has looked at its result.

## Priority list

Rows are in priority order: the order they are implemented in — 001, then 002. The 📝 drafts below them are listed by
number; their order is set when they are approved.

**Versions.** The version was reset to 0.1.0 on 2026-11-16 and stays there while the app is built: plans do not bump
it (the user's decision: nobody has tested the app or looked for its bugs yet). The versions in the plans done before
then (0.0.1 to 0.5.5) are kept as history; the "Version" of a plan not yet done is not a target any more. The first
release is 0.1.0, for testers (the user, 2026-11-25); how a release is cut: [`../release.md`](../release.md) (plan [013](./013-release/readme.md)).

**0.5.0, "what grows and why"** (the user, 2026-12-14; the dates are targets):

| Order | What                                                                                                    | Target          |
| ----- | ------------------------------------------------------------------------------------------------------- | --------------- |
| 1     | [064](./064-lighter-suggestions/readme.md): a lighter Suggestions                                       | 12-14 to 12-19  |
| 2     | [010](./010-history/readme.md), growth: what grew since the last scan, and what Fresher cleaned         | 12-20 to 12-24  |
| 3     | 010, the History charts and the comparison of two dates (the mockup round was skipped in autonomous mode) | 12-26 to 12-31  |
| 4     | [010](./010-history/03-analyzers/readme.md), the analyzers: "keeps growing" and "came back after a cleanup" (built 12-15, autonomous mode, not walked) | early January   |
| 5     | [065](./065-long-cleanups/readme.md): a long cleanup shows it is alive, and Stop stops it (added 12-23) | before the walk |
| 6     | the walk, the test cases and the release                                                                | about 01-09     |

Not in 0.5.0: folder-level comparison (010), plan [014](./014-onboarding/readme.md) and new names for the danger levels
([Simpler words and screens](../ideas/simpler-words-and-screens.md)).

| #   | Global plan                                                          | Status         | Version | Modules                                           |
| --- | -------------------------------------------------------------------- | -------------- | ------- | ------------------------------------------------- |
| 001 | [Repository setup](./001-repository-setup/readme.md)                 | ✔️ done        | 0.0.1   | repo, ci, workspace, app                          |
| 002 | [Base architecture](./002-base-architecture/readme.md)               | ✔️ done        | 0.1.0   | core, engine, store, modules, rules, testing, app |
| 003 | [Base UI](./003-base-ui/readme.md)                                   | ✔️ done        | 0.2.0   | app/ui, app/tauri, core, engine                   |
| 004 | [Fast scan and search](./004-fast-scan/readme.md)                    | ✔️ done        | 0.3.0   | core, macos, scanner, store, engine, testing, app |
| 005 | [Settings](./005-settings/readme.md)                                 | ✔️ done        | 0.5.5   | core, engine, app, app/ui                         |
| 006 | [Permissions and privileges](./006-permissions/readme.md)            | ✔️ done        | 0.1.0   | core, macos, engine, testing, app, app/ui         |
| 007 | [Safe development](./007-safe-development/readme.md)                 | ✔️ done       | 0.1.0   | testing, sandbox, cleaner, core, app, app/ui, repo |
| 008 | [Safe removal and the cleanup journal](./008-safe-removal/readme.md) | ✔️ done        | 0.5.0   | core, cleaner, macos, store, engine               |
| 009 | [System knowledge](./009-system-knowledge/readme.md)                 | ✔️ done        | 0.5.5   | core, macos, system, engine, cleaner, testing     |
| 064 | [A lighter Suggestions: tabs, the largest first, the small folded](./064-lighter-suggestions/readme.md) | 🔨 in progress | 0.5.0 | core, engine, app/tauri, app/ui, sandbox, e2e, docs |
| 010 | [History: growth, the timeline and the analyzers](./010-history/readme.md) | 🔨 in progress | 0.5.0 | core, store, engine, modules, app/tauri, app/ui, testing, sandbox, e2e, docs |
| 011 | [Problems and reasons](./011-diagnostics/readme.md)                 | ✔️ done       | 0.1.0   | core, engine, cleaner, testing, modules, app, app/ui |
| 012 | [The storage map](./012-storage-map/readme.md)                       | ✔️ done       | 0.1.0   | core, macos, scanner, engine, testing, sandbox, app, app/ui |
| 013 | [Release and distribution](./013-release/readme.md)                  | ✔️ done (01 moved to 048) | 0.1.0   | repo, ci, scripts, app, app/ui, docs              |
| 014 | [Onboarding and the first scan](./014-onboarding/readme.md)          | 📝 draft       | later   | engine, store, app/ui                             |
| 065 | [A long cleanup shows it is alive, and Stop stops it](./065-long-cleanups/readme.md) | 🔨 in progress | 0.5.0 | core, cleaner, store, engine, app/tauri, app/ui, diagnostics, testing, e2e, docs |
| 015 | [Module groups and ignoring a module](./015-module-groups/readme.md) | ✔️ done       | 0.1.0 | core, engine, modules, testing, app, app/ui |
| 016 | [JetBrains IDE leftovers](./016-jetbrains/readme.md) | ✔️ done       | 0.1.0 | modules, core, sandbox, testing, app, app/ui, docs |
| 017 | [Temporary files](./017-temp-files/readme.md)                        | ✔️ done       | 0.1.0   | core, macos, system, scanner, engine, cleaner, testing, sandbox, modules, app, app/ui |
| 018 | [Developer caches](./018-developer-caches/readme.md)                 | ✔️ done       | 0.1.0   | core, scanner, testing, modules, sandbox, e2e, app, app/ui, docs |
| 019 | [Uninstalled app leftovers](./019-uninstalled-app-leftovers/readme.md) | ✔️ done     | 0.1.0   | core, scanner, macos, system, engine, testing, modules, sandbox, e2e, app, app/ui, docs |
| 020 | [Downloads and installers](./020-downloads/readme.md)               | ✔️ done       | 0.1.0   | core, scanner, system, engine, testing, modules, sandbox, e2e, app, app/ui, docs |
| 021 | [Stale projects](./021-stale-projects/readme.md)                    | ✔️ done       | 0.1.0   | core, engine, scanner, modules, testing, sandbox, e2e, app, app/ui, docs |
| 026 | [The development run record](./026-dev-run-record/readme.md)       | ✔️ done       | 0.1.0   | app, app/tauri, app/ui, core, cleaner, store, scripts, docs |
| 027 | [The scan screen](./027-scan-screen/readme.md)                     | ✔️ done       | 0.1.0   | app/ui, app/tauri, core, sandbox, e2e, docs |
| 028 | [Ignore one item](./028-ignore-item/readme.md)                     | ✔️ done       | 0.1.0   | app/ui, e2e, docs |
| 023 | [Local AI models](./023-local-ai-models/readme.md)                 | ✔️ done       | 0.1.0   | modules, testing, sandbox, e2e, app, app/ui, docs |
| 024 | [Unused toolchain versions](./024-unused-toolchains/readme.md)     | ✔️ done       | 0.1.0   | core, testing, sandbox, modules, e2e, app, app/ui, docs |
| 029 | [Ollama's models](./029-ollama-models/readme.md)                   | ✔️ done       | 0.1.0   | core, engine, cleaner, store, testing, modules, sandbox, e2e, app, app/ui, docs |
| 030 | [Installed app caches](./030-installed-app-caches/readme.md)       | ✔️ done       | 0.1.0   | modules, testing, sandbox, e2e, app, app/ui, docs |
| 031 | [Xcode and simulators](./031-xcode/readme.md)                      | ✔️ done                                  | 0.1.0   | modules, testing, sandbox, e2e, app, app/ui, docs |
| 032 | [Docker](./032-docker/readme.md)                                   | ✔️ done                                         | 0.1.0   | core, engine, testing, sandbox, modules, e2e, app, app/ui, docs |
| 033 | [Logs and crash reports](./033-logs/readme.md)                     | ✔️ done       | 0.1.0   | modules, testing, sandbox, e2e, app, app/ui, docs |
| 034 | [Browser and web-engine caches](./034-browser-caches/readme.md)    | ✔️ done       | 0.1.0   | modules, testing, sandbox, e2e, app, app/ui, docs |
| 035 | [The largest files](./035-large-files/readme.md)                   | ✔️ done                                                        | 0.1.0   | core, scanner, engine, testing, sandbox, e2e, app, app/ui, docs |
| 036 | [Uninstall an app](./036-uninstall/readme.md)                      | ✔️ done                                  | 0.1.0   | core, macos, system, engine, testing, sandbox, e2e, app, app/ui, docs |
| 037 | [The Trash holds the freed space](./037-trash/readme.md)           | ✔️ done                                  | 0.1.0   | core, macos, system, engine, testing, sandbox, e2e, app, app/tauri, app/ui, docs |
| 038 | [Demo recordings](./038-demo-recordings/readme.md)                 | ✔️ done                                  | 0.1.0   | sandbox, testing, app, app/tauri, app/ui, scripts, fixtures, docs |
| 039 | [The agreement, the danger zone and the wording](./039-agreement-and-wording/readme.md) | ✔️ done                                  | 0.1.0 | core, engine, testing, sandbox, e2e, app, app/tauri, app/ui, scripts, repo, docs |
| 040 | [The README](./040-readme/readme.md) | ✔️ done | 0.1.0 | repo, scripts, ci, docs |
| 042 | [A plain interface](./042-plain-interface/readme.md) | ✔️ done | 0.1.0 | core, engine, modules, testing, sandbox, e2e, app, app/tauri, app/ui, scripts, docs |
| 041 | [The security audit](./041-security-audit/readme.md) | ✔️ done | 0.1.0 | every crate and module, app, scripts, repo, docs |
| 043 | [Build flags, and High and Largest back on](./043-build-flags/readme.md) | ✔️ done | 0.2.0 | core, app/tauri, app/ui, sandbox, scripts, e2e, ci, docs |
| 044 | [Big folders left alone, on the Largest screen](./044-largest-folders/readme.md) | ✔️ done | 0.2.0 | core, scanner, engine, modules, testing, sandbox, e2e, app/tauri, app/ui, docs |
| 045 | [Uninstall everything, and two copies of one app](./045-uninstall-everything/readme.md) | ✔️ done | 0.2.0 | core, macos, system, cleaner, scanner, engine, testing, sandbox, e2e, app/tauri, app/ui, docs |
| 046 | [The website, getfresher.app](./046-website/readme.md) | ✔️ done | 0.2.0 | site, ci, docs |
| 047 | [First-run onboarding](./047-first-run-onboarding/readme.md) | ✔️ done | 0.2.0 | core, engine, app/tauri, app/ui, sandbox, e2e, docs |
| 048 | [Signed releases, and the app id getfresher.app](./048-signed-releases/readme.md) | ✔️ done | 0.2.0 | app, app/tauri, core, engine, modules, sandbox, store, scripts, ci, site, fixtures, docs |
| 049 | [The Homebrew tap](./049-homebrew-tap/readme.md) | ✔️ done | 0.2.0 | scripts, ci, site, docs |
| 050 | [Updates, by hand](./050-updates-by-hand/readme.md) | ✔️ done | 0.2.0 | core, system, engine, app/tauri, app/ui, scripts, site, docs |
| 051 | [Ignore on Largest](./051-largest-ignore/readme.md) | ✔️ done | 0.2.0 | engine, app/tauri, app/ui, e2e, docs |
| 052 | [Remove a folder from Largest](./052-largest-folder-picks/readme.md) | ✔️ done | 0.2.0 | core, engine, cleaner, app/tauri, app/ui, e2e, docs |
| 053 | [AI coding assistants' data](./053-ai-assistants-data/readme.md) | ✔️ done | 0.3.0 | core, macos, system, engine, cleaner, testing, sandbox, modules, e2e, app/tauri, app/ui, docs |
| 054 | [More kinds of project artifacts](./054-more-project-kinds/readme.md) | ✔️ done | 0.3.0 | core, modules, testing, sandbox, e2e, app/ui, docs |
| 055 | [More places: tools' caches, apps' caches, toolchains, runtimes](./055-more-places/readme.md) | ✔️ done | 0.3.0 | modules, testing, sandbox, app/ui, docs |
| 056 | [Points: each scan's totals, kept for later](./056-growth-since-last-scan/readme.md) | ✔️ done | 0.3.0 | core, store, engine, app/tauri, e2e, docs |
| 057 | [The analyzer: a report of the whole disk](./057-analyzer/readme.md) | ✔️ done | 0.3.0 | tools, scripts, docs |
| 058 | [Other accounts on the Mac, named on the map](./058-other-accounts/readme.md) | ✔️ done | 0.3.0 | core, system, engine, testing, app/tauri, app/ui, sandbox, e2e, docs |
| 059 | [Groundwork for themes](./059-theme-groundwork/readme.md) | ✔️ done | 0.3.0 | app/ui, docs |
| 060 | [What Fresher cannot remove is not offered](./060-what-fresher-cannot-remove/readme.md) | ✔️ done | 0.3.0 | core, engine, app/tauri, app/ui, e2e, docs |
| 061 | [Suggestions: one screen for everything Fresher does not tick](./061-suggestions/readme.md) | ✔️ done | 0.4.0 | core, system, engine, modules, app/tauri, app/ui, sandbox, e2e, docs |
| 062 | [Diagnostics, the bug report and the overdue deferred items](./062-diagnostics/readme.md) | ✔️ done | 0.4.0 | core, scanner, engine, store, testing, sandbox, diagnostics, app/tauri, app/ui, scripts, e2e, docs |
| 063 | [iPhone and iPad backups](./063-device-backups/readme.md) | ✔️ done | 0.4.0 | core, system, modules, testing, sandbox, e2e, app/tauri, docs |
