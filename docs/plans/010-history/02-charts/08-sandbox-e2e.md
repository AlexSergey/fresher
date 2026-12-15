# 010/02/08 — The sandbox and the end-to-end tests

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-15 · **Modules:** sandbox, app/tauri, e2e, app/ui, docs

Design: [`readme.md`](./readme.md), "Tests". History works from the points file to the screen; this step lets a person
walk it with `npm run dev:sandbox -- history` and holds it with end-to-end tests.

## Several earlier scans

Part 01's sandbox seeds one earlier scan (`[earlier]`, `crates/sandbox/src/earlier.rs`). A timeline needs several.

- A case file may hold `[earlier]` (one, as today) or `[[earlier]]` (a list); both read into a list of `Earlier`. The
  growth file keeps its single `[earlier]`, so its golden does not change.
- New optional keys of an earlier scan, `deny_unknown_fields` kept:

  ```toml
  [[earlier]]
  age = "40d"
  macos = "15.3"
  used_less = 6000000000   # the disk then held this many bytes fewer than now; absent: no volume, as today
  partial = true           # the scan's outcome; false by default
  ```

  With `used_less`, the generator writes the point's volume from the volume of the sandbox's folder as the app will
  read it, less `used_less` in `used` and more in `free`, so its capacity equals that of the sandbox's own scan and the
  line joins it. The generator takes that `Volumes` port as an argument: `dev:sandbox` passes the Mac's
  (`MacVolumes`), the autotest its fake one. `used_less` larger than the volume's used space is a `CaseError` naming it.

- The points are written oldest first, in one go, only when `points.jsonl` is not there yet (as today). Two earlier
  scans with the same age are a `CaseError`.
- `[[case.changed]]` (`kind = "app" | "folder" | "category"`, `name`, `direction = "grew" | "shrank"`,
  `shown = true | false`): what the comparison of the **oldest earlier scan and the sandbox's scan** must hold. Taken out
  of the case like `[[case.grew]]`.
- `expected.rs`: the header says the sandbox has N earlier scans (their dates); each `changed` is one line: "History,
  Compare two scans, from `<oldest date>` to the scan you make: Recordings grew." or "… is not listed: `<the case's
name>`."; and one line on the chart: "Disk over time shows N + 1 dots, a dashed line between the first two, and the
  mark macOS 15.4."

## `fixtures/sandboxes/history.toml`

No `module` (every module), `[settings] "core.ignore.groups" = ["debug"]`, negatives first, the files `fill = "data"`,
about 320 MB on the disk. The sandbox's macOS is the one all sandboxes share (15.4).

| Earlier | Age   | macOS | `used_less`   | `partial` | Folders                                                     | Categories                       |
| ------- | ----- | ----- | ------------- | --------- | ----------------------------------------------------------- | -------------------------------- |
| 1       | `40d` | 15.3  | 6 000 000 000 | no        | Recordings 1 MB; Archive 5 GB; Drafts 1 MB (partial)        | `app-caches.library-caches` 1 MB |
| 2       | `24d` | 15.4  | 4 000 000 000 | no        | Recordings 1 MB; Archive 5 GB; Drafts 1 MB                  | the same                         |
| 3       | `12d` | 15.4  | 3 000 000 000 | yes       | Recordings 1 MB (partial); Archive 5 GB; Drafts 1 MB        | the same                         |
| 4       | `3d`  | 15.4  | 1 000 000 000 | no        | Recordings 1 MB; Archive 5 GB; Drafts 1 MB; Interviews 1 MB | the same                         |

| Case                                                            | Kind     | Files                                                                                         | `changed`                        |
| --------------------------------------------------------------- | -------- | --------------------------------------------------------------------------------------------- | -------------------------------- |
| a folder new since the oldest scan is not compared              | negative | `home/Interviews/take.bin`, 104 857 600                                                       | folder `Interviews`, not shown   |
| a folder the oldest scan could not read in full is not compared | negative | `home/Drafts/draft.bin`, 104 857 600                                                          | folder `Drafts`, not shown       |
| a folder that shrank is told as shrank                          | positive | `home/Archive/old.bin`, 4 194 304                                                             | folder `Archive`, shrank, shown  |
| a folder that grew is told as grew                              | positive | `home/Recordings/session.bin`, 104 857 600                                                    | folder `Recordings`, grew, shown |
| a category that took more space is told, and has its tile       | positive | `Applications/Recorder.app`; `home/Library/Caches/com.example.Recorder/Cache.db`, 104 857 600 | category, grew, shown            |

