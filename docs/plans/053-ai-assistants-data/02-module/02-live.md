# 053/02/02 — What runs now

**Status:** 🔨 in progress · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** modules

`src/live.rs`: `Live::{Known { sessions, folders }, CannotTell}` from the process table, the running sessions' files
and each assistant process's working folder, the five rows of design 3; `src/registry.rs`: a running session's file
read as a struct of `sessionId` and `cwd` only. Pure functions on plain values. Tests first, negative first: a table
error, an unread `sessions` place, a file of a running pid that is not JSON, lacks `sessionId`, has a relative
`cwd` or is not text, and an assistant process with an unknown folder each give `CannotTell`; a file of a pid that
is not running is ignored; another user's assistant is ignored; a `name` field is never part of the struct;
positive: a running session's id and folder, an assistant process's folder, both together.
Checks: `cargo nextest run -p fresher-module-ai-assistants`, clippy, fmt.
