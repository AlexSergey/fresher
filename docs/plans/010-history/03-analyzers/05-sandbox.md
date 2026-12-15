# 010/03/05 — The sandbox: a run that keeps growing and a cleanup that came back

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-15 · **Modules:** sandbox, app/tauri, fixtures, docs

Design: [`readme.md`](./readme.md), section 10. `npm run dev:sandbox -- history` lets a person see both findings, and
the sandbox autotest holds them with the real scanner, a real points file and a real journal file.

## A cleanup the sandbox already has

- A case file may hold a top-level list `[[cleaned]]`, `deny_unknown_fields`:

  ```toml
  [[cleaned]]
  age = "20d"                              # when the cleanup began, in the words of a file's `age`
  category = "app-caches.library-caches"   # a category of the registry, checked like an earlier scan's
  bytes = 2000000000                       # what it removed of it
  ```

- `crates/sandbox/src/cleaned.rs` (new): `Cleaned` (parsed and checked like `Earlier`: an unknown category, a bad age
  or two cleanups of the same age are a `CaseError` naming it) and `write_journal(cleaned, sandbox, now)`, called by
  `generate.rs` right after `write_history`, **only when the journal file is not there yet** (as the points).
  It opens `FileCleanupJournal::open(&DataFolder)` on the sandbox's data folder and writes, per cleanup, oldest first:
  - a `BeginRecord` at the cleanup's time: `method` the Trash, `roots` the sandbox's home, no `space`, one
    `JournalItem`: `index` 0, `path` `<sandbox home>/Library/Caches/com.example.Cleaned` (a path inside the sandbox that
    is not there), no identity, no `more`, `action` the Trash's kind, the `category`, `key` `"sandbox-cleaned"`, a
    `reason` and `danger` as the store's journal tests build them (danger Low: the generator cannot see the registry, so `CaseFile::check` refuses a `[[cleaned]]` whose category is not Low), and
    `sizes` with every size `bytes` and complete;
  - an `ItemRecord` `Moved`, no `trashed`, `went` `None`;
  - an `EndRecord` at the same time, `Completed`, no `space`.
  Follow the helpers of `crates/store/src/journal` tests for the shapes; no path outside the sandbox is written.
- `crates/sandbox/src/case.rs`: `cleaned: Vec<Cleaned>` on `CaseFile` with a getter; `[[cleaned]]` without
  `[[earlier]]` is a `CaseError` (nothing could come back).

## What must be found

- `[[case.found]]` (`crates/sandbox/src/found.rs`, new, like `changed.rs`): `kind = "app" | "folder" | "category"`,
  `name`, `pattern = "keeps-growing" | "came-back"`, `shown = true | false`; `EXPECTED.md` names a category by its id, and a line of a not shown finding names the pattern ("not listed as growing at each scan"); `FoundExpectation` and `FoundPattern`
  exported from the crate. A file with `[[case.found]]` and no `[[earlier]]` is a `CaseError`.
- `crates/sandbox/src/expected.rs`: the header says the sandbox has N earlier scans and, when there are, M cleanups
  (their dates); each `found` is one line: "History, Look at what keeps growing: `Renders` keeps growing." /
  "… `App caches`: growing again after a cleanup." / "… is not listed: `<the case's name>`." (a category named by its
  dictionary name, as the `changed` lines do).

## `fixtures/sandboxes/history.toml`

The four earlier scans and the cases stay; the header comment says what is added. Changes:

| Earlier | Age   | Added or changed                                                                 |
| ------- | ----- | -------------------------------------------------------------------------------- |
| 1       | `40d` | nothing                                                                          |
| 2       | `24d` | `app-caches.library-caches` 2 000 000 000 (was 1 000 000); folder `Renders` 1 MB |
| 3       | `12d` | folder `Renders` 2 MB                                                            |
| 4       | `3d`  | folder `Renders` 3 MB                                                            |

