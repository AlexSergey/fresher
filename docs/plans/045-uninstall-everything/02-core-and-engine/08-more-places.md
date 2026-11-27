# 045/02/08 — More places

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** core, system, engine, testing, app/tauri

The kinds of goal 2 that are proved by the app's id or its bundle path: `ByHost` settings, application scripts, and
the user's launch agents whose program is inside the bundle. The design: [`../00-design.md`](../00-design.md),
section 8 and "Deferred"; agent's call 13.

## Read first

02/07's commit; `crates/engine/src/apps/{places.rs,footprint.rs}` (`NameShape`, `naming`); `crates/system/src/plist/`
(top-level strings, `MAX_PLIST`), `crates/system/src/bundle.rs` (`read_capped`); where `SystemFacts` and the committed
places are filled (`crates/engine/src/session.rs:130`, `committed.places.installed()`); the sandbox's stated lens for
`SmallFiles` (`app/tauri/src/sandbox.rs`).

## Files

- `crates/engine/src/apps/places.rs` — `NameShape::IdThenHost(".plist")` (the exact id, `.`, a host UUID `8-4-4-4-12`
  hex or 12 hex digits, the suffix); rows `Settings` in `Preferences/ByHost` and `Container` in `Library/Application
  Scripts` (in the kinds' order).
- `crates/engine/src/apps/footprint.rs` — the new shape in `naming`; `Application Scripts` guarded as a container;
  launch agents from `places.launch_agents()` whose `program` starts with the bundle's path (a `Path` prefix, never a
  string one), a node in the state, not a link; an agent found both by name and by program listed once; one inside a
  non-carrier's bundle is that copy's own part.
- `crates/core/src/system/` — `LaunchAgent { plist: PathBuf, program: PathBuf }`, a provided `InstalledApps::
  launch_agents(&self, folder: &Path) -> Vec<LaunchAgent>` returning empty, and `SystemFacts::launch_agents()` (kept once
  per scan). The committed places' `launch_agents()` is in `crates/engine/src/storage/attribution.rs` (`AppPlaces`,
  beside `installed()`).
- `crates/system/src/launch_agents.rs` (new) — `pub fn launch_agents(folder: &Path) -> Vec<LaunchAgent>`: each
  regular `*.plist` file (not a link) at most `MAX_PLIST`, its top-level `Program` an absolute path; anything else
  skipped (debug log, no path logged). The Mac's `InstalledApps` calls it; in sandbox mode `crates/testing/src/stated_apps.rs`
  (`StatedInstalledApps`, and `app/tauri/src/sandbox.rs` if the lens is wired there) reads the sandbox's folder.

## Interfaces produced

- `places.launch_agents()`, the two new places: 02/09's cases use them.

## Tests (negatives first)

`crates/system/src/launch_agents.rs`:
- `mod negative`: `a_link_is_not_read`, `a_file_over_the_cap_is_skipped`, `an_agent_with_only_program_arguments_is_skipped`,
  `a_relative_program_is_skipped`, `a_file_that_is_not_a_plist_is_skipped`.
- `mod positive`: `an_xml_agent_s_program_is_read`, `a_binary_agent_s_program_is_read`.

`crates/engine/src/apps/footprint_tests.rs`:
- `mod negative`: `a_byhost_plist_of_a_look_alike_id_is_not_a_part` (`com.example.EditorPro.<uuid>.plist`),
  `a_byhost_plist_without_a_host_id_is_not_a_part`, `an_agent_whose_program_is_outside_the_bundle_is_not_a_part`,
  `an_agent_whose_program_is_in_a_sibling_named_alike_is_not_a_part` (`Editor.app2/...`),
  `application_scripts_need_other_apps_data`.
- `mod positive`: `a_byhost_plist_is_a_setting`, `application_scripts_are_a_container`,
  `an_agent_that_runs_from_the_bundle_is_a_part`, `an_agent_found_by_name_and_program_is_listed_once`,
  `an_agent_of_the_older_copy_is_its_own_part`.

`crates/engine/src/apps/places.rs`: the kinds test passes with the new rows.

## Checks

- `cargo nextest run -p fresher-core -p fresher-system -p fresher-engine -p fresher-app`, `npm run sandbox:test`
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`

## Docs

None yet (04/01: the categories' list of what "everything" takes).

Commit: `feat(engine): ByHost settings, application scripts and the app's launch agents`.