Scan 3 is partial and its `Recordings` too: that breaks nothing of the comparison 1 → now (the sizes of `between` play
no part), and the comparison carries the note `partial-scan` only when one of its two ends is partial, so the default
comparison (scan 4 → now) has none. Every category is of the registry's revision. The links expected: 1 → 2 `gap`
(16 days), 2 → 3 `joined`, 3 → 4 `joined`, 4 → now `joined`; the mark at scan 2.

## The autotest

- `app/tauri/tests/sandboxes/history.rs`: `check_history(name, file, engine)` after the scan: `engine.history()` has
  N + 1 scans, the links above for `used`, the mark, a tile for the category; `compare_scans` of the oldest and the
  newest holds every `changed` that is shown and none that is not, in its direction. The report gets a `history` key
  (the scans' count, the links, the marks, the tiles' ids and changes, the comparison's lines and notes; no byte of the
  volume, which is the machine's), only for a file with `[[earlier]]`.
- `history => "history"` in `case_files!`, the golden `fixtures/golden/sandbox-history.json`
  (`UPDATE_GOLDEN=1 npm run sandbox:test`, its diff read).

## The other end-to-end tests

- `crates/e2e/tests/history.rs`, with the real scanner, the real `points.jsonl` and points appended by hand, dated 30
  and 8 days before the test's clock, entries copied from a first real scan:
  - negative: `two_scans_of_an_unchanged_home_compare_to_nothing`; `a_points_file_unreadable_or_newer_is_a_problem_and_a_broken_one_is_no_history`;
    `a_folder_ignored_now_is_not_in_the_comparison`.
  - positive: `a_large_file_added_between_two_scans_is_in_their_comparison`;
    `every_scan_of_the_file_is_on_the_timeline_oldest_first`; `a_point_of_the_older_form_gives_the_used_space_only`.
- `app/ui/e2e/`: `src/test/history.ts` in the mock (scripts `history`, `historyOneScan`, `historyNewer`);
  `history.spec.ts`: open History (Disk over time by default), the chart, a tile, the comparison, change From and see the
  comparison change, switch to Cleanups and back; `keyboard.spec.ts`: the tabs by arrows, the selects; `axe.spec.ts`:
  the Disk tab with a history, with one scan, with a problem; `visual.spec.ts`: baselines `history-disk.png`,
  `history-one-scan.png`, `history-problem.png`, `history-narrow.png` (900 px). No other baseline may change; look at
  each new image before it is kept.

## Tests of the generator (negative first), `crates/sandbox`

- negative: `two_earlier_scans_of_the_same_age_are_refused`; `used_less_than_nothing_is_refused` (larger than the
  volume's used); `an_earlier_scan_with_an_unknown_key_is_refused` (still); `a_history_that_is_there_is_not_written_again`
  (still).
- positive: `a_list_of_earlier_scans_is_written_oldest_first`; `a_single_earlier_table_is_still_read`;
  `the_volume_of_an_earlier_scan_is_the_sandboxs_less_what_it_did_not_hold`; `the_checklist_names_what_changed`.

## Docs

`docs/testing.md`: `[[earlier]]`, `used_less`, `partial`, `[[case.changed]]` in the case format, `history.toml` in the
list of case files, the new e2e tests and Playwright flows.

## Checks

`cargo nextest run -p fresher-sandbox -p fresher-e2e`, `npm run sandbox:test`, `npm run test:e2e:ui`, `npm run lint`,
then `npm run sandbox -- history` and a read of `sandbox/history/EXPECTED.md`.

Commit: `test(sandbox): a sandbox with a history, and the timeline end to end`
