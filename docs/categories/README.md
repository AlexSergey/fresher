# Categories

The catalogue of everything the app can name on a disk. Every category the app shows has a file here, and every file
here matches a category of a module. A category that is not documented here is not shipped (rule 3 of
[`../rules.md`](../rules.md)): each module's contract test (`assert_module_contract` of `fresher-testing` with
`Catalogue::Required`) fails for a category without its file or with another danger level in it. The dev-only `demo` and
`trial` modules have no files here. One category is the core's, not a module's: `core.own-file`, the items the user
picks by hand on the Largest screen ([`core-own-file.md`](./core-own-file.md), plan
[035](../plans/035-large-files/readme.md)); two more are the core's, `core.uninstall-keep-data` and
`core.uninstall-everything`, the app an uninstall takes with or without its data, offered only from an app's row on Apps
and its page, never on Scan ([`core-uninstall-keep-data.md`](./core-uninstall-keep-data.md),
[`core-uninstall-everything.md`](./core-uninstall-everything.md), plans [036](../plans/036-uninstall/readme.md) and
[045](../plans/045-uninstall-everything/readme.md)). Beside `core.own-file`, Largest's Folders and Browse are
views, not categories (plan [044](../plans/044-largest-folders/readme.md)): nothing on them is counted in a total; a
folder ticked on Folders becomes a `core.own-file` pick, removed whole (plan
[052](../plans/052-largest-folder-picks/readme.md)), and Browse only shows a folder and opens it in the Finder. How a module is written:
[`../architecture/modules.md`](../architecture/modules.md).

There is no "Other", "Miscellaneous" or "System data" category. Space no rule recognizes is shown as its real folders.

## Danger levels

The danger level says what the user risks by removing a category. It is shown next to the category, on the
confirmation screen, and the confirmation names the highest level among the selected items.

| Level      | Shown as | Meaning                                                                                          | Examples                                                                   |
| ---------- | -------------------- | ------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------- |
| **Safe**   | Safe to remove | Rebuilt automatically when needed; removing it costs nothing but a little time.                  | logs, Xcode derived data, a removed app's caches, an IDE's caches, simulator caches            |
| **Low**    | Usually safe | Rebuilt on demand, but it costs time or bandwidth (a download, a rebuild).                       | an installed app's cache, a browser's cache, package manager caches, a downloaded AI model, `node_modules`, an old project's `node_modules`, an unfinished download, an unused Rust toolchain, old device support files |
| **Medium** | Look before removing | Can be restored, but not automatically; you may lose settings or need to set something up again. | settings of an older IDE version, an old project's Python environment, a removed app's settings, Ollama models, an unused Node version |
| **High**   | Only if you are sure | May hold the only copy of your data; removing it can lose work.                                  | a removed app's support folder, a big download you have not opened, Xcode archives, old AI assistant sessions |

The levels are final for a category in its default form; a rule may raise (never lower) a level for a specific finding,
for example a `node_modules` of a project touched yesterday.

## Format

One file per category: category `<module>.<name>` is documented in `<module>-<name>.md` (`docker.images` in
`docker-images.md`). The contract test reads the danger level from the `**Danger level:**` line.

```markdown
# <Category name, as shown in the app>

**Danger level:** <Safe | Low | Medium | High> · **Rule:** `<rule id>` · **Since:** <version>

**Example:** <one line, at most 80 characters, no `|`: what a user recognizes, shown in the README's table>

## What it is

<One or two plain-English sentences: what these files are and which app makes them.>

## Where it lives

<The paths or patterns, with `~` for the home folder.>

## What happens if you remove it

<The consequence, and whether and how it comes back.>

## How the app decides

<What the rule checks so that it never claims something else; the cases it refuses.>
```

The `**Example:**` line is shown in the README's "What it finds" table (`npm run readme:generate`);
`npm run check:readme` refuses a file without it.

## Left out: held back, kept for good, or not Fresher's to remove

