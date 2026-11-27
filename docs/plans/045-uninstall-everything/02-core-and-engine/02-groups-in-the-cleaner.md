# 045/02/02 — The user's groups in the cleaner

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** core, system, cleaner, testing,
app/tauri

Check 8 reads the parent's flags and the user's groups through the rule of 02/01, so the rehearsal of an uninstall
agrees with the row. Fixes cause 2. The design: [`../00-design.md`](../00-design.md), sections 1 and 2; agent's
calls 3 and 4.

## Read first

02/01's commit; `crates/cleaner/src/{lib.rs,guard/mod.rs,guard/facts.rs,test_support.rs}` (`GuardContext`, `user`);
`crates/system/src/bundle_facts/{mod.rs,groups.rs}` (the groups' run state); `crates/core/src/ports.rs`;
`app/tauri/src/compose.rs:276,415` and `app/tauri/src/sandbox.rs:305-397`.

## Files

- `crates/cleaner/src/guard/facts.rs` — first, the red test (below) against a new private seam `fn facts_of(item:
  StatAccess, kind: EntryKind, parent: StatAccess, user: u32, groups: &[u32]) -> EntryFacts` written as today's rule
  (owner or others' bit, no parent flag); run it red, keep the output. Then `facts_of` calls
  `fresher_core::entry_facts`; `check` takes `groups: &[u32]`; its constants and `writable` go; the module's doc says
  the group's bit counts for a member and the parent's locks are read.
- `crates/core/src/ports.rs` — `pub trait UserGroups: Send + Sync { fn groups(&self, cancel: &CancelToken) ->
  Vec<u32>; fn start_run(&self) {} }`, documented "empty: no group counts"; `start_run` is provided and does nothing.
- `crates/system/src/bundle_facts/groups.rs` — `pub struct IdGroups` over an `Option<Arc<dyn CommandRunner>>`: kept
  once read, a failure kept until `start_run`, a cancelled read not kept; `IdGroups::mac(runner)`, `IdGroups::none()`;
  implements `UserGroups` and overrides `start_run`. `mod.rs`: `BundleReader::mac(runner, groups: Arc<dyn UserGroups>)`, `stated()` takes
  `IdGroups::none()`; `start_run` starts the groups' run too.
- `crates/cleaner/src/lib.rs` — `CleanerPorts.groups: Arc<dyn UserGroups>`; the groups are read once per rehearsal and
  once per act into `GuardContext.groups` (not per path).
- `crates/testing/src/` — `FixedGroups(Vec<u32>)` implementing `UserGroups`; every test `CleanerPorts`
  takes `FixedGroups(vec![])` (today's behaviour).
- Every other `CleanerPorts { .. }` and `BundleReader::{mac,stated}` site, so the commit compiles workspace-wide:
  `crates/cleaner/tests/never.rs`,
  `crates/e2e/tests/{places.rs,support/home_engine.rs,cleaning/mod.rs,jetbrains_home/mod.rs,uninstall_home/mod.rs}`,
  `app/tauri/src/testing.rs`, `crates/system/src/apps.rs` (tests); `IdGroups::none()` for the stated readers.
- `app/tauri/src/compose.rs` — one `Arc<IdGroups>` over the Mac's runner for the bundle reader and the cleaner;
  `app/tauri/src/sandbox.rs` — `IdGroups::none()` for both.

## Interfaces produced

- `fresher_core::UserGroups`, `fresher_system::IdGroups`, `fresher_testing::FixedGroups`, `CleanerPorts.groups`.

## Tests (negatives first)

`crates/cleaner/src/guard/facts.rs`:
- `mod negative`: `a_parent_locked_by_the_user_refuses_the_item`, `a_parent_of_another_owner_without_the_user_s_group_refuses`,
  `no_group_read_refuses_a_group_writable_parent`.
- `mod positive`: `a_group_writable_parent_of_the_user_s_group_lets_the_item_out` (the red one: `root:admin 0775
  sunlnk`, the user 501 in `[20, 80]`, the item `501 0755` folder), `the_user_s_own_folder_still_passes` (a
  `FixtureTree` folder, through `check`, groups empty).

`crates/system/src/bundle_facts/groups.rs`:
- `mod negative`: today's parse refusals; `a_failure_is_kept_until_the_next_run`, `a_cancelled_read_is_not_kept`.
- `mod positive`: `the_groups_are_read_once`, `a_new_run_reads_them_again_after_a_failure`, `none_answers_nothing`.

`crates/system/src/bundle_facts/mod.rs`: the groups tests (`mod.rs:253-330`) move to `groups.rs` or keep passing
through `IdGroups`.

## Checks

- The red run of `a_group_writable_parent_of_the_user_s_group_lets_the_item_out` recorded before the fix.
- `cargo nextest run -p fresher-core -p fresher-system -p fresher-cleaner -p fresher-engine -p fresher-app`,
  `cargo nextest run -p fresher-e2e`, `npm run sandbox:test`
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`

## Docs

None yet (04/01).

Commit: `fix(cleaner): check 8 counts the user's groups and the parent's locks`.
