# 053/03/01 — The case files

**Status:** 🔨 in progress · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** sandbox, fixtures

`fixtures/sandboxes/ai-assistants.toml` (negatives first: settings, memory, skills, plugins, `history.jsonl`,
`paste-cache`, `shell-snapshots`, a running session's file, a non-UUID transcript, a recent session; then an old
session of a found project with its folder, snapshots and environment folder, and one of a project not found),
`ai-assistants-working.toml` (an assistant process working in one project, a running session's file of another
project's session: both left out, a third project's old session offered) and `ai-assistants-cannot-tell.toml` (an
assistant process whose folder cannot be read: every session left out `cannot-tell`), with their golden reports.
Checks: `npm run sandbox:test`, `npm run sandbox -- ai-assistants --into "$TMPDIR/053"`, `taplo fmt`.
