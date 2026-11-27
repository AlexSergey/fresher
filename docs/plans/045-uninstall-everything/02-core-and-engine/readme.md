# 045/02 — The core and the engine

**Status:** ✅ approved · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** core, system, cleaner, scanner,
engine, testing, sandbox, e2e, app/tauri, app/ui (bindings only)

Everything the UI will render, built and tested below it: the shared rule of an entry's facts (cause 1), the user's
groups in the cleaner (cause 2), the refused part named, the copy macOS opens, twins on the row, on the page and in
the uninstall, the small Library files as nodes, the places proved by the id or the bundle path, and the sandbox's
cases. The design: [`../00-design.md`](../00-design.md), sections 1 to 8 and 10; agent's calls 1 to 9 and 11 to 13.

## Steps

| #   | Step                                                            | Status   | Shared files |
| --- | --------------------------------------------------------------- | -------- | ------------ |
| 01  | [One rule for an entry's facts](./01-entry-rule.md)             | ✔️ done | `crates/core/src/{stat_access.rs,lib.rs}`, `crates/system/src/bundle_facts/entry.rs` |
| 02  | [The user's groups in the cleaner](./02-groups-in-the-cleaner.md) | ✔️ done | `crates/core/src/ports.rs`, `crates/system/src/bundle_facts/`, `crates/cleaner/src/{lib.rs,guard/}`, `crates/testing/src/`, `app/tauri/src/{compose,sandbox}.rs` |
| 03  | [The refused part is named](./03-refused-part.md)               | ✔️ done | `crates/core/src/cleanup/plan.rs`, `crates/cleaner/src/guard/mod.rs`, `crates/core/locales/en.json`, `bindings.generated.ts` |
| 04  | [The copy macOS opens](./04-carrier.md)                         | ✔️ done | `crates/core/src/system/{version.rs,apps.rs,mod.rs}` |
| 05  | [Twins on the row](./05-twins-on-the-row.md)                    | ✔️ done | `crates/core/src/apps/{kinds,view}.rs`, `crates/engine/src/apps/{footprint,list}.rs`, `crates/engine/src/storage/attribution.rs`, `crates/core/locales/en.json` |
| 06  | [Twins on the page and in the uninstall](./06-twins-uninstall.md) | ✔️ done | `crates/core/src/apps/{kinds,view}.rs`, `crates/engine/src/apps/{page,uninstall,footprint}.rs`, `crates/core/locales/en.json`, `bindings.generated.ts` |
| 07  | [Small Library files become nodes](./07-small-library-files.md) | ✔️ done | `crates/engine/src/{places.rs,session.rs}`, `crates/engine/src/apps/`, `fixtures/golden/` |
| 08  | [More places](./08-more-places.md)                              | ✔️ done | `crates/engine/src/apps/{places,footprint}.rs`, `crates/system/src/`, `crates/core/src/system/`, `crates/engine/src/session.rs` |
| 09  | [The sandbox's cases and the Rust e2e](./09-sandbox-and-e2e.md) | ✔️ done | `fixtures/sandboxes/uninstall.toml`, `crates/sandbox/src/{uninstall,expected}.rs`, `crates/e2e/tests/{uninstall.rs,uninstall_home/}` |

01, 02, 03, 04, 05, 06, 07, 08, 09, one at a time (02 needs 01; 05 needs 04; 06 needs 05; 08 needs 07; 09 needs
every other).

## Conclusions

- **Built as designed**: one pure `entry_facts` in the core (`StatAccess`, the flag constants once) for the bundle
  facts and check 8; `UserGroups` with `IdGroups` shared by the bundle reader and the cleaner, `FixedGroups` in tests,
  `IdGroups::none()` in sandbox mode; `LeftOut.part`; `compare_versions` and the carrier; `KeptReason::SharedWithCopy`,
  `FootprintKind::OtherCopy`, the older copy's line and "Remove this copy"; the Apps view's file interests; the
  `ByHost`, application scripts and launch-agent places; the sandbox's cases and the Rust e2e.
- **The red runs**: 01/01's `the_user_s_bundle_in_the_apps_folder_as_macos_makes_it_is_removable` failed with
  `parent_writable` false (the parent's `sunlnk`) and `an_older_copy_s_row_counts_its_bundle_only` with the older row
  at 4 MiB for 2 MiB (the shared parts counted); 02/02's `a_group_writable_parent_of_the_user_s_group_lets_the_item_out`
  failed under the old owner-or-others rule. Each went green in its fixing step.
- **Changed from the design, and why**:
  - `carrier` returns `Option<usize>` (an empty list has no carrier).
  - `UserGroups` gains a provided `start_run`, which `IdGroups` overrides, so a failed read is retried at the next run
    of the bundle facts while `BundleReader` holds an `Arc<dyn UserGroups>`. The cleaner never starts a run: a failed
    read is retried at the next Apps listing (fail closed meanwhile).
  - The refused part crosses the cleaner's port as `Rehearsal::SkippedPart { reason, part }`, beside `Skipped` for a
    single item; the UI's line is `ui.confirm.refused-part` (a `left-out` key would have failed the texts check).
  - `FootprintCx` holds a per-id twins value (each twin id's carrier, and whether its other copies are offered now),
    built once per listing, since one listing has many ids.
  - The storage map's `ids` is unchanged; `AppPlaces::of` re-points a twin id to the carrier among the copies in or one
    level below an apps folder. Only attribution reads it; no removal depends on it.
  - The older copy's line takes the copy's version, else its build; with neither, the row keeps its last-use summary.
  - The other copies travel in the pending plan (`Purpose::Uninstall.copies`), read by `judge_again` and the App
    Management guard. A prepare whose other copy is not on disk as listed or was opened during the prepare is refused
    with that copy's reason, which reads as if it were the carrier's (fail closed).
  - A launch agent whose program is inside another copy's bundle is named from the carrier (`Naming::CopyProgram`), so
    the carrier's Everything takes it with that copy (a gap the review of 02/08 found). An agent named after the id
    whose `Program` is in another app's bundle is no longer claimed by name. The carrier's row never counts such an
    agent (`Part.of_copy`), as it never counts the copy's bundle: only that copy's row does (the final review); the
    carrier's page and its Everything still hold it.
  - The launch agents reach the system facts through a provided `InstalledApps::launch_agents(folder)` (empty by
    default), not a new `SystemPorts` member, so none of the port's construction sites changed; the sandbox reads its
    own `Library/LaunchAgents` through `StatedInstalledApps`.
  - The small files' interests are registered in `session.rs` under a new `ModuleId::apps()`, their matches dropped;
    their tests run a real walk (a session test and an e2e over a fixture tree), not the stated footprint tests.
  - The sandbox's carrier case is its own app, `com.example.Pair`; the fixture format gained `{root}` in a file's text
    and a padded size.
  - `ChoiceView` gained its sizes by kind (`parts`) and its `danger` in plan 03/02, which needed them.
- **Known edges**: a shared part kept for an earlier reason is still counted on the older copy's row
  ([known issue](../../../known-issues/app-older-copy-counts-a-part-kept-for-another-reason.md)); a link shared by
  the copies shows on the older copy's page for the same reason. The program path is compared as written (case and
  spelling), and an agent with only `ProgramArguments` is not claimed: both fail closed (the agent stays).
- **The first scan after the update is a full one**: the interest set changed, so the cache of the walk is not used
  once.
- **Left for the final review** (no user-visible effect): the engine's plan accepts `SkippedPart` for any item shape
  (fail closed); an executed item with a refused part reports its reason without its part; `places.rs` drops a
  failing interest silently (a test guards it, a comment says so);
  `uninstall_tests.rs` is about 860 lines; an e2e helper leaks a string; the fixture tree's `root()` is not the
  canonical path `{root}` writes; `InstalledApps::launch_agents`' empty default lets a wrapper forget it silently.
  The final review added a test that the pipeline reads the groups once per rehearsal and once per execution and
  hands them to `GuardContext` (`pipeline/tests/groups.rs`: the guard's builder and the pure check, since a tree's
  folder of another owner cannot be made without root).

The scan's budget of 07 (recorded 2026-11-27 for these conclusions): `FRESHER_BENCH_TREE=large npm run bench --
'scan/full/large/12-threads'`, the Apple M3 Pro of plan 004, release builds, on a busy machine. Before (the bench's
interests as they were): full scan of `LARGE` 23.80 s (median), peak memory 419.5 MB, load 20 to 12. After (the bench
also carries the Apps view's five item claims, as the engine adds them): 23.16 s (criterion: −2.7 %, within noise),
peak memory 233.1 MB, load 12 to 7. The time bar does not move; the peak memory is the process's high-water mark and
swings with the load on a cold read of 3 M entries (plan 004 measured 143 MB on a quiet machine): both runs are above
the 200 MB bar for that reason, not this step's, and the quiet-machine run stays plan 004's deferred run by hand.
`LARGE` has none of the five places, so its node count and heap a node are unchanged; the tree-heap test
(`heap_bytes_per_node_stays_under_96`) passes. On a real home the five places add a few hundred file nodes.
