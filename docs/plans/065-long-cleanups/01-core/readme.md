# 065/01 — The contracts and the journal

**Status:** 🔨 in progress · **Version:** 0.5.0 · **Date:** 2026-12-23 · **Modules:** core, store, testing, diagnostics,
app/tauri, app/ui

| #   | Step                                                          | Status      | Modules                                           |
| --- | ------------------------------------------------------------- | ----------- | ------------------------------------------------- |
| 01  | [The outcomes and journal version 3](./01-outcomes.md)        | ✔️ done     | core, store, diagnostics, app/tauri, app/ui       |
| 02  | [The progress of the item in hand](./02-progress-contract.md) | ✔️ done     | core, cleaner, testing, engine, app/tauri, app/ui |

02 after 01. Neither changes what the app does yet: nothing makes the new outcomes and nothing sends the event.

## Conclusions

Built; the plan is not done until the user has seen the result ([the walk](../04-finish/readme.md#the-walk)).

- Four releases, 0.1.0 to 0.4.0, wrote journal version 2. A version 2 journal made by the version 2 code is a fixture
  (`fixtures/journal/v2.jsonl`): it reads equal to what it was written from, and the first write keeps it byte for byte
  as the previous generation. That rename drops an older previous generation, which exists only when the history had
  passed 4 MiB: its cleanups leave History. The changelog says so.
- Golden files changed only in the version number and the new `partly` count.
