# 047/01/03 — The sandbox and the demos

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** sandbox

A fresh sandbox opens as a first run, a case cannot state the answer, and a demo world says whether it shows the
screen, so plan 038's recordings stay as they are. The design: [`../00-design.md`](../00-design.md), section 8;
agent's call 10.

## Read first

01/01's commit; `crates/sandbox/src/case.rs` (`[settings]`, the agreement's refusal at 495-496 and its test ~1265);
`crates/sandbox/src/demo.rs` (`DemoAgreement`, `RawDemo`); `crates/sandbox/src/generate.rs` (`demo_acceptance`
~112-127 and `write_settings`: how a demo's `agreement = "accepted"` is written into the fresh data folder before the
app starts); `crates/sandbox/src/expected.rs` (the `AGREEMENT` sentence and its tests ~18-20, 983-1015);
`docs/testing.md`, "Sandboxes" and the demo header.

## Files

- `crates/sandbox/src/generate.rs` (test) — `a_demo_world_without_agreement_writes_no_acceptance` (409-417) asserted no
  settings file for a demo; with `onboarding` defaulting to `answered` the file now exists, so the test is rewritten:
  it asserts the file holds no agreement key and holds `core.onboarding.answered = true`.
  `a_case_file_without_settings_writes_no_settings_file` (~655) stays.

- `crates/sandbox/src/case.rs`, `crates/sandbox/src/error.rs` — a `[settings]` naming `core.onboarding.answered` is
  refused when parsed, as `CaseError::AgreementSetting` refuses the agreement's keys (a sibling
  `CaseError::FirstRunSetting`): a case states the world, not the user's answers.
- `crates/sandbox/src/demo.rs` — `DemoOnboarding { Shown, #[default] Answered }` (`onboarding = "shown" |
  "answered"`) in `RawDemo`/`Demo`, with its accessor.
- `crates/sandbox/src/generate.rs` — beside `demo_acceptance`, `demo_onboarding`: a demo world with `Answered`
  starts with `core.onboarding.answered = true` in its settings file; `Shown`, and every case file, write nothing.
- `crates/sandbox/src/expected.rs` — the header's sentence after the agreement's: "A fresh sandbox opens on the
  first-run screen: Skip for now goes on to Scan."; every generated `EXPECTED.md` changes by that sentence only.
- `fixtures/demos/*.toml` — unchanged (the default is `answered`).

## Interfaces produced

- `Demo::onboarding()`; the sandbox's EXPECTED header that 03/01's test cases quote.

## Tests (negatives first)

- `negative`: `a_setting_of_the_first_run_answer_is_refused`; `a_demo_onboarding_of_another_value_is_refused`.
- `positive`: `a_demo_without_onboarding_is_answered`, `a_demo_states_onboarding_shown`,
  `the_header_says_a_fresh_sandbox_opens_on_the_first_run_screen`; `a_demo_answered_writes_the_first_run_answer`,
  `a_case_file_writes_no_first_run_answer`; in `app/tauri/tests/sandboxes.rs` (or its harness), a fresh sandbox's
  engine is due (its access stated or `Unknown`).

## Checks

- `cargo nextest run -p fresher-sandbox`, `npm run sandbox:test`
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`
- `npm run sandbox -- trial`, to read the generated header

Commit: `feat(sandbox): a fresh sandbox opens as a first run; a demo states it`.
