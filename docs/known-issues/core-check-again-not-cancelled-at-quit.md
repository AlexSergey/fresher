# Quitting during Check again waits for the runtime's CLI

**Status:** open · **Updated:** 2026-12-09

## Symptom

The user presses Check again on a Docker runtime's card on Suggestions and quits Fresher while the runtime's CLI has
not answered yet (a runtime that hangs, a socket that never replies). The quit is not quick: the CLI call is not
stopped, and it runs until the CLI answers or the command runner kills it after its timeout, 60 s
(`COMMAND_TIMEOUT`, `crates/system/src/process.rs`; the `docker` module has no timeout of its own and runs its CLI,
and the signature check before it, through that runner).

## Cause

`Engine::shutdown`, which the app calls on its way out, cancels and waits for the engine's one operation (a scan or a
cleanup). Check again is not such an operation: `Engine::check_insights` (`crates/engine/src/recheck.rs`) runs on the
command's own thread with a `CancelToken` it makes for itself, which nothing else can reach, so the quit cannot
cancel the module's CLI call.

## What was tried

Nothing beyond the runner's timeout, which bounds the wait. Nothing is removed by Check again and nothing is written,
so there is no data at risk: the cost is a slow quit in a rare case.

## Options left

- Keep the token of a running Check again in the engine's shared state and cancel it in `shutdown`, as the operation's
  is.
- Run Check again as an engine operation of its own, so `shutdown` cancels and waits for it like a scan.