```toml
[[cleaned]]
age = "20d"
category = "app-caches.library-caches"
bytes = 2000000000
```

| Case                                                     | Kind     | Files                                     | `found`                                        | also                                                               |
| -------------------------------------------------------- | -------- | ----------------------------------------- | ---------------------------------------------- | ------------------------------------------------------------------ |
| a folder that grew at each scan keeps growing (new)      | negative | `home/Renders/frame.bin`, 157 286 400     | folder `Renders`, keeps-growing, shown         | `[[case.grew]]` folder `Renders` shown; `[[case.changed]]` `Renders` grew, not shown (not in the oldest scan) |
| a folder new since the oldest scan …                     | negative | as today                                  | folder `Interviews`, keeps-growing, not shown  |                                                                    |
| a folder the oldest scan could not read in full …        | negative | as today                                  | folder `Drafts`, keeps-growing, not shown      |                                                                    |
| a folder that shrank …                                   | negative | as today                                  | folder `Archive`, keeps-growing, not shown     |                                                                    |
| a folder that grew …                                     | negative | as today                                  | folder `Recordings`, keeps-growing, not shown  |                                                                    |
| a category that took more space …                        | positive | as today                                  | category, came-back, shown; category, keeps-growing, not shown |                                    |

The new case goes first among the negatives (its files are never offered: the kind is negative as for the other
folders). Why each is (not) found, for the header comment: Renders grew at 24 d, 12 d, 3 d and now (four scans over 24
days, about 156 MB; a file of 150 MiB since the final review, so it differs from App caches' 104 MB); Recordings and Interviews only since the newest earlier scan (two scans); Drafts did not grow from
12 d to 3 d; Archive shrank; App caches was cleaned at 20 d, and from the first scan after it (12 d, 1 MB) to the new
scan grew by about 104 MB over 12 days. Before the user's scan nothing is found (Renders grew 2 MB only).

The timeline, the tiles and the default comparison do not change: App caches' tile still runs from the oldest scan
(1 MB) to now; the comparison of the oldest scan and the new one gets `cleaned` 2 GB. Clean up's card (the newest
earlier scan and now) lists Renders too, and counts no cleanup (the cleanup is older).

## The autotest

- `app/tauri/tests/sandboxes/history.rs`: `check_found(case, found, &history)` for each `[[case.found]]`: a shown one is
  in `history.findings` with its subject (a category by id, an app or folder by name) and its pattern; a not shown one
  is in no finding of that subject and pattern. The report's `history` gets `"findings"`: each finding's subject,
  pattern, `by`, `since`, `scans` and `perDay` (the clock of the autotest is fixed, so they are deterministic; no byte
  of the volume).
- The golden `fixtures/golden/sandbox-history.json`: `UPDATE_GOLDEN=1 npm run sandbox:test`, its diff read: only the
  `findings`, the comparison's `cleaned`, the new case and the new folder in the places may change. No other golden
  changes.

## Tests of the generator (negative first), `crates/sandbox`

- negative: `a_cleanup_of_an_unknown_category_is_refused`; `two_cleanups_of_the_same_age_are_refused`;
  `a_cleanup_without_earlier_scans_is_refused`; `a_found_without_earlier_scans_is_refused`;
  `a_cleanup_with_an_unknown_key_is_refused`; `a_journal_that_is_there_is_not_written_again`.
- positive: `the_cleanups_are_written_to_the_journal_oldest_first` (read back with `FileCleanupJournal::since`: the
  time, the category, the bytes, cleaned); `the_checklist_names_what_must_be_found`.

## Docs

`docs/testing.md`: `[[cleaned]]` and `[[case.found]]` in the case format, and what `history.toml` now holds.

## Checks

`cargo nextest run -p fresher-sandbox`, `npm run sandbox:test`, `npm run lint`, then `npm run sandbox -- history` and a
read of `sandbox/history/EXPECTED.md`.

Commit: `test(sandbox): a history that keeps growing and a cleanup that came back`
