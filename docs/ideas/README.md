# Ideas

The user's ideas and the agent's proposals that are not planned yet: no design, no date, often only a sentence or
two. Unlike [`../deferred/`](../deferred/README.md), which holds agreed work postponed to a known stage, an idea may
still be dropped or reshaped. When one is taken up it gets a design and a plan in [`../plans/`](../plans/README.md), and
its file here links there.

The **From** column tells the user's ideas from the agent's proposals. An agent's proposal becomes the user's idea when
the user accepts it (its **From** turns to `user`), or is removed.

## Format

One file per idea, `<topic>.md`:

```markdown
# <Idea>

**Since:** YYYY-MM-DD · **Proposed by:** the agent (only on the agent's proposals)

## Problem

<What is missing or painful.>

## Direction

<A rough approach, open questions.>
```

| Idea                                                                    | Since      | From  | What                                                                                                                                  |
| ----------------------------------------------------------------------- | ---------- | ----- | ------------------------------------------------------------------------------------------------------------------------------------- |
| [Stale project cleanup](./stale-project-cleanup.md)                     | 2026-11-15 | user  | find projects untouched for a customizable period (default 1 year); offer their `node_modules`, `target/` and other regenerable parts; built by plan 021 (kinds beyond the table stay ideas; `dist` and framework output never) |
| [Uninstalled app leftovers](./uninstalled-app-leftovers.md)             | 2026-11-15 | user  | Orphaned Files Finder: data left in `~/Library` by apps the user removed, matched by bundle identifier, offered per app; partly built by plans 016 and 019 (group containers, launch agents, a choice per app stay ideas)               |
| [Duplicate Finder](./duplicate-finder.md)                               | 2026-11-15 | user  | exact duplicates by staged hashing, similar images by perceptual hash; APFS clones and hard links are not duplicates; replacing copies with clones as a choice beside deleting |
| [System Junk Cleaner](./system-junk-cleaner.md)                         | 2026-11-15 | user  | caches, temporary files, logs, crash reports, old device updates — each a named category; logs and crash reports built by plan 033 |
| [System Data Analyzer](./system-data-analyzer.md)                       | 2026-11-15 | user  | "System Data" broken down: APFS local snapshots, purgeable space, swap, caches; a reconciliation line, no "Other"                     |
| [External Drive Analyzer](./external-drive-analyzer.md)                 | 2026-11-15 | user  | external SSD/HDD/USB and network volumes; their Trash, AppleDouble files, Time Machine backups; history per volume UUID               |
| [Developer Environment Cleaner](./developer-environment-cleaner.md)     | 2026-11-15 | user  | Xcode, simulators, Docker, package managers (Composer's cache added 2026-12-03, built since in `dev-caches`), IDEs — through each tool's own cleanup command where it has one |
| [Startup & Login Items Manager](./startup-and-login-items-manager.md)   | 2026-11-15 | user  | login items and launch agents; **conflicts with a non-goal of `goal.md`** — needs the user's decision                                 |
| [Opportunities](./opportunities.md)                                     | 2026-11-15 | user  | the user's product strategy: where Fresher can win — time, history, attribution                                                       |
| [Live Storage Attribution](./live-storage-attribution.md)               | 2026-11-15 | user  | which process writes what, where and how fast — recorded only while open and started by the user                                      |
| [Storage Leak Detector](./storage-leak-detector.md)                     | 2026-11-15 | user  | folders that keep growing without a clear reason: abnormal storage behaviour, not big files; built by plan 010 (the analyzers): steady growth told with its rate; file counts, temp folders and logs stay the idea                                           |
| [App Resource Profile](./app-resource-profile.md)                       | 2026-11-15 | user  | **not now** — "App Resource DNA": one card per app — size, data, cache, logs, RAM, CPU, writes, network, background                   |
| [Storage History](./storage-history.md)                                 | 2026-11-15 | user  | the disk over time by app and category; compare any two states; what grew since an earlier scan, the charts, the comparison of two scans and the analyzers are built by plan 010, not walked yet                                                                        |
| [Cleanup Simulator](./cleanup-simulator.md)                             | 2026-11-15 | user  | a virtual result while choosing categories; an estimate from private sizes, not a guarantee                                           |
| [Cleanup Guardian](./cleanup-guardian.md)                               | 2026-11-15 | user  | remembers what came back and suggests personal maintenance rules on the next visit; what was cleaned since an earlier scan and what came back after a cleanup are built by plan 010                                                    |
| [Process-to-Storage Timeline](./process-storage-timeline.md)            | 2026-11-15 | user  | **later, needs a tiny daemon** — what happened before the disk ran out: processes, file events and history on one timeline            |
| [Intelligent Storage Explainer](./storage-explainer.md)                 | 2026-11-15 | user  | every gigabyte explained, with confidence; consistent, never double-counted, no "not classified"; a pending macOS update and swap named with the step to take, without root                                    |
| [Best practices of the field](./best-practices.md)                      | 2026-11-15 | user  | what the best open-source cleaners, analyzers and duplicate finders do well, and what users complain about — ideas only               |; its item 27, the demo recordings, is built by plan 038 (automatic screenshots stay an idea) and its item 24 by plan 039 (the agreement, the danger zone, the High tick, the help, the writing check) 
| [Architecture ideas](./architecture/README.md)                          | 2026-11-15 | user  | scanning, hashing, macOS specifics, crates: what the best open-source projects do and what we take                                    |
| [Local AI models](./local-ai-models.md)                                 | 2026-11-15 | agent | model stores of local AI tools, one finding per model; taken by plans 023 (Hugging Face and LM Studio) and 029 (Ollama); other apps' models stay ideas |
| [Unused toolchain versions](./unused-toolchain-versions.md)             | 2026-11-15 | agent | toolchain versions nothing on the Mac points at; taken by plan 024 (rustup, and nvm behind a switch off by default; the other managers deferred) |
| [Downloads and installers](./downloads-and-installers.md)               | 2026-11-17 | user  | built in plan 020: unfinished and resumable downloads, installers of installed apps, old macOS installers, big files not opened; the rest stays |
| [Caches of installed apps](./installed-app-caches.md)                   | 2026-11-19 | agent | caches of installed apps; taken by plan 030 (`~/Library/Caches/<bundle id>` of installed apps, emptied while the app is closed); browsers and known web-engine apps taken by plan 034 (a table, four rows) and Cursor by plan 055; more rows, game launchers, the Metal shader cache deferred         |
| [Games not played for a long time](./unplayed-games.md)                 | 2026-11-19 | agent | installed games with size and last played; removed only through the launcher, never pre-selected                                     |
| [A share card after a cleanup](./share-card.md)                         | 2026-11-19 | agent | an image of the space freed, made on the Mac and copied to the clipboard; no paths, no network                                        |
| [Translations of the interface](./ui-translations.md)                   | 2026-11-19 | agent | the interface in the system language, one file per language from contributors; Russian first                                          |
| [More kinds of project artifacts](./more-project-kinds.md) | 2026-11-23 | user | stale projects: built by plan 054 (a marker inside the folder, Python tool caches, .NET, PHP, Elixir, Haskell, CMake, Zig, tagged folders); stays: the Node tools' caches (never offered, the user's decision of 2026-11-19), game engines, Terraform; no user-written delete rules |
| [AI coding assistants' data](./ai-coding-assistants-data.md)        | 2026-11-26 | user  | old sessions, transcripts and file snapshots of terminal AI assistants; settings and memory never offered. Built by plan 053 for Claude Code; the rest deferred |
| [Other users on the Mac](./other-users-on-the-mac.md) | 2026-11-26 | user | other accounts' homes: the map names the other accounts and says to run Fresher in each (built by plan 058); an admin's scan conflicts with plan 006 |
| [.NET and NuGet packages](./dotnet-nuget-packages.md) | 2026-11-26 | user | NuGet's caches (not checked on a real install by plan 055, deferred) and package versions no project restores, .NET SDKs nothing points at |
| [Many small places that add up](./many-small-places.md) | 2026-11-26 | user | a checked list of small caches of more tools, added as rows of a module's table; five tools and Cursor built by plan 055, the rest deferred |
| [Yours to decide](./yours-to-decide.md) | 2026-11-30 | user | a sidebar screen like Largest for what Scan does not tick: time-held items tickable at High, the others with what to do, the Docker cards, the system's pending update and swap, big data holders with where to clean them in their app; taken by plan 061 as sections of Suggestions |
| [How to get it back](./how-to-get-it-back.md) | 2026-12-01 | user | each regenerable category names the command that makes it again (`npm install`, `ollama pull`); text to copy, kept in the journal, never run by the app |
| [Analyzer mode](./analyzer-mode.md) | 2026-12-01 | user | a script outside the app writes a report of the whole disk to `~/Downloads` for a tester to send; taken by plan 057 |
| [Finished git worktrees](./finished-git-worktrees.md) | 2026-12-01 | user | worktrees whose branch is merged and that hold nothing uncommitted, often left by AI assistants; removed the way git does; Medium |
| [Apple Intelligence models](./apple-intelligence-models.md) | 2026-12-01 | user | the on-device models macOS downloads (10+ GB), named with their size and the setting that removes them; never deleted by the app |
| [What stays, in view](./what-stays-in-view.md) | 2026-12-01 | user | Scan and the confirmation say what a cleanup never touches and how much each category keeps, not only what goes |
| [Suggestions](./suggestions.md) | 2026-12-03 | user | its own sidebar entry for advice Fresher never acts on: an unused app feature's big download (the assistant's machine image) with the steps, Docker's cards, the big data holders and the system's, tools' clean-up commands; takes over Yours to decide's two advice sections, maybe all of it; what cannot be removed shows here as information, never in a cleanup list; taken by plan 061 (the unused app feature's image stays deferred) |
| [Themes](./themes.md) | 2026-12-04 | user | a light look and later themes that may draw components differently; the groundwork (theme slot, only semantic tokens in components) in plan 059 |
| [iPhone and iPad backups](./device-backups.md) | 2026-12-09 | user | local device backups, one per device with its name, date and size; High, never ticked; iCloud backups untouched; taken by plan 063 (marking the current phone stays an idea) |
| [A command-line report](./command-line-report.md) | 2026-12-09 | user | the same scan in the terminal as text or JSON; only reads, never deletes; asked for by users 2026-12-24, with a report that opens in the app |
| [A receipt after a cleanup](./cleanup-receipt.md) | 2026-12-09 | user | "Save receipt": what went, from where, how big and how to get it back, as a text file the user saves |
| [Why it is safe to remove](./why-it-is-safe.md) | 2026-12-10 | user | an evidence card on a finding from facts already read: lockfile, unchanged for N months, no app open, the command that makes it again, Trash |
| [A read-only interface for AI coding agents](./ai-agent-interface.md) | 2026-12-10 | user | a local stdio server an agent asks "is there room for N GB, what could free it"; only reads, never deletes, "open Fresher to clean"; perhaps only a skill over the command-line report |
| [Keeping build folders out of Spotlight](./spotlight-exclusion.md) | 2026-12-10 | user | `.metadata_never_index` in build and dependency folders; advice first: writing into the user's folders needs its own rules |
| [Simpler words and screens](./simpler-words-and-screens.md) | 2026-12-12 | user | Suggestions looks too complicated and the level names confuse ("usually safe" reads as "not always"): labels by what happens after the removal, fewer things at once, why the disk fills again |
| [Move big things to an external drive](./move-to-external-drive.md) | 2026-12-13 | user | copy to a drive the user picks, compare the copy, then the original to the Trash; "Bring back" from the journal; for models, projects and videos that are not junk |
| [What an installation added](./what-an-install-added.md) | 2026-12-13 | user | Start, install, Stop: what appeared in the app data places meanwhile; read-only, no claim about who wrote it |
| [When the signing certificate is revoked](./revoked-signing-certificate.md) | 2026-12-13 | user | a runbook for the day macOS blocks the app: confirm, find the cause, withdraw, sign again, tell the users |
| [Details of a running cleanup](./cleanup-progress-details.md) | 2026-12-23 | user | the whole path of the item in hand, the time since the start, the slowest items after it; asked for by a user of the app in issue #26 |
| [Keeping build folders out of Time Machine](./time-machine-exclusion.md) | 2026-12-28 | user | show which build and dependency folders Time Machine backs up, with the steps to exclude them; advice only; named by a user of Bazel |
