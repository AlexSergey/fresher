# Privacy

## No network

- **Rule:** the app makes no network requests: no telemetry, no analytics, no crash upload, no update check.
- **Why:** the app sees the whole file system; nothing about it leaves the Mac.
- **Enforced by:** no HTTP, TLS, websocket or socket crate in the macOS dependency tree (`deny.toml` bans, by name);
  the built executable imports no socket, resolver or system networking call (`scripts/check-bundle.ts`, run by
  `npm run build`, so in CI's build job); the Tauri capabilities allow no network,
  the UI's Content Security Policy allows no remote origin and no form target (plan 001), and the window's navigation
  guard (`app/tauri/src/navigation.rs`) cancels any address but the app's own page (plan 041). The webview's own
  network is held by the CSP and the guard alone: no Rust check can see it.
- **Rule, as agreed for updates** (the user, 2026-11-30, plan [050](../plans/050-updates-by-hand/readme.md)): the user
  checks for a newer version by hand. Settings → Updates shows the installed version and says why the app never looks
  itself; its **Open getfresher.app** asks the core to open the one fixed address `https://getfresher.app/#install` in
  the default browser, where the latest version and its release date stand beside the download button. The browser
  loads it as a program of its own, through `/usr/bin/open`; the app's window never loads it, and the address carries
  no mark that tells the website it was opened from the app. A Homebrew install updates with `brew upgrade --cask
  fresher`, which the page shows for the user to run.
- **Enforced by:** the address is the core's, never the UI's: `open_website` takes no argument and
  `MacSystemUi::open_website` opens the constant `WEBSITE` (`crates/system/src/system_ui.rs`), pinned by its tests
  (`https` only, no query); the checks of the rule above are unchanged.
- **Rule:** the Docker CLI the `docker` module runs never follows the user's own Docker configuration: it reads
  through the local socket the walk saw (`--host unix://<socket>`, never `--context`) with the system's always-empty,
  root-owned `/private/var/empty` as its config folder (`--config`), so no context, credential helper, hook or plugin
  folder of the user's can send it to a remote engine (`ssh://`, `tcp://`) or start another program through it.
- **Enforced by:** `ask` in `modules/docker/src/lib.rs`; the exact command is asserted by the module's tests
  (`the_read_names_the_seen_socket_and_an_empty_config_never_a_context`), its fixture tests and the e2e flow
  (`crates/e2e/tests/docker.rs`). The shown commands keep `--context`: the user runs them, not the app.

## The website counts visits, the app does not

- **Rule:** the website, getfresher.app, counts its page views and the clicks of its download links with GoatCounter:
  no cookie, no personal data, so no consent banner; `/download` counts its own view before it sends the browser on to
  the disk image on GitHub. This is the website's only third-party script. The app is not part of it: it still makes
  no network request of any kind (above).
- **Why:** the user wants to know how many people visit and download (plan [046](../plans/046-website/readme.md));
  a cookieless counter needs no consent and keeps nothing that names a person. GitHub counts the real downloads of
  each release asset.
- **Enforced by:** `scripts/site-pages.ts` (the counter's tag and `/download`'s script, the only scripts the build
  writes) and its tests; review of `site/`.

## The disk analyzer

- **Rule:** the disk analyzer (`tools/analyzer/analyze.sh`, plan [057](../plans/057-analyzer/readme.md)) is a tool a
  tester runs in Terminal, not part of the app: the app's rules above and below are unchanged by it. Its report holds
  the volumes and their used space, the local snapshots, the swap, the accounts of the Mac with every other account's
  name replaced by `account-N` (in every path too), the home written as `~`, the deleted files of 1 MB or more a
  process still holds (path, size, the process's name) and the total of all of them, the folders and files at or above the threshold with their paths and item counts, and the
  places it could not read. It opens no file and names nothing smaller than the threshold. It writes the one report
  file to `~/Downloads` and nothing else, and makes no network request. The tester reads the report and sends it by
  hand; the reports we receive are kept in `NO_COMMIT/analyses/`, never committed.
- **Why:** a report of a whole disk reveals a lot about a person; the tester must see what leaves the Mac and send it
  themselves.
- **Enforced by:** the script's tests (`tools/analyzer/analyze.test.ts`): another account's name never appears in the
  report, a small file is never named, nothing is written outside the output folder; review.

## Other accounts' names

- **Rule:** the names of the Mac's other accounts are read only from the metadata of `/Users`' entries themselves,
  never inside a home, at a scan's commit, never at the app's start or on a query. They are kept in memory and shown
  only on the disk card; they are never written to the cleanup journal, the scan cache, the data folder, a log, the
  development run record or a report, and never sent.
- **Why:** another person's account name on a shared Mac is theirs, not the user's to leak through a log or a report.
- **Enforced by:** `MacAccounts` reads only the entries' metadata (`crates/system/src/accounts.rs` and its tests); the
  engine keeps the names only in `Results`; `get_storage_map` is a read the development record never keeps
  (`app/tauri/src/dev_runs/commands.rs`, `READS`); the warn line of a failed read names no account; review.

## AI assistants' sessions

- **Rule:** the `ai-assistants` module reads names, sizes and times. It never opens a transcript (`*.jsonl`), a session
  folder's files, the prompt history, the pasted texts, settings or memory. Of a running session's file it reads only
  `sessionId` and `cwd`; of a process only its id, its short name and, for the assistant's names only, its working
  folder. The paths go into findings and left-out lines like every module's; nothing is logged with a path or a session
  id at `info` or above, and nothing is sent.
- **Why:** a transcript holds what the user wrote and what the assistant answered; a session's name and place are all
  Fresher needs to say where the space went.
- **Enforced by:** `modules/ai-assistants/src/registry.rs` (a struct of two fields, `sessionId` and `cwd`, and its
  tests), `live.rs` (the processes and their folders, only for the row's names), the details and the review, which show
  names, sizes and dates only; review.

## The session log and the report

- **Rule** (plan [062](../plans/062-diagnostics/readme.md)): the session log is kept in memory, at most 2 000 lines of
  `info` and above. It reaches the disk only while the user turns on "Record a log file for this session" (Settings →
  Advanced): one file in the data folder for that session, at most 1 MiB, with the last session's file kept beside it;
  the switch is off again at every launch. Nothing is sent anywhere. Deny by default: each value is cut at 300
  characters, the home is written `~`, a value that is one path in the home is kept whole, and a value with any other
  `/` (a path outside the home, a path with a link or a `..` in it, a `%2F` for a slash) is left out whole. A `/`
  continues a home path only after a letter, a digit, `.`, `_`, `-` or `/`, never after a `%XX` escape. A target or a
  field name that is not a code identifier is written `unknown`. A panic is logged with its source file's name and
  line only, never its message. A name with no `/` passes these rules, so no call site logs an entry's or a file's
  name: a rescan that reads every folder logs only the reason's code (`check-failed`, `entry-added`), never the folder
  or the entry it names. No file contents are ever logged.
- **Rule:** the report ("Save a report…") is shown whole before it is saved; the home's paths are left out of it by
  default, and one switch puts them back, still only paths inside the home. It holds no scan's path: a scan's fallback
  shows only its kind, the recent problems keep no detail, and the previous session's lines pass the same rules again.
  It is written only where the user saves it, by the system's dialog, and is exactly the text that was shown; the app
  sends it nowhere.
- **Why:** paths alone reveal a lot about a person; a report is made to be read and passed on, so it must be safe to
  read by anyone, and the user must see it first.
- **Enforced by:** the rules of `crates/diagnostics/src/redact.rs` and their tests, negatives first
  (`crates/diagnostics/src/tests/redact.rs`), and a property test that splices paths in and out of the home into
  values (`tests/property.rs`); the report's tests and its golden text (`tests/report.rs`,
  `crates/diagnostics/tests/golden/report.md`); the recent problems keep no `detail` (`crates/engine/src/problems.rs`
  tests); `save_report` takes only the id of a text the app kept (`app/tauri/src/diagnostics/`); the session files are
  written by `fresher-store` alone; a failed check's log lines name no entry or folder
  (`a_failed_check_logs_no_entry_or_folder_name`, `crates/e2e/tests/diagnostics.rs`). Review for call sites: no file
  contents and no entry's name in a log field.

## The user's own data

- **Rule:** the `user-data` module (plan 061) only sizes the Photos libraries in `~/Pictures`, Mail's `V<digits>`
  folders and Messages' attachments, from the sizes the walk already summed below them. It opens no file in them,
  reads no message, photo or attachment, keeps nothing but the sizes and sends nothing.
- **Why:** these folders hold the user's photos, mail and messages; their sizes are all Fresher needs to say where the
  space went and where in macOS the user makes it smaller.
- **Enforced by:** `modules/user-data/src/places.rs` (each holder sized by `SystemFacts::subtree`, the walk's sums,
  never a file read) and its tests (`modules/user-data/src/tests.rs`); review.
- **Rule:** the swap in use is read from the system's counter `vm.swapusage` by `sysctlbyname`, read-only: no process,
  no root, no prompt, nothing set.
- **Enforced by:** `crates/macos/src/ffi/sysctl.rs` (the new-value pointer is null) and `MacSwap`
  (`crates/system/src/swap.rs`); review.

## Local data only

- **Rule:** scan results, the scan cache, history and settings are stored only in the app's own folder in
  `~/Library/Application Support/`. Logs never contain file contents. The webview keeps no data of its own.
- **Why:** paths alone already reveal a lot about a person.
- **Enforced by:** `fresher-store`, the only crate that touches the app's data folder (the app hands it the folder);
  the window runs `incognito`, so the webview writes no cookies, caches or storage to the disk (plan 002); review.
- **Rule:** a module may read the contents of a small text file its own matches showed (a pointer or a version file of
  a developer tool): at most 4 KiB, a regular file only, never through a link, read anew at each call; its bytes are
  never logged, stored in the scan cache or the data folder, or sent anywhere.
- **Enforced by:** the contract of `SystemFacts::small_file` (`SmallFiles`, one bounded no-follow read) and its tests;
  that a module reads only files its matches showed is a rule of review
  ([`../architecture/modules.md`](../architecture/modules.md)).
- **Rule:** a module may read the asked keys of a property list its own matches showed: at most 64 MiB, a regular
  file only, never through a link, read anew at each call, only the strings and dates of the asked keys; the values
  are never logged, kept in the scan cache (which holds only the scanned file tree) or sent anywhere. As used, the
  `device-backups` module reads the five keys `Display Name`, `Device Name`, `Product Name`, `Product Type` and
  `Last Backup Date` of a backup's `Info.plist`, and no other file of the backup. Only the device's name, model and
  backup date reach a finding's title and reason. The cleanup journal keeps a removed backup's title and reason (name,
  model, date) in the data folder, as it keeps every removed item's path and reason, for History and put back. Every
  other value of the file, the phone number, IMEI and serial number first, never leaves the core.
- **Enforced by:** the contract of `SystemFacts::property_list` (one bounded no-follow read, only the asked keys
  returned) and its tests; that a module reads only files its matches showed is a rule of review.
- **Rule:** the history of scans (`points.jsonl`, plans [056](../plans/056-growth-since-last-scan/readme.md) and
  [010](../plans/010-history/readme.md)) keeps one point per scan, and a point holds only:
  - the names and ids of categories, modules, apps and the home's top-level folders, with their sizes;
  - the time, whether the scan saw everything, the disk's size, used and free space, and the versions of the app, of
    macOS and of each category's rule;
  - short hashes, as numbers: of the places left out of an entry (ignored by the user, not judged, or not entered for
    lack of access), and of the names of an app's data folders. They only tell whether the same was left out as before;
    the paths and the names themselves are not in the file.

  Never a deeper path, a file's content, an item's name or another account's name: no string in a point contains `/`.
  What the user ignored is in no entry and no total; only the disk's used space still counts it. The history is read
  only at the end of a scan the user pressed, to say what grew, when the user opens History's tab Disk over time and
  when the user chooses a pair of scans to compare, never at the app's start. The tab Disk over time also reads the
  cleanup journal, for what came back after a cleanup; only the times, the category ids and the sizes of its cleanups
  leave it for the history, never a path or an item's name. What History sends to the interface holds
  no path: an app's name, a top-level folder's own name and a category's id.
- **Enforced by:** the point builder's and the growth's tests (`fresher-engine`: no slash in a point or in what the
  interface gets, when the history is read) and the store's tests (`fresher-store`, `points/`).
- **Rule, as used:** the `local-ai-models` module reads the manifests of Ollama's models this way (small JSON lists of
  layer names, at most 4 KiB each, never through a link, only files its own matches showed), once per scan in `finish`,
  to tell which layers models share; it never logs, keeps or sends their bytes: only the digests and sizes it parses
  are used, and a model's name comes from the file's path. Tests: `modules/local-ai-models/src/ollama/manifest/tests.rs` (the 4 KiB edge, a link, not
  text) and the fixture home `fixtures/homes/local-ai-models-ollama-long.toml` (a manifest one byte over the limit).
- **Rule:** a development build started by `npm run dev` writes a record of each run (real paths of the Mac, never file
  contents) to `NO_COMMIT/dev-runs/` of the repository, which git ignores; a release build has no such code.
- **Enforced by:** `#[cfg(debug_assertions)]` on `app/tauri/src/dev_runs/`, the variable set only by `scripts/dev.ts`,
  `.gitignore`, the tests of `compose.rs` (`a_release_build_ignores_the_dev_runs_variable`).

## No other program runs with the app's permissions

- **Rule:** a program the app starts runs as its child, with its privacy permissions (Full Disk Access when granted),
  so only a program the app can vouch for is started: every program by its absolute path, never a name looked up in
  `PATH`; a program inside an app bundle (a Docker runtime's CLI) only when it carries the valid signature of the
  developer the module's table names.
- **Why:** another program of the user can plant a look-alike bundle (any bundle id is free to write, and
  `/Applications` is writable by an administrator without a password) or set the app's `PATH`, and would then run
  with the access the user granted to this app alone.
- **Enforced by:** `ProcessCommandRunner` refuses a bare program name as not installed (`crates/system/src/process.rs`,
  `a_program_named_without_its_absolute_path_is_never_looked_up`); the docker module asks `InstalledApps::signed_by`
  before it runs a CLI (`modules/docker/src/lib.rs`, the look-alike tests of `modules/docker/src/tests.rs`;
  `crates/system/src/code_check.rs`). Known limit: the signature covers the CLI file, not its bundle, and the check
  and the run are two steps. A look-alike bundle the attacker owns can hold a copy of, or a link to, the genuine signed
  CLI and swap it between the check and the run, with no write to the genuine bundle:
  [`../known-issues/app-docker-cli-checked-then-run.md`](../known-issues/app-docker-cli-checked-then-run.md).

## Least permissions

- **Rule:** the app asks for Full Disk Access only when a scan needs it, and explains why in plain English; it works
  with reduced coverage without it and says what it could not see.
- **Why:** trust; macOS shows the permission prompt to the user.
- **Enforced by:** the engine's coverage step and its tests (a scan never enters a guarded place that is not granted
  or opted into, and its result names what was not seen); the `Info.plist` test, which allows exactly five usage
  descriptions (`app/tauri/tests/info_plist.rs`); review. How it works: [`../architecture/permissions.md`](../architecture/permissions.md).

## No foreign code under the app's access

- **Rule:** code that runs inside Fresher runs with its Full Disk Access, so the app runs only its own code. The
  release bundle is signed as a whole with the hardened runtime and no entitlements: with the Developer ID and
  notarized from 0.2.0 (plan 048), ad hoc (`signingIdentity: "-"`) for 0.1.0 and for a local build. The system then
  refuses a library injected at launch (`DYLD_INSERT_LIBRARIES`), and the bundle's signature verifies (`codesign
  --verify --deep --strict`), so a downloaded copy opens with no warning (0.1.0's asked the user to allow it in System
  Settings instead of reporting it damaged). Users are never told to remove the quarantine attribute.
- **Why:** a same-user program without Full Disk Access could otherwise borrow Fresher's by starting it with a planted
  library; a bundle with a broken signature teaches users to turn off the system's checks.
- **Enforced by:** `bundle.macOS` in `app/tauri/tauri.conf.json` (`signingIdentity`, `hardenedRuntime`, no
  `entitlements`) and its test (`app/tauri/tests/config.rs`); `scripts/check-bundle.ts` (`npm run check:bundle`),
  which `npm run build` runs on the bundle it built, so CI's build job fails on a bundle without the `runtime` flag,
  with entitlements, or whose strict verify fails (plan 041); `npm run build:release`, run by the release workflow,
  checks the universal app and the app inside its disk image the same way (plan 013).
- **Rule:** the core and the modules start an external program only by its absolute path, never by a bare name the
  system would look up in `PATH`, which a same-user program can change for the app.
- **Enforced by:** the crate dependency guard (`scripts/check-crate-deps.ts`, `npm run check:crate-deps`, in the
  pre-push hook and CI), which fails on a bare program given to `Command::new` or to the command port's `run` in
  `crates/*/src` and `modules/*/src` outside tests (plan 041).
