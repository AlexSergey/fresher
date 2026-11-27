# 047/01 — The core and the state

**Status:** 🔨 in progress (awaiting the user's walk) · **Version:** 0.2.0 · **Date:** 2026-11-27 ·
**Modules:** core, engine, sandbox, app/tauri

The first-run answer and the engine's view of it, the three commands the screen calls, and the sandbox and demo
worlds that state it. Nothing here shows anything; plan 02 builds the screen over it. The design:
[`../00-design.md`](../00-design.md), sections 1, 2, 4 and 8; agent's calls 1 to 5, 8 and 10.

## Steps

| #   | Step                                                   | Status   | Shared files |
| --- | ------------------------------------------------------ | -------- | ------------ |
| 01  | [The first-run answer](./01-first-run-answer.md)        | ✔️ done | `crates/core/src/settings.rs`, `crates/core/src/settings/core_schema.rs`, `crates/core/src/onboarding.rs` (new), `crates/engine/src/settings.rs`, `crates/engine/src/engine.rs` |
| 02  | [The commands](./02-commands.md)                        | ✔️ done | `app/tauri/src/commands.rs`, `app/tauri/src/lib.rs`, `app/tauri/tests/bindings.rs`, `app/ui/src/ipc/index.ts`, `app/ui/src/ipc/bindings.generated.ts` (generated) |
| 03  | [The sandbox and the demos](./03-sandbox-and-demos.md)  | ✔️ done    | `crates/sandbox/src/{case,error,demo,generate,expected}.rs` |

01, then 02, then 03, one at a time (02 and 03 both regenerate the bindings or read the engine's new API).

## Conclusions

Built in three steps, each one commit, the workspace green after each; the user's walk is plan 03's.

The plan stays in progress until that walk: a plan is done when the user has looked at its result, and this plan's
result (the screen shown once, the answer kept, no screen when access is granted) shows only in the walk's FR-01,
FR-02 and FR-05 ([the deferred walk](../../../deferred/user-review-2026-11-27-onboarding.md)).

- **The answer**: `core.onboarding.answered` (a switch, default off) in the hidden group `SettingGroup::FirstRun`,
  refused by `update_setting` as unknown, kept by a reset, written only by `Engine::answer_onboarding` in one save
  (nothing saved when already answered). `Engine::onboarding()` answers `OnboardingView { due }` from memory.
- **Changed from the design**, each a ruling of the pre-flight scan:
  - `due` is `Denied` or `Unknown` without an answer, not "anything but `Granted`": `NotApplicable` (a system without
    the permission) and `NotAsked` are never asked for it.
  - One `SettingGroup::is_hidden()` (the agreement and the first run) keeps the hidden groups out of the settings
    view and out of the core dictionary's key list; the UI's settings screen needed no change.
  - `answer_onboarding` refuses with `SettingsReadOnly` unless the file is `Loaded` (a broken file too, as
    `accept_agreement`), where the design said "as a reset does": a broken file the user may still want is never
    replaced by a first-run answer.
  - The three commands are async (`#[tauri::command(async)]`, the probe opens a file); the build's command list, the
    capability and the development run's classification list them (`get_onboarding` a read, the other two actions).
  - No mock default in 01/02: the UI's mocks reject an unanswered command until plan 02 answers it.
- **The sandbox**: a case's `[settings]` naming the key is refused (`CaseError::FirstRunSetting`); a demo world states
  `onboarding = "shown" | "answered"`, default `answered`, and the generator writes the answer for it; the sandbox
  harness fails a case file whose engine is not due; `EXPECTED.md`'s header says a fresh sandbox opens on the
  first-run screen (one sentence for every sandbox, as the agreement's, though a sandbox of only an answered demo
  opens on Scan).
- **Known edges**: 0.1.0's users without Full Disk Access see the screen once in 0.2.0 (call 3); `answer_onboarding`
  is allowed while a scan or a cleanup runs (no gate by design, no test of it); one answered demo answers a shared
  sandbox of `all` (untested, as the acceptance).