An item a module recognizes and does not offer is left out with a reason, and every reason has a kind, declared by its
module (`ModuleDescriptor::with_kinds`, which lists every reason; the user's decisions of 2026-11-25 and 2026-12-05):

- **Kept for good**: Fresher keeps the item for what it is: the version you use, a newer version's data, an app that
  is installed, a socket, a lock. Nothing is to be done, and the next scan keeps it too: one quiet line under its
  category's tile in "Found, but left out" ("3 items kept (1.4 GB): This is the version you use.").
- **Needs an administrator** and **Locked**: the system's or another user's item, or one the user locked in Finder.
  Every such line, of every module, is gathered first under "Found, but left out", in the block "Fresher cannot remove
  these" (plan 060), with the findings the app itself cannot remove: they are in no card, no total and no "can be
  freed".
- **Recent**: the item would be offered, but it is held back only by time: it changed within the days set in Settings,
  its app was removed lately, a log was written lately. A later scan offers it. In `temp`, `logs`, `ai-assistants`,
  `downloads`, `device-backups` and `stale-projects` such an item, its newest time known and not in the future, is
  reported as a held finding instead (plan 061), and only when every other row of its decision would offer it (the
  time row is asked last): shown on Suggestions, at High, in no total and no plan of the whole category, removed
  only when the user ticks it; one of unknown or future time stays a recent left-out.
- **Needs a step**: the item would be offered, but it is held back until the user does something: an app is open, a
  download runs, a list or a folder could not be read, Fresher could not tell, a scan was partial. A reason a module
  does not list has this kind.

A recent or needs-a-step line shows each item by name, path and size under its category's tile (the ten largest, then
how many more). In the decision tables of the category files, "left out" is recent or needs a step and "kept for good"
is for good or not Fresher's to remove. The reasons, by module:

| Module              | Kept for good                                            | Needs an administrator / locked | Recent                    | Needs a step                                                                                         |
| ------------------- | -------------------------------------------------------- | ------------------------------- | ------------------------- | ---------------------------------------------------------------------------------------------------- |
| `ai-assistants`     | `special`                                                | `not-yours`                     | `recent`                  | `cannot-tell` (a session the assistant works on now is kept and not shown)                           |
| `app-caches`        | `special`                                                | `not-yours`                     | none                      | `no-system`, `app-open`                                                                              |
| `app-leftovers`     | `installed-elsewhere`, `special`                         | `not-yours`                     | `used-recently`           | `no-system`, `apps-unread`, `running`, `scan-again`, `spotlight-unread`                              |
| `dev-caches`        | `special`                                                | `not-yours`                     | none                      | `app-open`, `no-system`                                                                              |
| `device-backups`    | `special`                                                | `not-yours`                     | `recent`                  | `cannot-tell`                                                                                        |
| `downloads`         | `newer-macos`, `special`                                 | `not-yours`                     | `recent`                  | `no-system`, `apps-unread`, `browser-open`, `not-older`, `scan-again`                                |
| `jetbrains`         | `current`, `newer`, `unknown-ide`, `installed-elsewhere` | none                            | `used-recently`           | `running`, `unknown-version`, `no-system`, `vendor-app-open`, `apps-unread`, `spotlight-unread`      |
| `local-ai-models`   | `special`                                                | `not-yours`                     | none                      | `app-open`, `no-system`, `ollama-unreadable`, `ollama-download`, `ollama-incomplete`                 |
| `logs`              | `special`                                                | `not-yours` / `locked`          | `recent`                  | none                                                                                                 |
| `stale-projects`    | none                                                     | none                            | `recent`, `cache-recent`  | `unread`                                                                                             |
| `temp`              | `special`, `lock`                                        | `system` / `locked`             | `recent`                  | `app-open`, `no-system`                                                                              |
| `unused-toolchains` | `special`                                                | `not-yours`                     | none                      | `partial-scan`, `default-unknown`, `pin-unknown`                                                     |
| `xcode`             | `special`                                                | `not-yours`                     | none                      | `no-system`, `app-open`                                                                              |

Each reason's key is `<module>.left-out.<reason>`; each module's contract test lists both parts (`left_out_kinds` of
`fresher-testing`).

## Revision

A category has a revision, 1 by default (`CategoryDescriptor::with_revision`). A change that alters what the
category claims (a place added or removed, a different rule) raises it, so the scan points can tell that two sizes of
the category are not comparable. A fix that changes no claim leaves it. It is not shown and not in the generated
bindings.

## By status

Some categories fill up because an item's status changes, with no byte added to the disk. Such a category says so with
`CategoryDescriptor::counted_by_status`: the scan points keep it, and Fresher never says that it grew. Like the
revision, the mark is not shown and not in the generated bindings. Ten categories carry it:

| Category                                                               | What moves items in                                   |
| ---------------------------------------------------------------------- | ----------------------------------------------------- |
| `app-leftovers.caches`, `app-leftovers.settings`, `app-leftovers.data` | an app is removed                                     |
| `jetbrains.uninstalled`                                                | an IDE is removed                                     |
| `unused-toolchains.node`, `unused-toolchains.rust`                     | a version falls out of use, or a setting is turned on |
| `ai-assistants.sessions`                                               | an assistant stops working in a project               |
| `downloads.installers`                                                 | the app of an installer gets installed                |
| `local-ai-models.ollama`                                               | another model that shared its files is removed        |
| `stale-projects.rust-build-cache`                                      | a Rust project turns active: its `target`, no longer offered, held its old caches |

