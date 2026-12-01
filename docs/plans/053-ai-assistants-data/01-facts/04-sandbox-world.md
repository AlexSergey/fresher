# 053/01/04 — The sandbox's processes and the dashed path

**Status:** 🔨 in progress · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** testing, sandbox, app/tauri

`[[case.process]]` in a case file and `[[process]]` in `world.toml` (`name`, `pid`, `folder`, `other-user`);
`World::running_apps()` answers them through `FakeRunningApps::with_processes`, never the Mac's; `EXPECTED.md` names
them. The token `{dashed:<path>}` in a tree description's path, replaced when the tree is laid out (design 8), in
`crates/testing/src/tree_description.rs`, so fixture homes and case files share it. Docs in the same change:
`docs/testing.md`, "Sandboxes" (the keys) and "Fixture homes" (the token).

Tests first, negative first: a process without a name is refused; a token with an empty or absolute path, or one that
leaves the root (`..`), is refused; positive: a world without processes answers an empty list (it states that none
runs, unlike a test's fake, which answers an error until it states some); stated processes read back with their folders made absolute, an absent folder
answers `Unknown`, `other-user` answers `OtherUser`; the token lays out the expected name under a temporary root.
Checks: `cargo nextest run -p fresher-testing -p fresher-sandbox -p fresher-app`, `npm run sandbox:test`, clippy,
fmt.
