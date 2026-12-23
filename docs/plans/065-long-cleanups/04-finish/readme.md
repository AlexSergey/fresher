# 065/04 — Finish

**Status:** 🔨 in progress · **Version:** 0.5.0 · **Date:** 2026-12-23 · **Modules:** e2e, app/ui, docs

| #  | Step                                          | Status  | Modules     |
| -- | --------------------------------------------- | ------- | ----------- |
| 01 | [The end-to-end tests](./01-e2e.md)           | ✔️ done | e2e, app/ui |
| 02 | [The docs and the walk's cases](./02-docs.md) | ✔️ done | docs        |

The user's walk follows, below.

## Conclusions

Built; the plan is not done until the user has seen the result (the walk below).

- The stop falls at an exact entry with no timing in the end-to-end tests: a Trash waits after a known move. The
  uninstall after a stop is tested with an emptying to the Trash, not a permanent delete, which has no point to stop
  at without a race; `never.rs` covers that stop.
- 18 pictures are new and 8 changed.
- The Playwright suite: 1210 passed, 22 failed, neither cause from this plan as far as it was checked.
  - 21 WebKit tests where Tab must reach a button: this Mac has full keyboard access off. The 17 of `keyboard.spec.ts`
    fail the same on the merge base; for the other 4 the cause is read from their errors. **Not verified because of
    it:** `keyboard/CleanupProgress/focus-webkit`, which may have changed.
  - `settings-ai-assistants-chromium`: 72 pixels differ, the same on the merge base. Its baseline was left.
- `npm run pre-push` runs no Playwright; [`../../../testing.md`](../../../testing.md) says so now.
- The final measure of the delete's time is taken and within the bar ([02](../02-cleaner/readme.md#conclusions)).

### The walk

1. `rm -rf sandbox/trial && npm run sandbox -- trial`, then [SC-13 to SC-15](../../../test-cases/sandbox-cleanup.md),
   and SC-10 and SC-11 again.
2. ~~The `keyboard`, `layout`, `flows` and `primitives` specs in WebKit.~~ Done on 2026-12-23: the suite turns full
   keyboard access on for its own WebKit, and all 278 passed, their screenshots compared.
3. The agent's calls 1 to 16 of [`../00-design.md`](../00-design.md), to confirm or overrule.