A new category must carry the mark when both are true: an item can enter it with no byte added to the disk, and the
module does not report that item as left out before. An item that was left out or held back before needs no mark: a
scan point counts it in the category's whole from the start, so nothing seems to grow when it is offered. An item the
module could not judge (a folder not read in full, a cache no app of an incomplete list owns) is told with
`out.not_judged(category, path)`.

## Catalogue

| Category                        | Danger level | Rule                                           | File                                                                     |
| ------------------------------- | ------------ | ---------------------------------------------- | ------------------------------------------------------------------------ |
| `dev-caches.npm`                | Low          | none (the module's code, `modules/dev-caches`) | [`dev-caches-npm.md`](./dev-caches-npm.md)                               |
| `dev-caches.yarn`               | Low          | none (the module's code, `modules/dev-caches`) | [`dev-caches-yarn.md`](./dev-caches-yarn.md)                             |
| `dev-caches.homebrew`           | Low          | none (the module's code, `modules/dev-caches`) | [`dev-caches-homebrew.md`](./dev-caches-homebrew.md)                     |
| `dev-caches.cargo`              | Low          | none (the module's code, `modules/dev-caches`) | [`dev-caches-cargo.md`](./dev-caches-cargo.md)                           |
| `dev-caches.cocoapods`          | Low          | none (the module's code, `modules/dev-caches`) | [`dev-caches-cocoapods.md`](./dev-caches-cocoapods.md)                   |
| `dev-caches.gradle`             | Low          | none (the module's code, `modules/dev-caches`) | [`dev-caches-gradle.md`](./dev-caches-gradle.md)                         |
| `dev-caches.pip`                | Low          | none (the module's code, `modules/dev-caches`) | [`dev-caches-pip.md`](./dev-caches-pip.md)                               |
| `dev-caches.uv`                 | Low          | none (the module's code, `modules/dev-caches`) | [`dev-caches-uv.md`](./dev-caches-uv.md)                                 |
| `dev-caches.deno`               | Low          | none (the module's code, `modules/dev-caches`) | [`dev-caches-deno.md`](./dev-caches-deno.md)                             |
| `dev-caches.poetry`             | Low          | none (the module's code, `modules/dev-caches`) | [`dev-caches-poetry.md`](./dev-caches-poetry.md)                         |
| `dev-caches.bun`                | Low          | none (the module's code, `modules/dev-caches`) | [`dev-caches-bun.md`](./dev-caches-bun.md)                               |
| `dev-caches.composer`           | Low          | none (the module's code, `modules/dev-caches`) | [`dev-caches-composer.md`](./dev-caches-composer.md)                     |
| `dev-caches.test-browsers`      | Low          | none (the module's code, `modules/dev-caches`) | [`dev-caches-test-browsers.md`](./dev-caches-test-browsers.md)           |
| `dev-caches.node-gyp`           | Low          | none (the module's code, `modules/dev-caches`) | [`dev-caches-node-gyp.md`](./dev-caches-node-gyp.md)                     |
| `dev-caches.typescript`         | Low          | none (the module's code, `modules/dev-caches`) | [`dev-caches-typescript.md`](./dev-caches-typescript.md)                 |
| `dev-caches.go-build`           | Safe         | none (the module's code, `modules/dev-caches`) | [`dev-caches-go-build.md`](./dev-caches-go-build.md)                     |
| `dev-caches.xcode-derived-data` | Safe         | none (the module's code, `modules/dev-caches`) | [`dev-caches-xcode-derived-data.md`](./dev-caches-xcode-derived-data.md) |
| `jetbrains.caches`              | Safe         | none (the module's code, `modules/jetbrains`)  | [`jetbrains-caches.md`](./jetbrains-caches.md)                           |
| `jetbrains.logs`                | Safe         | none (the module's code, `modules/jetbrains`)  | [`jetbrains-logs.md`](./jetbrains-logs.md)                               |
| `jetbrains.settings`            | Medium       | none (the module's code, `modules/jetbrains`)  | [`jetbrains-settings.md`](./jetbrains-settings.md)                       |
| `jetbrains.uninstalled`         | Medium       | none (the module's code, `modules/jetbrains`)  | [`jetbrains-uninstalled.md`](./jetbrains-uninstalled.md)                 |
| `app-leftovers.caches` | Safe | none (the module's code, `modules/app-leftovers`) | [`app-leftovers-caches.md`](./app-leftovers-caches.md) |
| `app-leftovers.settings` | Medium | none (the module's code, `modules/app-leftovers`) | [`app-leftovers-settings.md`](./app-leftovers-settings.md) |
| `app-leftovers.data` | High | none (the module's code, `modules/app-leftovers`) | [`app-leftovers-data.md`](./app-leftovers-data.md) |
| `app-caches.library-caches` | Low | none (the module's code, `modules/app-caches`) | [`app-caches-library-caches.md`](./app-caches-library-caches.md) |
| `app-caches.browsers` | Low | none (the module's code, `modules/app-caches`, table `apps.toml`) | [`app-caches-browsers.md`](./app-caches-browsers.md) |
| `app-caches.web-engine` | Low | none (the module's code, `modules/app-caches`, table `apps.toml`) | [`app-caches-web-engine.md`](./app-caches-web-engine.md) |
| `downloads.unfinished` | Low | none (the module's code, `modules/downloads`) | [`downloads-unfinished.md`](./downloads-unfinished.md) |
| `downloads.safari-resumable` | Medium | none (the module's code, `modules/downloads`) | [`downloads-safari-resumable.md`](./downloads-safari-resumable.md) |
| `downloads.installers` | Low | none (the module's code, `modules/downloads`) | [`downloads-installers.md`](./downloads-installers.md) |
| `downloads.macos-installers` | Low | none (the module's code, `modules/downloads`) | [`downloads-macos-installers.md`](./downloads-macos-installers.md) |
| `downloads.large-untouched` | High | none (the module's code, `modules/downloads`) | [`downloads-large-untouched.md`](./downloads-large-untouched.md) |
| `device-backups.local-backups` | High | none (the module's code, `modules/device-backups`) | [`device-backups-local-backups.md`](./device-backups-local-backups.md) |
| `stale-projects.dependencies` | Low | none (the module's code, `modules/stale-projects`) | [`stale-projects-dependencies.md`](./stale-projects-dependencies.md) |
| `stale-projects.build-output` | Low | none (the module's code, `modules/stale-projects`) | [`stale-projects-build-output.md`](./stale-projects-build-output.md) |
| `stale-projects.python-environments` | Medium | none (the module's code, `modules/stale-projects`) | [`stale-projects-python-environments.md`](./stale-projects-python-environments.md) |
| `stale-projects.rust-build-cache` | Low | none (the module's code, `modules/stale-projects`) | [`stale-projects-rust-build-cache.md`](./stale-projects-rust-build-cache.md) |
| `stale-projects.tool-caches` | Safe | none (the module's code, `modules/stale-projects`) | [`stale-projects-tool-caches.md`](./stale-projects-tool-caches.md) |
| `stale-projects.terraform-caches` | Medium | none (the module's code, `modules/stale-projects`) | [`stale-projects-terraform-caches.md`](./stale-projects-terraform-caches.md) |
| `local-ai-models.hugging-face-models` | Low | none (the module's code, `modules/local-ai-models`) | [`local-ai-models-hugging-face-models.md`](./local-ai-models-hugging-face-models.md) |
| `local-ai-models.hugging-face-datasets` | Low | none (the module's code, `modules/local-ai-models`) | [`local-ai-models-hugging-face-datasets.md`](./local-ai-models-hugging-face-datasets.md) |
| `local-ai-models.lm-studio` | Medium | none (the module's code, `modules/local-ai-models`) | [`local-ai-models-lm-studio.md`](./local-ai-models-lm-studio.md) |
| `local-ai-models.ollama` | Medium | none (the module's code, `modules/local-ai-models`) | [`local-ai-models-ollama.md`](./local-ai-models-ollama.md) |
| `unused-toolchains.rust` | Low | none (the module's code, `modules/unused-toolchains`) | [`unused-toolchains-rust.md`](./unused-toolchains-rust.md) |
| `unused-toolchains.node` | Medium | none (the module's code, `modules/unused-toolchains`) | [`unused-toolchains-node.md`](./unused-toolchains-node.md) |
| `temp.old-files`                | Safe         | none (the module's code, `modules/temp`)       | [`temp-old-files.md`](./temp-old-files.md)                               |
| `logs.app-logs`                 | Safe         | none (the module's code, `modules/logs`)       | [`logs-app-logs.md`](./logs-app-logs.md)                                 |
| `logs.crash-reports`            | Safe         | none (the module's code, `modules/logs`)       | [`logs-crash-reports.md`](./logs-crash-reports.md)                       |
| `xcode.device-support`          | Low          | none (the module's code, `modules/xcode`)      | [`xcode-device-support.md`](./xcode-device-support.md)                   |
| `xcode.previews`                | Safe         | none (the module's code, `modules/xcode`)      | [`xcode-previews.md`](./xcode-previews.md)                               |
| `xcode.simulator-caches`        | Safe         | none (the module's code, `modules/xcode`)      | [`xcode-simulator-caches.md`](./xcode-simulator-caches.md)               |
| `xcode.archives`                | High         | none (the module's code, `modules/xcode`)      | [`xcode-archives.md`](./xcode-archives.md)                               |
| `ai-assistants.sessions`        | High         | none (the module's code, `modules/ai-assistants`) | [`ai-assistants-sessions.md`](./ai-assistants-sessions.md)             |
| `core.own-file`                 | High         | none (the core's code, `crates/engine/src/own.rs`; made by no module: the user picks each item on the Largest screen) | [`core-own-file.md`](./core-own-file.md) |
| `core.uninstall-keep-data`      | Medium       | none (the core's code, `crates/engine/src/apps/uninstall.rs`; made by no module: the user chooses it in an app's uninstall dialog) | [`core-uninstall-keep-data.md`](./core-uninstall-keep-data.md) |
| `core.uninstall-everything`     | High         | none (the core's code, `crates/engine/src/apps/uninstall.rs`; made by no module: the user chooses it in an app's uninstall dialog) | [`core-uninstall-everything.md`](./core-uninstall-everything.md) |

The next one (`node_modules`) comes with the plan that implements its rules.

## Described, not cleaned

Docker is not a category: nothing of it is offered, selected, counted or removed by Fresher (plan
[032](../plans/032-docker/readme.md); the user's decision of 2026-11-22). The module `docker` only describes what a
running runtime says it takes, and shows the command that frees each part for the user to run. The levels below colour
the wording of those parts, nothing else; there is no category file and no row in the catalogue.

| Part               | Level  | The command shown                          | Why that level                                         |
| ------------------ | ------ | ------------------------------------------ | ------------------------------------------------------ |
| Build cache        | Safe   | `docker --context <ctx> builder prune --all`  | rebuilt by the next build                           |
| Unused images      | Low    | `docker --context <ctx> image prune --all`    | pulled or built again, at the cost of time          |
| Stopped containers | Medium | `docker --context <ctx> container prune`      | their writable layer is lost                        |
| Unused volumes     | High   | `docker --context <ctx> volume prune`         | a volume may hold the only copy of a database       |

The disk file of the runtime is shown beside them (its largest size, what it takes on the disk, what is used inside),
because freed space inside Docker does not shrink what the Mac loses until the runtime gives it back.

## Your data and the system

What takes the most space is sometimes the user's own data or the system's working space, which only an app or macOS
itself can make smaller. These are not categories: Fresher removes none of them, nothing of them is offered, selected,
counted in "can be freed" or removed, and there is no category file and no row in the catalogue (plan
[061](../plans/061-suggestions/readme.md)). Each is described in Suggestions, under "Your data and the system", with
what it takes on the disk and the place where the user frees it, and only from 1 GiB.

| Holder                 | Where it lives                                            | Described by        | Where the user frees it                           |
| ---------------------- | --------------------------------------------------------- | ------------------- | ------------------------------------------------- |
| Photos libraries       | `~/Pictures/<name>.photoslibrary`, added up into one line | module `user-data`  | Photos › Settings › iCloud › Optimize Mac Storage |
| Mail                   | `~/Library/Mail/V<digits>`, added up                      | module `user-data`  | Mail › Settings › Accounts › Download Attachments |
| Messages' attachments  | `~/Library/Messages/Attachments`                          | module `user-data`  | Messages › Settings › General › Keep messages     |
| Swap in use            | the system's swap files                                   | the engine (`core`) | Restart your Mac                                  |
| A macOS update waiting | the start-up disk's `Update` volume                       | the engine (`core`) | System Settings › General › Software Update       |

The module sizes its holders from what the scan walked (never opening a file) and describes one only when the walk read
all of it: without Full Disk Access Mail and Messages are not read, so they are not shown, and the scan's coverage says
why. Several Photos libraries are one line, and a library the walk did not read in full hides the Photos line (all or
nothing). The places use the wording macOS shows in US English and are checked on a real Mac before the plan closes.
