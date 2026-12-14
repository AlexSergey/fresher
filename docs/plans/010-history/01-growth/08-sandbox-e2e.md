# 010/01/08 — The sandbox and the end-to-end tests

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** sandbox, app/tauri, e2e, app/ui, docs

Design: [`../00-design.md`](../00-design.md), "Tests". The growth works from the core to the screen; this step lets a
person walk it with `npm run dev:sandbox -- growth` and holds it with end-to-end tests.

## The seeded history

A sandbox is new, so its history is written by the generator, before the app starts.

- `crates/sandbox/src/earlier.rs` (new), read from the case file's top level, at most one per file:

  ```toml
  [earlier]
  age = "8d"                # before the sandbox's moment, in the words of a file's `age`
  macos = "27.1"            # optional

  [[earlier.app]]
  id = "com.example.Recorder"
  name = "Recorder"
  bytes = 1000000
  partial = false           # optional, false by default

  [[earlier.folder]]
  name = "Recordings"
  bytes = 1000000

  [[earlier.category]]
  id = "app-caches.library-caches"
  bytes = 1000000           # both its size and its whole; its revision is 1
  ```

  `deny_unknown_fields`; an unknown age, a bundle id or category id the core refuses, or a folder name that is not one
  plain name is a `CaseError` naming the value.
- `generate.rs` writes it as one `ScanPoint` (app version `0.4.0`, outcome completed, no volume, no modules) with
  `FileScanPoints::append` in the sandbox's data folder (`.fresher-data`), dated `now` less the age. Only when
  `points.jsonl` is not there yet: opening the same sandbox again keeps its history and adds no second seed. With several
  case files (`all`), the first `[earlier]` is taken.
- `[[case.grew]]` (`kind = "app" | "folder" | "category"`, `name` (a category's id), `shown = true | false`): what the
  first overview after the scan must hold. Any case may carry it; it is taken out of the case's files like
  `[[case.held]]`.
- `expected.rs`: the header says the sandbox has a scan of `<date>` in its history; each `grew` is one line: "Clean up,
  What grew since `<date>`: Recorder is listed." or "… is not listed, though it is larger than then: that scan could
  not read all of it." (the reason is the case's name), and for a category "Its tile says it grew".

## `fixtures/sandboxes/growth.toml`

No `module` (every module), `[settings] "core.ignore.groups" = ["debug"]`, negatives first, about 315 MB on the disk.
Sandbox mode keeps out of `Movies`, `Music` and `Pictures`, so the folders have names of their own.

| Case                                                                        | Kind     | Files                                                                                             | Earlier                          | `grew`                                  |
| --------------------------------------------------------------------------- | -------- | ------------------------------------------------------------------------------------------------- | -------------------------------- | --------------------------------------- |
| a folder the earlier scan could not read in full is not said to grow        | negative | `home/Interviews/take.bin`, 104 857 600                                                           | 1 MB, `partial = true`           | folder `Interviews`, not shown          |
| a folder that shrank is not told                                            | negative | `home/Archive/old.bin`, 4 194 304                                                                 | 5 GB                             | folder `Archive`, not shown             |
| a folder of yours that grew is named                                        | negative | `home/Recordings/session.bin`, 104 857 600                                                        | 1 MB                             | folder `Recordings`, shown              |
| an installed app whose cache grew is named, and its category's tile says so | positive | `Applications/Recorder.app`; `home/Library/Caches/com.example.Recorder/Cache.db`, 104 857 600     | app 1 MB; category 1 MB          | app `Recorder` and the category, shown  |

Every file has `fill = "data"`. One case states `macos = "27.2"` and the history `27.1`, so the card names the update.
The positive expects `app-caches.library-caches`, `low`, `after-cleanup = "emptied"`.

## The autotest

- `app/tauri/tests/sandboxes/growth.rs`: `check_growth(name, file, engine)` after the scan and before the cleanup: every
  `grew` is in `Overview.growth` (apps and folders in `largest`, categories with `by` above zero) or is not, and a file
  with `[earlier]` lists nothing no case expects. After the cleanup: the cleaned category has no growth left and its
  `cleaned` is the item's size. The report gets a `growth` key (kinds, names, sizes, `since`), only for a file
  with `[earlier]`, so no other golden changes.
- The line `growth => "growth"` in `case_files!` (`app/tauri/tests/sandboxes.rs`), the golden
  `fixtures/golden/sandbox-growth.json` (`UPDATE_GOLDEN=1 npm run sandbox:test`, its diff read).

## The other end-to-end tests

- `crates/e2e/tests/points.rs`, with the real scanner, the real `points.jsonl` and a point appended by hand, dated 8
  days before the test's clock:
  - negative: `two_scans_of_an_unchanged_home_tell_no_growth` (the second compares with the same appended point, its
    entries copied from the first scan's: any difference is a false growth); `a_broken_points_file_changes_no_scan`;
    `a_path_restored_since_then_is_not_said_to_grow`.
  - positive: `a_folder_with_a_new_large_file_is_said_to_grow_since_the_earlier_scan`;
    `a_point_of_the_older_form_serves_folders` (a line written as 0.4.0 writes it).
- `app/ui/e2e/`: the mock answers the data of `src/test/growth.ts`; a flow on Clean up (the card, a tile's line, Open
  Apps, a put back that asks the overview again), the keyboard, axe, and the visual baselines of the card, a tile and
  an Apps row. No other baseline may change; look at each new image before it is kept.

## Tests of the generator (negative first), `crates/sandbox`

- negative: `an_earlier_scan_with_an_unknown_key_is_refused`; `an_earlier_folder_that_is_a_path_is_refused`;
  `a_history_that_is_there_is_not_written_again`; `a_file_without_an_earlier_scan_writes_no_history`.
- positive: `the_earlier_scan_is_dated_before_the_sandboxs_moment`; `the_checklist_names_what_grew`.

## Docs

`docs/testing.md`: `[earlier]` and `[[case.grew]]` in the case format, `growth.toml` in the list of case files, the new
e2e tests and flows.

## Checks

`cargo nextest run -p fresher-sandbox -p fresher-e2e`, `npm run sandbox:test`, `npm run test:e2e:ui`, `npm run lint`,
then `npm run sandbox -- growth` and a read of `sandbox/growth/EXPECTED.md`.

Commit: `test(sandbox): a sandbox with an earlier scan, and the growth end to end`
