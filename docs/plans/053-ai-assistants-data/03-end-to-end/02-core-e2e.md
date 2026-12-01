# 053/03/02 — The core e2e

**Status:** 🔨 in progress · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** e2e, fixtures

`crates/e2e/tests/ai_assistants.rs` with `crates/e2e/tests/ai_assistants_home/` (model: `logs.rs`): the engine, the
real scanner, the module and the real cleaner on a sandbox home. Negatives first: `a_transcript_written_after_the_scan_is_skipped_changed`,
`a_session_folder_written_after_the_scan_moves_no_part`, `a_session_of_a_project_an_assistant_works_in_is_never_offered`,
`nothing_of_the_assistant_is_offered_when_its_folder_cannot_be_read`, `the_never_offered_places_stay_after_a_cleanup`;
positive: `an_old_session_goes_to_the_trash_with_its_folder_snapshots_and_environment` and is put back whole,
`the_day_setting_moves_the_threshold`. Checks: `cargo nextest run -p fresher-e2e --test ai_assistants`, clippy.
