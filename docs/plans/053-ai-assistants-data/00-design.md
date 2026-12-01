# 053 — AI coding assistants' data: the design

**Status:** 🔨 in progress · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** core, macos, system, engine,
cleaner, testing, sandbox, modules, e2e, app/tauri, app/ui, docs

## Intent

The idea [AI coding assistants' data](../../ideas/ai-coding-assistants-data.md), from the first tester's feedback on
0.1.0: terminal AI assistants keep every session in the home folder. On the developer's Mac, `~/.claude/projects`
holds 6.2 GB of transcripts in 18 project folders; the settings, skills and plugins next to it are a few megabytes.

The user, 2026-12-01 (translated), the most important part of this plan: "We will work with AI agents' data — an
important part; it must be thought through so we never delete what an agent has in progress or is working with right
now. Ideally, show which project or task each item belongs to."

## Goals

1. An old session of Claude Code is offered as one finding: its transcript with everything kept for that session
   alone, titled by the project it belongs to and the day it was last written.
2. **Nothing an assistant works with now is offered.** A session open in a running assistant, and every session of a
   project an assistant is working in, is left out with its reason; when Fresher cannot tell what the assistant is
   working on, nothing of that assistant is offered.
3. **Nothing written after the scan is removed.** The cleaner skips a session item that changed between the scan and
   the act.
4. Everything the user wrote or configured is never offered: settings, memory, skills, plugins, agents, commands,
   instructions files, credentials, the prompt history, the pasted texts.
5. Names, sizes and times only: no transcript is ever opened.

## Non-goals

- Reading a transcript's content, or a session's title (privacy, [`goal.md`](../../goal.md) section 7): deferred,
  [`ai-assistant-session-titles.md`](../../deferred/ai-assistant-session-titles.md).
- Codex and other assistants: no install could be checked; deferred,
  [`ai-assistants-more-places.md`](../../deferred/ai-assistants-more-places.md).
- The Claude desktop app's virtual machine image (10.7 GB on the tester's Mac): deferred,
  [`ai-assistant-vm-image.md`](../../deferred/ai-assistant-vm-image.md) (call 12).
- The scratch projects an assistant creates: they are projects, covered by `stale-projects` and Largest → Folders.
- Changing an assistant's own retention setting: Fresher never writes another app's settings; the category's
  description names Claude Code's `cleanupPeriodDays`.

## What was found on a real install

Read on the developer's Mac on 2026-12-01 (Claude Code 2.1.333, native build), names, sizes and times only:

| Place under `~/.claude`         | What it is                                                                     | Size     |
| ------------------------------- | ------------------------------------------------------------------------------ | -------- |
| `projects/<project>/<id>.jsonl` | a session's transcript, `<id>` a UUID, written while the session runs          | 6.2 GB   |
| `projects/<project>/<id>/`      | the session's own folder: `subagents/` (agent transcripts), `tool-results/`     | (in it)  |
| `projects/<project>/memory/`    | the user's memory files for the project                                        | small    |
| `projects/<link>`               | a project folder may be a symbolic link to another                              | —        |
| `file-history/<id>/`            | snapshots of the files a session edited, for its rewind                         | 12 MB    |
| `session-env/<id>/`             | one folder per session, empty                                                  | 0        |
| `sessions/<pid>.json`           | one small file per **running** session: `pid`, `sessionId`, `cwd` and others    | < 1 KB   |
| `shell-snapshots/`, `paste-cache/`, `backups/`, `cache/`, `plugins/`, `skills/`, `history.jsonl`, `settings.json`, `stats-cache.json`, `telemetry/`, `feedback/` | the shell's state of running sessions, the user's pasted texts (named from `history.jsonl`), the tool's own backups and caches, the user's plugins and skills, the prompt history, the settings | 40 MB |

Four facts shape the design:

1. **The project folder's name is the session's working folder, encoded**: every character that is not an ASCII
   letter or digit becomes `-` (`/Users/me/work/shop` → `-Users-me-work-shop`). The encoding loses `/` against `-`,
   `.`, `_` and spaces, so a name cannot be decoded for sure; a path is matched by encoding it.
2. **Claude Code trims its own transcripts**: the oldest transcript on the Mac was exactly 30 days old, the default of
   its `cleanupPeriodDays` setting, and `.last-cleanup` was written that morning. With the draft's 30 days the module
   would offer almost nothing on a default install (call 3).
