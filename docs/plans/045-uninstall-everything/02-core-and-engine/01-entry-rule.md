# 045/02/01 — One rule for an entry's facts

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** core, system

The pure `entry_facts` over `StatAccess` in the core, with the parent's lock set that leaves `SF_NOUNLINK` out; the
bundle facts use it. Fixes cause 1. The design: [`../00-design.md`](../00-design.md), section 1; agent's calls 1
and 2.

## Read first

01/01's commit; `crates/system/src/bundle_facts/{entry.rs,mod.rs}`; `crates/core/src/removability.rs` (`EntryFacts`,
`Removability::of`); `crates/core/src/interest.rs` (`EntryKind`); `crates/testing/src/facts_lens.rs` (the sandbox's
`no-unlink` flag, which states the **entry's** flag and keeps its meaning).

## Files

- `crates/core/src/stat_access.rs` (new) — `StatAccess { uid, gid, mode, flags }`, the flag constants named after
  `<sys/stat.h>` (`UF_IMMUTABLE`, `UF_APPEND`, `SF_IMMUTABLE`, `SF_APPEND`, `SF_RESTRICTED`, `SF_NOUNLINK`), the private
  sets `PARENT_LOCKS` (no `SF_NOUNLINK`), `USER_LOCKS`, `SYSTEM_LOCKS`, `StatAccess::writable_by(self, user, groups)`,
  and `pub fn entry_facts(entry, kind: EntryKind, parent, user, groups) -> EntryFacts`, documented with the design's
  rule word for word. `lib.rs` exports `StatAccess` and `entry_facts`.
- `crates/system/src/bundle_facts/entry.rs` — its `Access` and constants go; `Access::of(&Metadata)` becomes a
  `fn stat_access(metadata: &Metadata) -> StatAccess`; `entry_facts` is the core's with `EntryKind::Folder`. Its tests
  move to the core where they test the rule, and keep only `the_access_is_read_from_the_entry_itself` here.
  `a_bundle_in_a_locked_folder_is_not_removable` goes, replaced by the core's `a_parent_with_each_lock_lets_no_entry_out` and
  `a_parent_with_the_no_unlink_flag_lets_an_entry_out`; 01/01's test moves to the core without its `ignore`.

## Interfaces produced

- `fresher_core::{StatAccess, entry_facts}`: 02/02 calls them from check 8.

## Tests (negatives first)

`crates/core/src/stat_access.rs`:
- `mod negative`: `a_parent_with_each_lock_lets_no_entry_out` (one assertion per flag of `PARENT_LOCKS`),
  `an_entry_with_the_no_unlink_flag_is_protected`, `a_group_the_user_is_not_in_does_not_count`,
  `the_owner_s_bit_counts_for_the_owner_even_in_the_group` (a parent `501:80 0575`: the owner's bit is read, not the
  group's), `a_folder_without_its_own_write_bit_is_not_writable`, `no_group_means_only_the_others_bit`.
- `mod positive`: `a_parent_with_the_no_unlink_flag_lets_an_entry_out`,
  `the_user_s_bundle_in_the_apps_folder_as_macos_makes_it_is_removable` (moved from 01/01: `root:admin 0775 sunlnk`,
  `[20, 80]`), `a_file_needs_no_write_bit_of_its_own`, `the_group_s_bit_counts_for_a_member`.

`crates/system/src/bundle_facts/entry.rs`: `the_access_is_read_from_the_entry_itself` passes with `stat_access` in place of `Access::of`.

## Checks

- `cargo nextest run -p fresher-core -p fresher-system -p fresher-engine`; `npm run sandbox:test` (the uninstall cases
  pass unchanged: the sandbox's apps folder carries no flag)
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`

## Docs

None yet (04/01: deletion safety's check 8 and the bundle facts).

Commit: `fix(system): the apps folder's no-unlink flag does not lock its apps`.
