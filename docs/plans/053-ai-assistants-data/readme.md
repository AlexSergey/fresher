# 053 — AI coding assistants' data

**Status:** 📝 draft · **Version:** 0.3.0 · **Date:** 2026-11-30 · **Modules:** modules, core, testing, sandbox, e2e,
app/ui, docs

A one-file draft: the design in short, with the recommended decisions taken as agent's calls. Plans, steps and
`00-design.md` are written when the draft is approved. The headline of 0.3.0 (the user, 2026-11-30).

## Intent

The idea [AI coding assistants' data](../../ideas/ai-coding-assistants-data.md), from the first tester's feedback on
0.1.0. Terminal AI assistants keep every session in the home folder and never trim it. On the developer's Mac,
`~/.claude/projects` alone holds 6.1 GB of transcripts; the settings, skills and plugins next to it are a few
megabytes.

## Goals

1. Old sessions of the assistants Fresher knows are offered, one finding per project folder of the assistant, with the
   session count, the size and the last session's date.
2. Everything the user wrote or configured is never offered: settings, memory, skills, plugins, commands, agents,
   instructions files, credentials.
3. A session of the last days, and every session while the assistant runs, is left out with its reason.

## Non-goals

- Reading a transcript's content: the module looks at names, sizes and times only (privacy, goal section 7).
- The scratch projects an assistant creates: they are projects, already covered by `stale-projects` and Largest →
  Folders.
- An assistant's own cleanup setting (a retention period) changed by Fresher: Fresher never writes another app's
  settings; the category's description names the setting where the tool has one.

## Design

- A new module `ai-assistants` (group Development), with a table `assistants.toml`, one row per assistant: its home
  folder, the session places under it, the places never offered, the process that means "running". A place not in
  the row is not claimed (no "Other").
- First rows, each checked on a real install before it is pinned in fixtures:
  - **Claude Code** (`~/.claude/`): `projects/<project>/<session>.jsonl` and its `<session>/` folder of the session's
    tool results; `file-history/`, `shell-snapshots/`, `paste-cache/`, `debug/`, `todos/`. Never: `settings.json`,
    `projects/<project>/memory/`, `skills/`, `plugins/`, `agents/`, `commands/`, `CLAUDE.md`, `history.jsonl`.
  - **Codex** (`~/.codex/`): `sessions/YYYY/MM/DD/*.jsonl`, `log/`. Never: `config.toml`, `auth.json`,
    `AGENTS.md`, `prompts/`. Checked on a Mac that has it; if none can be checked, the row waits (deferred).
- Categories by kind: **old sessions** (transcripts and their folders) — "Look before removing", Medium, since some
  users keep them as a record of their work and a resumed session needs its transcript; **session leftovers** (file
  snapshots, shell snapshots, paste cache, debug logs) — Safe.
- Age: a session file's own time (it is appended to while used); the threshold is the stale projects' days setting
  (default 30 days for sessions, one setting `ai-assistants.days`). A session newer than that is a left-out.
- Running: the assistant's process is open → the whole module is left out with "Close {assistant} first", as Xcode's
  data is while Xcode runs.
- Case file `fixtures/sandboxes/ai-assistants.toml`, the sandbox walk, the catalogue entry in `docs/categories/`.

## Plans (after approval)

| #   | Plan                 | What                                                                       |
| --- | -------------------- | -------------------------------------------------------------------------- |
| 01  | The layouts, checked | each assistant's folders read on a real install; the table and fixtures    |
| 02  | The module           | the table, the categories, the age and running rules; unit and fixture tests |
| 03  | The screen and docs  | texts, the module's page, e2e, the catalogue, test cases, the walk         |

## Ideas this touches

[AI coding assistants' data](../../ideas/ai-coding-assistants-data.md) (becomes this plan),
[many small places](../../ideas/many-small-places.md).

## Decisions

None yet.

## Agent's calls (to check)

1. **Old transcripts are Medium, "Look before removing"**, never ticked by the tile's All above Safe; the leftovers
   are Safe.
2. **One finding per project folder of the assistant**, not per session: hundreds of sessions would be noise; the
   details list the sessions.
3. **Sessions' age has its own setting, default 30 days**, not the projects' year.
4. **Claude Code and Codex first**; other assistants come as rows when someone can check them.
5. **`history.jsonl` is never offered**: it is the prompt history the tool uses for recall, small, and the user's own
   words.

## Conclusions

Not written yet.
