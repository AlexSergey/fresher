# More of the AI assistants' places

**Agreed:** 2026-12-01, by the agent in the user's autonomous run (plan 053; to check) · **Due at:** after plan 053's
run on the developer's Mac, each part when a real install can be checked

## What is postponed

Plan [053](../plans/053-ai-assistants-data/readme.md) offers Claude Code's old sessions with their own folders, file
snapshots and environment folders. The rest waits:

| Part | Why not in plan 053 | What doing it needs |
| ---- | ------------------- | ------------------- |
| Codex (`~/.codex/`: sessions by date, logs) | no Mac with Codex could be checked | a row of `assistants.toml` read on a real install: the session files' names, what a running session leaves, the process's short name |
| Other terminal assistants | none checked | a row each, the same way |
| Keyed folders whose transcript is gone (`file-history/<id>`, `session-env/<id>`) | 0 of 111 and 5 of 283 on the checked Mac (Claude Code trims them); "gone" needs every project folder read in full | a complete read of `projects/` (`cx.place_seen` for each project folder) and a Safe category |
| `shell-snapshots/` | each running session keeps one, with no session id to tell whose | a key between a snapshot and its session, or leaving them out whenever an assistant runs |
| `debug/`, `todos/` | not on the checked install (Claude Code 2.1.333) | a version that has them, checked |
| `~/Library/Caches/claude-cli-nodejs/<project>/` (logs of the tool's servers, 2 MB on the Mac) | small; not checked what writes it | a look at what reads it again, then a row |
| A relocated home (`CLAUDE_CONFIG_DIR`) | the module knows `~/.claude` only | reading the setting without running the tool |
| A project name with `-`, `.`, `_` or spaces when the walk found no project there | the folder's name loses them; the module tries `/` only | listing the folders on the way, beyond the walk's tree |

`paste-cache/` and `history.jsonl` are not postponed: they are the user's own words and are never offered.
