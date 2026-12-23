# 065/04/02 — The docs and the walk's cases

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-23 · **Modules:** docs

## What

- `docs/test-cases/sandbox-cleanup.md`, with their rows in `docs/test-cases/README.md`:
  - **SC-13** A long permanent delete is counted: one "Sample app cache" of 200,000 empty files and one file of 10 MB
    (made by a command as in SC-10; about 36 seconds at 0.18 ms a file). After 5 seconds the line counts up; nothing
    else moves.
  - **SC-14** Stop in its middle: it stops at once; the result names the count; the folder is there with the rest;
    History says "Stopped part way"; selected again it is left out; after Scan again its size is the true one and it can
    go.
  - **SC-15** The same folder to the Trash: one move, no line, or "macOS is moving this item" when it takes long.
  - SC-10 and SC-11: "after the item in hand" is no longer true for a permanent delete.
- `docs/testing.md`: the new flows and the stop property of `never.rs`. `docs/known-issues/app-quit-during-cleanup.md`:
  the quoted text, if it is still quoted as today's.
- `docs/changelog.md`, Unreleased, for the people who use the app: a long cleanup says what it is doing; Stop stops a
  permanent delete between two files; a stopped cleanup no longer says more than it did; going back to an older version
  makes its history read-only. It does not claim to fix slow cleanups.
- `docs/deferred/walks-before-0.5.0.md` and its row in `docs/deferred/README.md`: the walk of 065, if it is merged
  before the walk.
- This plan: the conclusions of each part (what was measured, found and decided), the statuses, `docs/plans/README.md`.
- Read `docs/architecture/removal.md`, `docs/architecture/README.md` and `docs/restrictions/deletion-safety.md` once
  against the code as built.

## Checks

- Each command of SC-13 is run once and makes the files it says. `npx prettier --check` on the touched files,
  `npm run check:readme`, `npm run check:typos`.
