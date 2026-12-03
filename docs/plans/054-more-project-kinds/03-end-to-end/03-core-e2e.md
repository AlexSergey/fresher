# 054/03/03 — The core e2e

**Status:** 🔨 built, closes after the user's walk · **Version:** 0.3.0 · **Date:** 2026-12-03 · **Modules:** e2e, testing

`fixtures/homes/stale-projects-flow.toml` gains, in a stale project, a `.pytest_cache` and a tagged `tools/.cache`;
`crates/e2e/tests/stale_projects.rs`: negative `an_unsigned_tag_in_a_stale_project_is_never_offered`, positive
`a_stale_projects_tool_cache_and_tagged_folder_go_to_the_trash_at_safe_and_come_back`; the golden
`fixtures/golden/stale-projects-flow.json` regenerated and reviewed. Checks: `cargo nextest run -p fresher-e2e
--test stale_projects`.

## As built

Commit `ea3d4921`.

- As designed: one negative and one positive test in `crates/e2e/tests/stale_projects.rs`.
