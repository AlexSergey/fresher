# 053 — AI coding assistants' data

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** core, macos, system, engine,
cleaner, testing, sandbox, modules, e2e, app/tauri, app/ui, docs

> Built and squash-merged into `main` on 2026-12-01 on the user's word, before their walk; closed on 2026-12-05 after
> the user ran the test cases AA-01 to AA-05 ([`../../test-cases/ai-assistants.md`](../../test-cases/ai-assistants.md)).

Drafted on 2026-11-30, the headline of 0.3.0. Approved by the user on 2026-12-01 with every agent's call of the draft,
and a requirement that leads the design: never remove what an assistant has in progress or works with now, and show
which project each item belongs to. Designed on 2026-12-01 from a read of the code on
`feat/053-ai-assistants-data` (82b2fe5a) and of a real Claude Code install. The design, its decisions and the agent's
calls: [`00-design.md`](./00-design.md).

## Intent

The idea [AI coding assistants' data](../../ideas/ai-coding-assistants-data.md), from the first tester's feedback on
0.1.0. Terminal AI assistants keep every session in the home folder. On the developer's Mac, `~/.claude/projects`
alone holds 6.2 GB of transcripts; the settings, skills and plugins next to it are a few megabytes.

## Goal

A new module `ai-assistants` (group Development) offers each old session of Claude Code as one finding, titled by its
project and the day it was last written, High. A session open in a running assistant, every session of a project an
assistant works in, and every session written within the setting's days (14 by default) is left out with its reason;
when Fresher cannot tell what the assistant works on, nothing of it is offered. The cleaner skips a session written to
after the scan. Settings, memory, skills, plugins, the prompt history and everything else the user wrote are never
offered, and no transcript is ever read.

Branch `feat/053-ai-assistants-data`, squash-merged into `main` once, when plan 03 is done
([`../../workflow.md`](../../workflow.md)).

## Plans

| #   | Plan                                          | Status         | Depends on | What                                                                                     |
| --- | --------------------------------------------- | -------------- | ---------- | ---------------------------------------------------------------------------------------- |
| 01  | [The facts and the re-check](./01-facts/readme.md) | 🔨 in progress | —          | processes and working folders, the folders the walk saw, the cleaner's check 12, the sandbox's processes |
| 02  | [The module](./02-module/readme.md)           | 🔨 in progress | 01         | the table, the gathering, what runs now, the project, the decision, fixtures, registration |
| 03  | [End to end and docs](./03-end-to-end/readme.md) | 🔨 in progress | 02         | the case files, the core e2e, the UI's path, the catalogue and every doc                  |

01, then 02, then 03.

## Finish

The affected tests (core, macos, system, engine, cleaner, testing, sandbox, the module, e2e, app, UI), `npm run
check:texts`, `npm run pre-push`; `npm run dev:sandbox -- ai-assistants`, `-- ai-assistants-working` and
`-- ai-assistants-cannot-tell`, walking each `EXPECTED.md`; `npm run dev` on the developer's Mac (a dry run): the
running sessions and their projects left out, the old ones titled by their projects.

## Ideas and deferred items this touches

- [AI coding assistants' data](../../ideas/ai-coding-assistants-data.md) — becomes this plan.
- [Many small places](../../ideas/many-small-places.md) — the places this plan leaves to later.
- Deferred [The world outside the disk in a sandbox](../../deferred/sandbox-world.md): this plan adds the processes to
  the sandbox's world.
- New deferred items: [Session titles](../../deferred/ai-assistant-session-titles.md),
  [More of the assistants' places](../../deferred/ai-assistants-more-places.md),
  [The assistant's virtual machine image](../../deferred/ai-assistant-vm-image.md).

## Decisions

The user, 2026-12-01 (translated), in the autonomous run:

1. **The draft is approved with every agent's call as written** (calls 1 to 5 of the draft).
2. **Never delete what an assistant has in progress or works with now; ideally show which project or task each item
   belongs to** — the most important part of this plan.
3. **Old sessions are High** ("Only if you are sure"): a transcript is the only copy of the conversation.

## Agent's calls (to check)

The full list with the reasons: [`00-design.md`](./00-design.md), "Agent's calls". In short:

1. ~~Old transcripts are Medium (the draft's call 1)~~ — overruled: **High** (the user's decision 3).
2. **One finding per session**, titled by its project (refines the draft's call 2: 64 parts per item at most).
3. **14 days by default** (refines the draft's call 3: Claude Code trims at 30 days by itself).
4. Claude Code only; Codex deferred (the draft's call 4).
5. **A session's folder, file snapshots and environment folder leave with it**; no separate Safe category; the shell
   snapshots, pasted texts, debug and todo places are not claimed.
6. `history.jsonl` and `paste-cache/` are never offered (the draft's call 5).
7. A project is named only from a path that exists; otherwise "not found", never "no longer exists".
8. The process table and the running sessions' files both; either unreadable → nothing of the assistant is offered.
9. The act re-checks a write after the scan (check 12), not a newly started assistant.
10. Processes come through `RunningApps` with fail-safe defaults.
11. A dashed path token in tree descriptions for the sandbox and fixtures.
12. The Claude desktop app's virtual machine image is deferred.
13. Session titles are deferred.
14. No scan bench is due.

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
20. A project folder that is a link is never followed nor offered; an assistant working in a folder of its name leaves
    out every session of that assistant. A link inside a session, or an odd `.json` entry of the registry, keeps it.
21. A process whose short name cannot be read is named by its executable's file name; one whose name, executable and
    owner all cannot be read is another user's and is ignored.

## Conclusions

**Done on 2026-12-05, after the user's walk of AA-01 to AA-05 and the two UI fixes (the sidebar's Settings, the size
inside the disk ring).** The user's word (translated): "items 1, 4, 5, 6 I checked, all good, these plans can be closed".

**Built on 2026-12-01, autonomously with subagents; merged before the user's walk (the user's word).** Thirteen tasks,
each reviewed, a whole-branch review and one fix wave; the workspace's 5685 tests and the pre-push checks pass.

**Changed during the walk (2026-12-05, the user):** a session the assistant works on now (open in it, or of a project
it works in) is no longer shown as left out: the card of old sessions was tickable as a whole and its Details listed
those sessions, so they read as if they would go too. They are kept and not reported (`Verdict::Busy`); the reasons
`open` and `in-use` are gone. What cannot be removed is to show as information in Suggestions
([idea](../../ideas/suggestions.md)). AA-02 and AA-04 changed with it.

Also from the walk, for every module: a card and its details hold only what can be removed; every left-out line is
under "Found, but left out" on Scan (commit e2c3d6f9, `docs/architecture/README.md`).

**Learned:**

- A strict reading of "cannot tell" made the module useless on a real Mac: 173 of 455 processes belonged to other
  users, with no readable name or owner. A process is now named by its executable when its short name cannot be read,
  and one that shows nothing at all is another user's (call 21). The read-only diagnostic on the developer's Mac then
  answered: open sessions 2; offered 60; left out in use 163, open 2, recent 54.
- Each review found a way an assistant's work could still be offered: a subfolder of a project not found (call 18), a
  project folder that is a link (call 20), a session id in two projects (call 17). The rule that closes each one keeps
  more, never less.
