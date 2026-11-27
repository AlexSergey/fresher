# 047 — A first-run onboarding: design

**Status:** ✅ approved · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** core, engine,
sandbox, app/tauri, app/ui, e2e, docs

The design the plans argue from. Written from the idea [A first-run onboarding](../../ideas/first-run-onboarding.md),
the testers' feedback ([`../../deferred/tester-feedback-0.1.0.md`](../../deferred/tester-feedback-0.1.0.md)) and a
read-only research of the code on `feat/045-uninstall-everything` (2026-11-27); each step reads its code again before
it changes it.

## Intent

The second tester (2026-11-27, translated): "I opened it, scanned, and then saw many folders were not scanned; better
if it asked for the permission at once, with an option to skip, so I scan everything right away — a very minimal
onboarding." The user approved the idea the same day as the next plan, for 0.2.0, with the recommended decisions taken.

Today the first scan of a Mac without Full Disk Access ends with the access notice ("Fresher cannot see every
folder", with Open System Settings, How and, once settings were opened, Reopen Fresher). To scan everything the user
has to grant it, reopen the app and scan again: one wasted scan, and the notice comes after the result the user came
for.

## Goals

1. **Asked before the first scan.** On the first open, one screen asks for Full Disk Access, with **Open System
   Settings** and **Skip for now** of equal weight.
2. **Nothing without the user.** The screen scans nothing, starts nothing and adds no read of the disk at start; its
   own check of the permission runs only on the user's **Check again**.
3. **A grant reaches the scan.** Whether macOS applies the grant at once or only after Fresher reopens, the user ends
   on the Scan screen with Scan ready (never started).
4. **Shown once.** Any answer is kept; the screen never comes back. Skipping is a full answer: the scan works as
   today, and the access notice stays for those who skip.

## Non-goals

- **The rest of the draft [014](../014-onboarding/readme.md)**: "What this is", the scope screen, sample data and the
  one-time hints. 014 stays a draft; 047 builds only its third screen, smallest form.
- **The agreement of plan [039](../039-agreement-and-wording/readme.md)** is not moved into the first run (section 6).
- **The first tester's "the remove step was not noticed"** (point 1 of the deferred feedback): it is about the
  selection bar after a scan, not the first open; it needs its own mockup and stays in the deferred file, unchanged.
- **Any other permission**: the guarded folders, other apps' data, App Management and the tools keep their opt-ins and
  notices (plan 006). Full Disk Access covers the folders and other apps' data anyway.
- **A change of the probe or of plan 006's flows**: the start check, the focus re-check, the notice, the Permissions
  group and Reopen Fresher stay as they are (section 2).
- **Showing it again**: no "Show the welcome again" (section 7).

## The facts (what is there today)

- **The check.** `MacAccess::status` (`crates/system/src/access.rs:63-68`) asks `fresher_macos::full_disk_access`
  over `fda_candidates` (`crates/macos/src/privacy/check.rs:38-55`: `~/Library/Application Support/com.apple.TCC/TCC.db`,
  then `~/Library/Safari`): each is opened read-only and closed at once, not a byte read, never a prompt.
- **When it runs.** Once when the engine is built (`AccessView::new`, `crates/engine/src/access.rs:28-43`), again when
  the main window gains focus (`shell::on_focus`, `app/tauri/src/shell.rs:76-84` → `Engine::refresh_access`, the
  system's permissions only), and on Settings' **Check again** (`refresh_access` command → `check_access_again`, which
  also runs every module's tool check, `crates/engine/src/engine.rs:397-406`). `get_access_status` answers the last
  result and probes nothing.
- **The relaunch.** "A grant of Full Disk Access made while the app runs applies after a relaunch, so the card offers
  Reopen Fresher" (`docs/architecture/permissions.md`, "When macOS may prompt"); it is still unverified (plan 006/01's
  run by hand is open). `relaunch` (`shell.rs:90-`) is refused while a cleanup runs. The UI shows Reopen Fresher once
  `full-disk-settings-opened` was dispatched in the session (`state/reduce.ts:66`, not saved).
- **The notice.** `CoverageNotice` (`app/ui/src/screens/permission/coverage-notice.tsx`) renders `PermissionCard`
  for `all-files`, with the core's texts `core.access.all-files.{missing,unlocks,how,name}` and the UI's
  `ui.coverage.{open-settings,reopen,reopen.text,how}`.
- **A hidden setting.** The agreement's acceptance lives in the settings file under `core.agreement.version` and
  `core.agreement.accepted-at` (`SettingGroup::Agreement`, `crates/core/src/settings/core_schema.rs:73-77,135-150`):
  never shown as rows, refused by `update_setting` as unknown, kept by a reset (`KEPT_BY_RESET`,
  `crates/engine/src/settings.rs:24-27`), written only by `Engine::accept_agreement`, which refuses a file that is not
  `Loaded`. A sandbox case naming those keys is refused (`crates/sandbox/src/case.rs:1265`). A demo world states
  `agreement = "asked" | "accepted"` (`crates/sandbox/src/demo.rs:21-30`).
- **The start.** `connectCore` (`app/ui/src/state/connect.ts`) asks the dictionary, the agreement, the overview and
  the storage map; navigation starts on `{ kind: 'scan' }` (`state/navigation.ts`); `AppFrame` renders the screens
  once the dictionary is loaded (`screens/app-frame.tsx`).
- **Sandbox and development.** Sandbox mode never asks the Mac's access: its world states it (`StatedAccess`) or it
  is `UnknownAccess` (Full Disk Access `Unknown`). A development build's grant goes to the terminal or editor that
  started it, not to Fresher (`docs/architecture/permissions.md`, line 140): only a release build shows a real grant.

## Design

### 1. When the screen shows

The screen is **due** when the first-run answer was never given **and** Full Disk Access, as the engine last knew it,
is not `Granted`. The core decides it (no logic in the UI): `Engine::onboarding() -> OnboardingView { due: bool }`.

- The answer is a setting, `core.onboarding.answered` (a switch, default `false`), in a new hidden group
  `SettingGroup::FirstRun`: never shown as a row, refused by `update_setting` as unknown, kept by a reset, written
  only by `Engine::answer_onboarding()`. The pattern of the agreement, a key of its own (agent's call 1).
- `Granted` already: no screen, nothing written (a Mac that granted it before, a reinstall). `Unknown` or `Denied`:
  the screen. The answer is read from the settings in memory and the access the engine already holds: **no new read
  at start** (agent's call 2).
- 0.1.0's users have no answer: they see the screen once when they open 0.2.0 without Full Disk Access, which is the
  tester's case (agent's call 3).
- A settings file that is not `Loaded` (broken, newer, unreadable): the screen shows; `answer_onboarding` refuses with
  `SettingsReadOnly`, as a reset does, and the UI goes on to Scan anyway without a toast (the file's own notice in
  Settings already says the file is not used); the next start asks again (agent's call 4).

### 2. What reads the disk, and when

- **At start: nothing new.** The engine's existing check at its build and the focus re-check stay as plan 006 made
  them (an open and close of a protected file, no byte read, never a prompt; not a scan). The screen asks the core
  `get_onboarding` and `get_access_status`, both answers from memory.
- **Check again** on the screen is the screen's own check: a new thin command `probe_system_access` →
  `Engine::refresh_access()` (the system's permissions only, as the focus does), then the status. Not the existing
  `refresh_access` command: that one runs every module's tool check (external programs), which the first open must
  not start (agent's call 5).
- **Open System Settings** calls the existing `open_access_settings({ kind: 'all-files' })`: the core picks the pane,
  the UI names none.
- **Reopen Fresher** calls the existing `relaunch`.
- The focus re-check keeps running: coming back from System Settings, the engine may learn the grant and publish
  `access-changed`; the screen shows the state the store holds, so it may say "Full Disk Access is on" before Check
  again is pressed. The screen still moves on only on the user's press (agent's call 6, open question 1).

### 3. The screen's states

One screen, the window's whole content (no sidebar: there is nowhere else to go yet), the build banner above it as
on every screen. The texts below are the design's, word for word; the mockup (02/01) may change them, and what it
changes is written back here.

| State | When | Heading | Body | Actions |
| --- | --- | --- | --- | --- |
| **Asking** | due, System Settings not opened | "Give Fresher Full Disk Access" | "Fresher reads your disk only when you press Scan. To see every folder, even the ones macOS protects, turn on Full Disk Access." Then a separator and three tiles (below). | **Open System Settings**, **Skip for now** |
| **Waiting** | Open System Settings was pressed, access not granted | "Turn on Fresher in the list" | three numbered steps: "Find Fresher under Full Disk Access." · "Turn it on. If macOS offers to quit and reopen Fresher, let it." · "Come back and press Check again." | **Check again**, **Open System Settings** (again), **Skip for now** |
| **Not yet** | Check again pressed, still not granted (`Denied` or `Unknown`) | as Waiting | Waiting's steps, then "Not on yet. If you turned it on, Fresher sees it after it reopens." | **Reopen Fresher**, **Check again**, **Skip for now** |
| **On** | the store's Full Disk Access is `Granted` | "Full Disk Access is on" | "Fresher can see every folder. Nothing is read until you press Scan." | **Continue** |

- The three tiles of Asking (the user's taste: never a bare list; tiles with an icon and a tinted border): **"Only
  names and sizes"** — "It never reads what is inside your files." · **"Nothing leaves your Mac"** — "No account, no
  upload, no background work." · **"Nothing goes without you"** — "It removes only what you confirm." The first is
  the meaning of `core.access.all-files.unlocks` ("It still reads only names and sizes"); each line is a promise the
  goal and the restrictions already make (privacy, deletion safety, rules 10). No chart: before a scan there is no
  data to draw, and the screen shows none it does not have (agent's call 7).
- **Skip for now** and **Open System Settings** have equal weight (014's call 2); neither is the window's default
  action, as in the access card ("Open System Settings is a plain button, never the default action").
- A line under the actions in Asking: "You can turn it on later in Settings, Permissions." (where the same buttons
  live, section 7).
- **Continue** and **Skip for now** land on Scan, `{ kind: 'scan' }`, with Scan ready and not started.

### 4. The answer

- **Skip for now**, **Continue** and the first **Open System Settings** each call `answer_onboarding` (idempotent).
  Open System Settings answers too, because macOS's own "quit and reopen" ends this process: the new one must open
  on Scan, not on the screen again (agent's call 8).
- After a reopen with the grant applied: the start check says `Granted`, the answer is kept, so the window opens on
  Scan with Scan ready, and the first scan sees every folder (goal 3).
- After a reopen without a grant (the user turned nothing on): Scan; the access notice after the scan, as today.
- Quitting from the screen without any press: nothing is written; the next open shows it again.

### 5. The UI's state and routing

- `connectCore` also asks `get_onboarding` (a read of memory). The store holds `onboarding: 'loading' | 'shown' |
  'hidden'`: `due` → `shown`, otherwise `hidden`; a failed ask → `hidden` (the screen never blocks the app).
  `onboarding-answered` → `hidden`.
- `AppFrame` renders, once the dictionary is loaded and `onboarding` is not `loading`: the onboarding screen while
  `shown`, otherwise the shell with its sidebar and the current screen. The quit question and the agreement gate stay
  as they are (neither can be asked before the first scan).
- The screen's state (section 3) is derived from the store: `fullDiskSettingsOpened` (existing), the access status
  (`requestAccess`, existing), and the screen's own `checked` (Check again was pressed). Every call goes through the
  typed IPC module (`ipc/index.ts`): `getOnboarding`, `answerOnboarding`, `probeSystemAccess` are added there.
- Focus: on show, the heading takes the focus (as a screen of the stack does); every action is a button reached by
  Tab; Escape does nothing (there is no "cancel" of a first run). VoiceOver reads the heading, the body, the tiles as
  a list, then the actions.

### 6. Why the agreement is not merged into it

The draft 014 planned the agreement as the last first-run screen (its call 7). Not here, because:

- the agreement is about removing, and plan 039 asks it **right before the first cleanup**, when its five lines mean
  something; at the first open they are a wall before anything was found, which the tester asked not to have
  ("very minimal");
- the agreement is versioned and guarded by the engine at every prepare and confirm; a first-run screen that can be
  skipped cannot be an acceptance, so a merged screen would still need the sheet before the first cleanup;
- one screen with one question keeps Skip honest: skipping the permission must not also skip, or accept, anything
  else.

014's call 7 is left to 014; plan 03 notes it there.

### 7. Not reachable again

Settings → Permissions already offers everything the screen does: the Full Disk Access row with Open System Settings,
Reopen Fresher once opened, and Check again; the access notice offers it after a scan. A second way to the same
buttons adds a route and a setting for nothing (agent's call 9). A reset of the settings keeps the answer, as it keeps
the agreement's: a reset is about preferences, not about being asked again.

### 8. The sandbox, the demos and the e2e mock

- **A fresh sandbox is a first run**: its data folder holds no answer and its Full Disk Access is stated or `Unknown`,
  so `npm run dev:sandbox -- <feature>` opens on the screen. Skip for now goes on; the walk of any later plan costs
  one press. `EXPECTED.md`'s header gains one sentence, as for the agreement: "A fresh sandbox opens on the first-run
  screen: Skip for now goes on to Scan." In a sandbox Open System Settings opens the Mac's real System Settings (the
  only real program a sandbox runs, as today), and Check again probes the stated world.
- A case file whose `[settings]` name `core.onboarding.answered` is refused when it is parsed, as the agreement's keys
  are: a case states the world, not the user's answers.
- **A demo world** states `onboarding = "shown" | "answered"`, default `"answered"`, so the recordings of plan 038
  stay as they are (a demo of the screen can state `"shown"`) (agent's call 10).
- **The e2e core mock** answers `onboarding: 'answered'` by default, so no existing spec changes; a script
  `onboarding: 'due'` and `probe: 'granted' | 'denied'` drive the new specs.

## Tests

- **Core**: the schema holds `core.onboarding.answered` in `FirstRun`, default `false`; `OnboardingView` serializes as
  `{ due }`.
- **Engine** (negatives first): `update_setting` of the key is refused as unknown; `answer_onboarding` on a broken or
  newer file is refused with `SettingsReadOnly` and saves nothing; not due when answered; not due when Full Disk Access
  is `Granted`, and nothing is written; a reset keeps the answer. Positives: due on a fresh store with `Denied` and
  with `Unknown`; `answer_onboarding` saves once and the next engine over the same store is not due.
- **Shell** (`app/tauri`): the three commands answer the engine's; `probe_system_access` runs no tool check (a
  counting `CommandRunner`), `refresh_access` still does.
- **Sandbox**: a `[settings]` with the key is refused; a demo's `onboarding` parses, defaults to `answered`, refuses
  another value; the header sentence.
- **UI unit**: the reducer (`loading` → `shown`/`hidden`, a failed ask → `hidden`, answered → `hidden`); the frame
  renders the screen while `shown` and the shell otherwise, nothing while `loading`; each state of section 3 with its
  texts and buttons; each press calls its IPC function once; Skip and Continue navigate to Scan and start no scan; a
  refused `answerOnboarding` still goes on and shows no toast.
- **e2e** (`app/ui/e2e/onboarding.spec.ts`): negatives — an answered or granted world opens on Scan; the screen
  starts no scan (the mock's `start_scan` never called); Escape leaves nothing. Positives — Skip lands on Scan with
  Scan ready; Open System Settings then Check again `granted` → On → Continue → Scan; Check again `denied` → Not yet
  with Reopen Fresher; the answer is sent once per press. axe on every state; keyboard (Tab order, no default
  action); visual baselines of Asking, Waiting, Not yet and On (chromium, webkit); the gallery story.

## Risks

- **macOS's own dialog.** After a grant, System Settings may offer to quit and reopen the app. Its exact words and
  whether the grant applies without it are unverified (plan 006/01); the texts say "if macOS offers to quit and
  reopen Fresher, let it" and the screen works both ways (Check again, or Reopen Fresher). The walk records what
  happens, and a wrong text is fixed before 03/02 closes.
- **The pane's address** (`open_access_settings` for `all-files`) is plan 006's and unverified on 0.2.0's macOS; the
  walk checks it opens Full Disk Access.
- **A tester who skips** sees the same notice as in 0.1.0 after the scan; nothing is lost, the screen asked once.
- **The development build cannot show a grant**: the walk needs a local release build (open question 4).

## Deferred

Nothing new. The first tester's point 1 (the remove step not noticed) stays in
[`../../deferred/tester-feedback-0.1.0.md`](../../deferred/tester-feedback-0.1.0.md); the rest of 014 stays a draft.

## Open questions

1. **The focus re-check while the screen shows.** The ask was "access is probed only when the user presses a button".
   The engine already checks at its build and when the window gains focus (plan 006, not a read of any file's bytes,
   never a prompt). Recommended: keep both as they are; the screen adds only Check again, and moves on only on a
   press. The alternative: the screen ignores `access-changed` until Check again is pressed (the state is the same
   one the rest of the app shows, so it would disagree with Settings for a moment).
2. **Not reachable again.** Recommended as written (section 7). The alternative: a "Show the first-run screen" button
   in Settings → Permissions.
3. **0.1.0's users see it once in 0.2.0** when they have no Full Disk Access. Recommended: yes (the testers are the
   case). The alternative: only a fresh settings file shows it.
4. **The walk needs a local release build** of the branch with the Full Disk Access grant reset (`tccutil reset
   SystemPolicyAllFiles <bundle id>`) and the settings file moved aside: a development build's grant goes to the
   terminal. Recommended as written (03/02).
5. **The three tiles** (section 3): recommended, as the user's taste asks for tiles, not a bare text; the alternative
   is the heading, the text and the buttons only. The mockup shows both; the user picks.

## The user's decisions (2026-11-27)

- The idea is approved as the next plan, for 0.2.0, "a very minimal onboarding": one screen asking for Full Disk
  Access with a way to skip, before the first scan.
- The recommended decisions are taken (below); the design waits for the user's approval, and the mockup (02/01) is
  approved by the user before the screen is built.
- 2026-11-27, later: "take the recommended ones": the design is approved, and every open question takes its
  recommendation: the focus re-check stays (1); the screen is not reachable again (2); 0.1.0's users without Full
  Disk Access see it once (3); the walk uses a local release build with the grant reset (4); the three tiles (5); the
  first tester's "the remove step was not noticed" stays out of this plan, in the deferred feedback file.
- The mockup (02/01) is drawn with both forms (tiles, and text only); the screen is built with the tiles at once,
  and the user approves or picks the other form at the walk (the user works on other things today).
- 2026-11-27, later still, on the published mockup: "good": the mockup is approved and the tiles form stays (open
  question 5); the approval is no longer left for the walk.

## Decisions taken (recommended, 2026-11-27)

Each is also an agent's call to check below.

- One screen, shown once, on the first open without Full Disk Access; any press answers it; not reachable again
  (Settings → Permissions and the access notice do the same).
- It scans nothing and adds no read at start; its own check is Check again, the system's permissions only, no tool.
- Buttons: Open System Settings (the core's pane), Skip for now, then Check again, Reopen Fresher (the existing
  relaunch), Continue; granted → Scan with Scan ready, never started.
- The existing access notice, Permissions group and Reopen Fresher stay unchanged for those who skip.
- The agreement is not merged into it (section 6).
- The first tester's "the remove step was not noticed" is out of scope and stays deferred.
- A mockup first, approved by the user.

## Agent's calls (to check)

1. **The answer is its own hidden setting**, `core.onboarding.answered` in `SettingGroup::FirstRun`, written only by
   `Engine::answer_onboarding`, kept by a reset; a switch, not a version (a later onboarding decides its own).
2. **The core decides `due`**: not answered and Full Disk Access not `Granted`, from memory only.
3. **0.1.0's users are a first run** for this screen.
4. **A settings file not `Loaded`**: `SettingsReadOnly`, the UI goes on silently, the next start asks again.
5. **A new command `probe_system_access`** (the focus's check) for the screen's Check again, not `refresh_access`
   (which runs the tools).
6. **The screen shows the store's access**, the focus re-check included; it moves on only on a press.
7. **Three promise tiles, no chart**, with texts the goal and the restrictions already hold.
8. **Open System Settings answers the screen**, so macOS's quit-and-reopen opens on Scan.
9. **Not reachable again**; a reset keeps the answer.
10. **A fresh sandbox is a first run; a demo world defaults to `answered`; the e2e mock too.**
11. **The whole window, no sidebar**, while the screen shows; the build banner stays.

## Conclusions

See [`readme.md`](./readme.md), "Conclusions".
