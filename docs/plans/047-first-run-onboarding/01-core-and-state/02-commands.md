# 047/01/02 — The commands

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** app/tauri, app/ui

The three thin commands the first-run screen calls, and their typed functions in the one IPC module. The design:
[`../00-design.md`](../00-design.md), section 2; agent's call 5.

## Read first

01/01's commit; `app/tauri/src/commands.rs` (`get_agreement`, `accept_agreement` 82-92, `get_access_status`,
`refresh_access` 110-121, their tests); `app/tauri/src/lib.rs` (the handler list, ~100-110); `app/tauri/build.rs` (`COMMANDS`); `app/tauri/capabilities/default.json`;
`app/tauri/src/dev_runs/commands.rs` (`READS`, `ACTIONS`); `app/tauri/src/testing.rs` (`with_walk`, 192-205); how the bindings are
generated (`ts-rs`, `bindings.generated.ts`, never edited by hand); `app/tauri/tests/config.rs`; `app/ui/src/ipc/index.ts` (the command table 60-95
and the functions 229-244); `crates/engine/src/engine.rs` (`refresh_access` against `check_access_again`).

## Files

- `app/tauri/src/commands.rs`:
  - `get_onboarding(engine) -> Result<OnboardingView, Refusal>` — "Whether the first-run screen is due: from the
    settings and the access the engine holds; reads nothing."
  - `answer_onboarding(engine) -> Result<(), Refusal>` — "The user answered the first-run screen (Skip for now,
    Continue, or Open System Settings)."
  - `probe_system_access(engine) -> AccessStatus` — "The first-run screen's Check again: probes the system's
    permissions only, as the window's focus does; runs no tool." (`engine.refresh_access()`, then
    `engine.access_status()`.)
  All three are `#[tauri::command(async)]`, as every command in the file: a sync command runs on the main thread and
  the probe opens a file.
- `app/tauri/src/lib.rs` — the three in the handler list.
- `app/tauri/build.rs` — the three in `COMMANDS`, in the handler's order; `app/tauri/capabilities/default.json` —
  `allow-get-onboarding`, `allow-answer-onboarding`, `allow-probe-system-access`; `app/tauri/src/dev_runs/commands.rs`
  — `get_onboarding` in `READS` (21 to 22), `answer_onboarding` and `probe_system_access` in `ACTIONS` (25 to 27), as
  `refresh_access` is. `tests/config.rs::every_command_in_the_handler_is_in_the_app_manifest_and_the_capability` and
  the dev-runs classification test enforce them.
- `app/tauri/src/testing.rs` — a Shell builder that keeps the `Arc<FakeCommandRunner>` (its `calls()`), and one whose
  data folder holds a newer-version settings file before the engine is built: `with_walk` builds the runner
  privately and always loads a fresh file, so the two tests below cannot be written without them.
- `app/tauri/tests/bindings.rs` — `OnboardingView` in the listed types; `app/ui/src/ipc/bindings.generated.ts`
  rewritten by `UPDATE_BINDINGS=1` (`OnboardingView`, `SettingGroup` with `first-run`), its diff reviewed.
- `app/ui/src/ipc/index.ts` — `getOnboarding`, `answerOnboarding`, `probeSystemAccess` in the table and as functions,
  each with its one-line comment.
- No mock defaults: nothing calls `get_onboarding` before 02/02, and both mocks (`app/ui/src/ipc/mock.ts` for unit
  tests, `app/ui/e2e/core-mock.ts`) reject an unanswered command, which 02/02 maps to `hidden`. The e2e default comes
  with 02/04's script; a unit test that wants the screen answers `getOnboarding` itself (an unused sample export is a
  knip finding).

## Interfaces produced

- `getOnboarding(): Promise<OnboardingView>`, `answerOnboarding(): Promise<void>`,
  `probeSystemAccess(): Promise<AccessStatus>` for 02/02 and 02/03.

## Tests (negatives first)

- `negative`: `answer_onboarding_on_a_read_only_settings_file_is_refused` (the refusal's code
  `settings-read-only`); `probe_system_access_runs_no_tool_check` (a counting `CommandRunner` through the test
  engine: 0 runs, where `refresh_access` runs each module's check).
- `positive`: `get_onboarding_answers_due_on_a_fresh_engine`, `answer_onboarding_then_get_onboarding_is_not_due`,
  `probe_system_access_answers_the_new_status` (a fake probe changed between two calls; `access-changed` published
  once).
- UI: `ipc/index.test.ts` (if it lists the commands) gains the three names.

## Checks

- `cargo nextest run -p fresher-app`, `cargo nextest run -p fresher-app --test bindings`
- `npm run lint:ts`
- `npx vitest run src/ipc`

Commit: `feat(app): the commands of the first-run screen`.