3. **A running session is listed** in `sessions/<pid>.json` with its `sessionId` and `cwd`; the file is removed when
   the session ends. Fresher reads `pid` (from the file's name), `sessionId` and `cwd` only.
4. **The assistant's process** is named `claude.exe` by the process table's short name (`claude` in `ps`), its
   executable's path is not given, and its working folder is the project's folder. A build run by Node is a `node`
   process: only its `sessions/` file tells it is Claude Code.

Session keyed leftovers without a transcript were 0 of 111 in `file-history` and 5 of 283 in `session-env` (Claude
Code's own trimming removes them): not worth a category now (call 5).

## The design

### 1. The module

A new module `ai-assistants` (`fresher-module-ai-assistants`, group **Development**), code with a data table, in the
shape of `xcode` (a table of places, a pure decision in `finish`, one report).

- **The table** `assistants.toml`, one row per assistant: `id` (`claude-code`), `name` ("Claude Code"), `folder`
  (`home`), `root` (`.claude`), `processes` (the process table's short names that mean the assistant:
  `["claude", "claude.exe"]`), `registry` (`sessions`), `projects` (`projects`), `keyed` (the session-keyed folders
  that leave with the session: `["file-history", "session-env"]`). A place not in the row is never claimed (no
  "Other"); the row is checked when the module is built.
- **One category**: `ai-assistants.sessions`, "Old AI assistant sessions", **High** (only if you are sure; the
  user's decision 3): a transcript is the only copy of the conversation, a removed session cannot be resumed and some
  users keep transcripts as a record of their work. Icon `log`.
- **One setting**: `ai-assistants.older-than-days`, a `DaySetting` of 7 to 3650 days, **14** by default (call 3).
- **Interests**, all under `KnownFolder::Home`, built from the row:
  1. `.claude/projects/*/*`, `Claim::Whole`: every entry of a project folder, summed whole, a folder with its
     `inside`. The module keeps only a regular file named `<UUID>.jsonl` (the transcript) and a folder named `<UUID>`
     (the session's folder); `memory/` and anything else are not claimed.
  2. `.claude/file-history/*`, `Claim::Whole`: a folder named `<UUID>` is the session's file snapshots.
  3. `.claude/session-env/*`, `Claim::Whole`: a folder named `<UUID>` is the session's environment folder.
  4. `.claude/sessions/*`, `Claim::Item`, `only_suffixes([".json"])`: the running sessions' files, read in `finish`
     through `cx.system().small_file` (a file it matched, at most 4 KiB, never a link). Never offered.

  A UUID is 36 characters, 8-4-4-4-12 lowercase hex digits and hyphens; anything else is not a session.
- **A session** gathers, by its id, the transcript (required: no transcript, no session) and the session's folder,
  file snapshots and environment folder when present. A project folder that is a link is not walked (the walk never
  follows a link), so its sessions are seen once, in the folder it points to.

### 2. Which project a session belongs to

`project.rs`, a pure function `project_of(folder_name, candidates) -> Project`: the first candidate path whose encoding
(fact 1) equals the project folder's name. The candidates, in order:

1. the working folders of the running sessions (`sessions/*.json`' `cwd`) and of the assistant's processes;
2. the roots of the projects the walk found (`cx.system().projects()`);
3. the name decoded with every `-` read as `/`, only when the last walk saw it as a folder
   (`cx.system().walked_folder(path)`, design 6).

`Project::Found { path }` names the project by its folder's name and shows its path; `Project::NotFound { name }` shows
the encoded name without the home's own encoded prefix (`Desktop-Work-shop`) and says Fresher did not find the folder
(call 7). Fresher never says the folder no longer exists: a folder outside the scan or on another volume is not seen.

The finding's title (`ai-assistants.title`): "{project}: {assistant} session of {date}" (the date of its last write);
its subject is the transcript; its reason (`ai-assistants.reason.found`): "Last written {date}. Its project is
{path}." or (`ai-assistants.reason.not-found`): "Last written {date}. Fresher did not find its project folder, which
{assistant} named {name}." A left-out item carries the same title, so Scan's left-out lines name the project too.

### 3. What the assistant works with now

`live.rs`, a pure function from three inputs to `Live`:

- the process table: every process's id and short name (`cx.system().processes()`, design 5); an error → cannot tell;
- the running sessions' files: each `sessions/<digits>.json` the walk matched, read whole by `small_file`; the place
  `.claude/sessions` read in full or absent (`cx.place_seen`), else cannot tell;
- each assistant process's working folder (`cx.system().working_folder(pid)`).

```
Live::Known { sessions: BTreeSet<SessionId>, folders: BTreeSet<PathBuf> } | Live::CannotTell
```

The rows, in order:

1. The process table cannot be listed → `CannotTell`.
2. `sessions/` was not read in full → `CannotTell`.
3. For each `sessions/<pid>.json` whose `<pid>` is a running process (any name: a reused pid keeps, never removes):
   the file is not a readable text, not JSON, or lacks a `sessionId` string or an absolute `cwd` → `CannotTell`; else
   its `sessionId` joins `sessions` and its `cwd` joins `folders`. A file of a process that is not running is a
   leftover of a session that ended and is ignored. Only these two fields are read (a struct of two fields; serde
   skips the rest, so the session's `name` is never read).
4. For each process whose short name is one of the row's `processes`: its working folder joins `folders`; another
   user's process is ignored (their assistant keeps their own home); a folder that cannot be read → `CannotTell`.
5. `Known`.

A session is **in use** when its id is in `sessions` (open in a running assistant), or when its project's folder name
equals the encoding of one of `folders`, or its found project's path is an ancestor of one of `folders` (the assistant
works inside it). Every part of an in-use session (its folder, its snapshots, its environment) is left out with it.

### 4. The decision

`decide.rs`, a pure function per session, the first row that applies:

| #   | Situation                                                                                      | Verdict                       |
| --- | ---------------------------------------------------------------------------------------------- | ----------------------------- |
| 1   | the transcript is not a regular file, or a part is a link                                      | not claimed                   |
| 2   | a part's folder was not read in full (`inside.complete` is false)                              | not claimed                   |
| 3   | a socket, a pipe or a device inside a part                                                     | left out `special` (kept)     |
| 4   | a part, or an entry inside it, is not the user's, locked or a system file                      | left out `not-yours` (kept)   |
| 5   | `Live::CannotTell`                                                                             | left out `cannot-tell`        |
| 6   | its id is a running session's                                                                  | left out `open`               |
| 7   | its project is one an assistant is working in                                                  | left out `in-use`             |
| 8   | no part has a known time, or the newest time of its parts is within the setting's days        | left out `recent`             |
| 9   | otherwise                                                                                      | offered                       |

The newest time of a part is its modification or status change (a file) or `inside.newest_change` (a folder). Rows 5
to 8 are for now (`LeftOutKind::ForNow`): Scan lists each such session by its title and path with the reason.

The left-out texts (`ai-assistants.left-out.*`); a reason is a key without arguments, and the item's title names the
assistant and the project:

- `cannot-tell`: "Fresher could not tell what the assistant is working on now, so none of its sessions is offered.
  Scan again; if it stays, close the assistant first."
- `open`: "This session is open in the assistant now."
- `in-use`: "The assistant is working in this project now. Close it there to have this session offered."
- `recent`: "Written in the last days; you may come back to it."
- `special`, `not-yours`: as the other modules say them.

### 5. The processes, through the running apps' port

`RunningApps` (`fresher-core`) gains two methods with fail-safe defaults, so every existing fake and adapter keeps
compiling and answers "cannot tell":

```rust
/// Every process of the system but this one, by id and short name. The default answers an error.
fn processes(&self) -> Result<Vec<ProcessEntry>, SystemError>;
/// The working folder of process `pid`. The default answers `WorkingFolder::Unknown`.
fn working_folder(&self, pid: u32) -> WorkingFolder;
```

`ProcessEntry { pid: u32, name: Option<String> }`; `WorkingFolder::{At(PathBuf), OtherUser, Unknown}`.
`SystemFacts::processes()` lists them once per scan (like `running_apps()`); `SystemFacts::working_folder(pid)` asks
each time. `MacRunningApps` answers from `fresher_macos::running_processes()` and a new `fresher_macos::working_folder`
that wraps the existing `ffi::libproc::working_folder` and `owner` (no new `unsafe`). `FakeRunningApps` gains
`with_processes(Vec<FakeProcess>)`. The sandbox's world states its processes (design 8), never the Mac's.

### 6. The folders the walk saw

`SystemFacts::walked_folder(&Path) -> bool`: whether the last walk's tree holds the path as a folder
(`DiskWalk::subtrees`, which reads no disk). The engine hands the walk to the facts after a walk that was not cancelled
(`SystemFacts::set_walk`, beside `set_projects`), so it is known in every module's `finish`; `false` during the walk
and after a failed one. `run_module` (`fresher-testing`) does the same.

### 7. The re-check at the act: unchanged since the scan

Between the scan and the confirmed act an assistant may resume a session and write to it. The cleaner today re-checks
the identity, the kind and a growth of more than 25 % and 64 MiB: an appended transcript passes. So:

- `NewFinding::unchanged_since(Timestamp)` (opt-in): the newest modification or status change the scan saw of the
  finding's parts and everything inside them. Carried to `PlanItem` (not serialized, never journaled).
- **Check 12** of the cleaner's guard (`crates/cleaner/src/guard`), at the act (`Depth::Full`), after check 11: the
  newest modification time of the item and everything inside it, read from the held handles (the walk of check 11
  gives it for a folder), must not be later than `unchanged_since`; else the item is skipped, `SkipReason::Changed`
  ("It was written to after the scan, so Fresher left it alone." / "Scan again and review it once more."). An item of
  several parts is checked in every part before the first moves. A finding without `unchanged_since` is not checked.
- The modification time only is read at the act: a status change alone (an extended attribute, a permission) does
  not make the item change, so no false skips; the scan's bound includes status changes, so it is never lower.
- The module sets it on every finding. Together with check 10 (no open file of the user's processes is inside the
  item, refreshed every two seconds) and the scan-time guards, an item is removed only if nothing wrote to it since
  the scan. Whole seconds are enough: an offered session's newest time is at least 7 days old, so any write after the
  scan is days later than the bound.

**What stays possible** (call 9): an assistant started in the project after the scan and resuming an old session
whose transcript is not yet written when the act runs: the transcript goes to the Trash, where it can be put back.
Resuming writes to the transcript at once, so the window is the seconds between the resume and its first write.

### 8. The sandbox

- A world states processes: `[[case.process]]` in a case file, `[[process]]` in `world.toml`: `name` (required),
  `pid` (optional; else 4000 and up in order), `folder` (a path under the sandbox's root; absent: the folder cannot be
  read), `other-user` (default false). `World::running_apps()` answers them through `FakeRunningApps::with_processes`;
  the sandbox never lists the Mac's processes.
- **The dashed path**: a case file's or a fixture home's path may hold `{dashed:<path>}`, which the tree description
  replaces, when the tree is laid out, with the absolute path of `<path>` under the tree's root (canonical) with every
  character that is not an ASCII letter or digit made `-`. The project folders of a case can then name a project of
  the sandbox, whose absolute path is not known when the case is written.
- Case files: `ai-assistants.toml` (no process: old, recent, never-offered, unknown project, found project),
  `ai-assistants-working.toml` (an assistant process in one project, a running session's file), and
  `ai-assistants-cannot-tell.toml` (an assistant process whose folder cannot be read). Processes are shared by every
  case of a file, so each world is a file of its own (as `xcode-open.toml`).

### 9. The screen

No new component and no business logic in the UI: the category's card, its Details with each session titled by
project and date over its path, the left-out lines naming each session kept for now with its reason, Review, the
cleanup, the module's switch and day setting in Settings. The cleanup's skipped line shows the new skip reason's text
from the core.

### 10. Privacy

The module reads names, sizes and times; of a running session's file only `sessionId` and `cwd`; of a process only its
id, short name and working folder, and only for the row's assistant names. Nothing is written: the paths go into
findings and left-outs like every module's. A rule in [`../../restrictions/privacy.md`](../../restrictions/privacy.md),
"AI assistants' sessions".

## Open questions

None.

## Decisions

The user, 2026-12-01 (translated), in the autonomous run:

1. **The draft is approved with every agent's call as written** (the draft's calls 1 to 5, below as calls 1 to 5 with
   what this design refines).
2. **Never delete what an assistant has in progress or works with now; ideally show which project or task each item
   belongs to.** The most important part of this plan (design 3, 4, 7 and 2).
3. **Old sessions are High, "Only if you are sure"**, every one of them (2026-12-01, asked between Medium,
   Medium with sessions over 30 days at High, and High): a transcript is the only copy of the conversation.

## Agent's calls (to check)

1. ~~**Old transcripts are Medium, "Look before removing"**~~ — **overruled by the user's decision 3: High.** Never
   ticked by the tile's All above Safe. *(The draft's call 1; its "leftovers are Safe" is replaced by call 5.)*
2. **One finding per session, not per project folder** (refines the draft's call 2, accepted 2026-12-01). An item of
   several paths holds at most 64 parts, each held open at the act, and a project of 100 old sessions has 100 to 400
   parts; per session, the user also keeps exactly the sessions they want, and each one is titled by its project
   (the user's decision 2). `logs` offers one finding per file, so long lists are known to the screens.
3. **Default 14 days, range 7 to 3650**, setting `ai-assistants.older-than-days` (refines the draft's call 3, accepted
   with 30 days). Claude Code removes transcripts older than 30 days by itself by default: at 30 the module would
   offer almost nothing. 14 days of no write, no running session and no assistant in the project.
4. **Claude Code only** (the draft's call 4, accepted): no Mac with Codex could be checked; its row is deferred.
5. **The session's own folder, file snapshots and environment folder leave with its transcript**, in one item. The
   other places are not claimed: orphan keyed folders are almost none (Claude Code trims them), the shell snapshots
   belong to running sessions with no key to tell whose, the pasted texts are named from `history.jsonl` (the user's
   words), and `debug/` and `todos/` were not on the checked install. Deferred with the rest.
6. **`history.jsonl` is never offered** (the draft's call 5, accepted), nor `paste-cache/`, which it names.
7. **A project is named only from a path that exists**: a running session's or process's folder, a project the walk
   found, or the name read with `-` as `/` when the walk saw that folder. Otherwise "Fresher did not find its project
   folder", never "it no longer exists".
8. **What a running assistant works on is read from the process table and its running sessions' files**, both, and
   when either cannot be read, or an assistant's folder cannot be read, nothing of the assistant is offered.
9. **The act re-checks a modification after the scan (check 12), not a newly started assistant**: a new assistant in the
   project writes its own new session; an old one changes only when resumed, which writes to it. The cleaner stays
   unaware of modules. What stays possible: the registry is listed during the walk and read in `finish`, so a session
   resumed after `sessions/` was listed is not seen as open; check 12 skips it once it writes.
10. **The processes come through `RunningApps`**, with fail-safe defaults, not a new port: twenty places build the
    system's ports, and a fake that states no processes must answer "cannot tell".
11. **The dashed path token** in tree descriptions, so the sandbox and the fixtures can lay out a found project.
12. **The Claude desktop app's virtual machine image is deferred**: it may hold the machine's own disk with the user's
    files, no Mac here has the app to check its layout, what the app does without it, or its processes.
13. **The session's title is deferred**: the running sessions' files hold a `name`, but only while a session runs
    (when it is left out anyway); an old session's title is in its transcript, which is never read.
14. **No scan bench is due**: the module adds three whole claims and one item claim under `~/.claude`, about 300
    entries on the developer's Mac.

### As built (rulings during the build; each makes the module keep more)

15. A process is another user's only by its owner's uid; an owner that cannot be read means "cannot tell".
16. A process with no name counts as a possible assistant: its folder is kept, and an unreadable folder means
    "cannot tell".
17. A session folder joins its transcript only within the same project folder; a session id with more than one
    transcript is not claimed at all.
18. A project is in use also when an assistant works in any subfolder of it (by the encoded name's prefix), even when
    the project folder was not found.
19. Check 12 also skips an item whose modification time, or that of anything inside it, cannot be read; times are
    compared in whole seconds.
20. A project folder that is a link is never followed nor offered: an item interest on `projects/*` records each link's
    name, and when an assistant works in a folder of a link's name or below it (the rule of call 18), every session of
    that assistant is left out `in-use`, since the link's target is never read. A session folder or a keyed folder that
    is a link stays a part of its session, so the session is not claimed (row 1). A `.json` entry of the registry that
    is not a regular file named `<digits>.json`, or that is not a regular file, makes the assistant "cannot tell".
21. The process list holds every process. One whose short name cannot be read is named by its executable's file name
    (`launchd`; an executable `claude` or `claude.exe` still matches exactly). One whose name, executable and owner all
    cannot be read is another user's, a protected one or one that ended, and is ignored: the user's own processes
    always give them, and on the developer's Mac 173 of 455 processes, all of other users, gave none of the three,
    which made every scan "cannot tell". A process of the user's (its owner read) keeps calls 15 and 16.

## Conclusions

Not written yet.
