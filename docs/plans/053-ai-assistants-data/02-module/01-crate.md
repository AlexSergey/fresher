# 053/02/01 — The crate, the table and the texts

**Status:** 🔨 in progress · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** modules

`modules/ai-assistants/`: `Cargo.toml` (workspace fields, `[lints] workspace = true`, `fresher-core`, `serde`,
`serde_json`, `toml`, `thiserror`; `fresher-testing` for tests), `assistants.toml` (the Claude Code row, design 1),
`locales/en.json` (the category's six texts naming `cleanupPeriodDays`, the switch, the setting, the title, the two
reasons, the six left-out reasons), `src/lib.rs` (descriptor: group Development, the category at High with icon
`log`, the `DaySetting` `older-than-days` 7..3650 default 14, problems and kept reasons), `src/table.rs` (the table
read and checked), `src/session_id.rs` (the UUID shape), `src/gathered.rs` (the matches by session id: transcript,
folder, snapshots, environment; the running sessions' files). Tests first, negative first: a table row with an unknown
key, an empty `processes` or a path with `..` is refused; names that are not a UUID (`memory`, `notes.jsonl`,
upper-case hex, 35 characters) are not sessions; positive: the shipped table reads, the interests are four in order,
a session gathers its parts. Checks: `cargo nextest run -p fresher-module-ai-assistants`, clippy, fmt,
`npm run check:texts`.
