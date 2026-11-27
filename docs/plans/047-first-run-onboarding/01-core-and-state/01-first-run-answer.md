# 047/01/01 — The first-run answer

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** core, engine

The setting that keeps the user's answer to the first-run screen, and the engine's view that says whether the screen
is due. The design: [`../00-design.md`](../00-design.md), sections 1 and 4; agent's calls 1 to 4.

## Read first

`crates/core/src/settings.rs` (`SettingGroup`, 152-163); `crates/core/src/command.rs` (`SettingsView::new`, 265-284);
`crates/core/src/texts.rs` (the dictionary's key list, ~89); `crates/core/src/settings/core_schema.rs` (the agreement's
keys 73-77, `core_settings` 135-150, the group tests 191-203, 285-286); `crates/core/src/agreement.rs` (the view's
shape); `crates/engine/src/settings.rs` (`AGREEMENT`, `KEPT_BY_RESET`, `update`, `reset`, `accept_agreement`);
`crates/engine/src/engine.rs` (`agreement`, `accept_agreement` 320-338, `access_status` 386-389); every `match` on
`SettingGroup` in the workspace and in `app/ui/src` (the settings screen must not show the new group).

## Files

- `crates/core/src/settings/core_schema.rs` — `pub const ONBOARDING_ANSWERED: &str = "core.onboarding.answered";` a
  switch, default `false`, group `SettingGroup::FirstRun`, effect `Now`, after the agreement's keys.
- `crates/core/src/settings.rs` — `SettingGroup::FirstRun` (`first-run`), documented as the agreement's: "never shown
  as rows, written only by `Engine::answer_onboarding`".
- `crates/core/src/onboarding.rs` (new) — `OnboardingView { due: bool }` (`Serialize`, `TS`, camelCase) with
  `OnboardingView::of(answered: bool, all_files: Access) -> Self` (`due = !answered && matches!(all_files, Access::Denied | Access::Unknown)`: `Access` also has `NotAsked` and
  `NotApplicable`, and a system without the permission is never asked);
  exported from `lib.rs`.
- `crates/engine/src/settings.rs` — `FIRST_RUN: [&str; 1] = [ONBOARDING_ANSWERED]`; `update` refuses it as unknown
  (with the agreement's keys); `KEPT_BY_RESET` gains it; `onboarding_answered(&self) -> bool`;
  `answer_onboarding(&mut self, store)`: refused with `SettingsReadOnly` unless the file is `Loaded`, otherwise one
  save, then taken; nothing saved when already answered.
- `crates/engine/src/engine.rs` — `pub fn onboarding(&self) -> Result<OnboardingView, CommandError>` (the answer and
  `access_status().access(&Capability::AllFiles)`, both from memory) and `pub fn answer_onboarding(&self) ->
  Result<(), CommandError>`; allowed during a scan or a cleanup (only the settings file changes). No event: the UI
  owns the screen's state once it has asked.
- `crates/core/src/settings.rs`, `crates/core/src/command.rs`, `crates/core/src/texts.rs` — one
  `SettingGroup::is_hidden()` (`Agreement | FirstRun`) used by `SettingsView::new` (command.rs:265-284) and by the
  core dictionary's key list (texts.rs:89), so the first-run key never reaches the settings view and the dictionary
  never demands a label or a description for it. The UI's settings screen needs no change: it never receives the key
  (`settings-groups.ts` filters by `general` and `scan` anyway).
- `app/ui/src/ipc/bindings.generated.ts` — regenerated for the new `SettingGroup` variant
  (`UPDATE_BINDINGS=1 cargo nextest run -p fresher-app --test bindings`), its diff reviewed: the bindings test
  compares byte for byte, so without it `fresher-app` is red after this step. 01/02 regenerates it again for
  `OnboardingView`.

## Interfaces produced

- `fresher_core::{ONBOARDING_ANSWERED, OnboardingView, SettingGroup::FirstRun}`; `Engine::onboarding`,
  `Engine::answer_onboarding` for 01/02 and 01/03.

## Tests (negatives first)

- core `negative`: `a_granted_mac_is_not_due`, `a_system_without_the_permission_is_not_due` (`NotApplicable`),
  `an_answered_first_run_is_not_due`, `the_settings_view_leaves_the_first_run_group_out`; `positive`:
  `a_denied_mac_without_an_answer_is_due`, `an_unknown_access_without_an_answer_is_due`,
  `the_first_run_key_is_in_the_first_run_group` (default `false`). The core test listing every key in order
  (core_schema.rs ~270-287) gains `core.onboarding.answered` after the agreement's keys.
- engine `negative`: `update_setting_of_the_first_run_answer_is_refused`,
  `answer_onboarding_on_a_broken_file_is_refused_and_saves_nothing` (and a newer file),
  `a_granted_mac_is_not_due_and_nothing_is_written`, `a_reset_keeps_the_first_run_answer`;
  `positive`: `a_fresh_store_without_access_is_due`, `answer_onboarding_saves_once_and_the_next_engine_is_not_due`
  (a second engine over the same fake store), `answering_twice_saves_once`.

## Checks

- `cargo nextest run -p fresher-core -p fresher-engine`, `cargo nextest run -p fresher-app --test bindings`
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`

Commit: `feat(engine): the first-run answer and whether the first-run screen is due`.
