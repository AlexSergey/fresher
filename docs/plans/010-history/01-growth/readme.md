# 010/01 — Growth: what grew since the last scan, and what Fresher cleaned

**Status:** 🔨 in progress · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** core, store, engine, modules,
app/tauri, app/ui, testing, sandbox, e2e, docs

Design: [`../00-design.md`](../00-design.md). The steps go in this order; each is one commit that passes the hooks.

| #   | Step                                                                | Status  | Modules                                   |
| --- | ------------------------------------------------------------------- | ------- | ----------------------------------------- |
| 01  | [The macOS version in each point](./01-macos-version.md)            | ✔️ done     | core, store, engine                   |
| 02  | [Categories: the whole, the empty, by status](./02-categories.md)   | ✔️ done     | core, store, engine, modules          |
| 03  | [Apps and folders: the data, what is ignored](./03-apps-folders.md) | ✔️ done     | core, store, engine                   |
| 04  | [The past points and the comparison](./04-compare.md)               | ✔️ done     | core, store, engine, testing          |
| 05  | [What the user cleaned since a moment](./05-cleaned.md)             | ✔️ done     | core, store, engine, testing, e2e     |
| 06  | [The growth of a scan, in the overview](./06-overview.md)           | ✔️ done     | core, engine, app/tauri, app/ui       |
| 07  | [The card, the tiles and the Apps rows](./07-screen.md)             | ✔️ done     | app/ui                                |
| 08  | [The sandbox and the end-to-end tests](./08-sandbox-e2e.md)         | ✔️ done     | sandbox, app/tauri, e2e, app/ui       |
| 09  | [The docs and the test cases](./09-docs.md)                         | ✔️ done     | docs                                  |

Steps 01 to 03 change what is written; nothing is shown before step 07. Step 05 needs none of 01 to 04.

## Conclusions

**Built on 2026-12-14** on `feat/010-history`, with subagents. The steps are done; the part stays in progress because
**the user has not walked it yet**; the walk is in the [global plan](../readme.md#the-walk-of-growth).

What a scan of 0.5.0 does: its point keeps the macOS version, what it needs to prove a growth and which categories were
empty; at the scan's end it is compared with the newest point at least 20 hours old; Clean up gets the card and a line
on the tiles, Apps a line on the rows, and what the user cleaned since then is summed from the journal.

### Measured

By hand in release, most of it on a Mac busy with other work; to be repeated on a quiet one.

- **The point's size**: with sixty categories, 30 apps and 20 folders about 21 KB, so 49 such points fill the 1 MiB. The
  design's 8 to 13 KB for a usual point is an estimate, not measured on a real home.
- **Building a point** of the large tree: 3 to 8 ms with nothing ignored and no app installed, and appended in 10 to
  14 ms; 39 to 46 ms with 5 000 ignored claims and 500 apps with a data folder (the quickest of ten builds in each of
  three runs). The limit is 50 ms, so the margin is thin; 28 to 44 ms of it are the shares, which the first query of the
  storage map needs anyway. 5 000 ignored paths were not measured, only claims.
- **Reading the history** at a scan's end: 49 points of 1 MiB and 18 cleanups of 4 MiB (9 000 items) in 11.9 to 12.1 ms,
  the points alone 1.6 ms (the quickest of ten reads in each of three runs). The limit is 100 ms. A previous journal
  generation would add up to another 4 MiB; not measured.

### Where the code differs from the first design

The design and the steps 02 to 04 were corrected in place. What changed on the way, always to the silent side:

- Ten categories never say "grew", not nine: `stale-projects.rust-build-cache` is the tenth.
- Only a completed scan proves a category empty. A module says which item it could not judge (`not_judged`), and a place
  not read silences its module.
- What is ignored is recorded place by place, and an app carries a number of its folders' names. A folder of a removed
  app that falls to another app no longer looks like growth.
- Apps are not compared with points of 0.3 and 0.4: the first scan of 0.5.0 can tell folders only.
- Access given between two scans looked like growth of old projects (a test told 200 GB). Places passed over for lack of
  access now count among what was left out.
- A put back drops the growth of the places it touched, and an uninstall that of its app.
- A tile could be wider than its column at 900 px, before this plan too. It stays inside now, and its description wraps.
- The sandbox runs macOS 15.4 after an earlier scan on 15.3, not 27.2 and 27.1: all sandboxes share one version.

### What the reviews found

Each step was reviewed, then the whole branch. One fix had changed what a module offers for removal and was
taken back; nothing else touched what Clean up offers or removes. What the reviews found was fixed:

- **False growth** in the first versions of steps 02 to 04: left-outs at an ignored path, a category restored during a
  scan, a removed app's folder that fell to another app, access given between two scans. The list above has the rules.
- **Too silent**: a folder folded for the scan cache silenced its module; one unreadable app silenced the caches of
  every app, in every scan. An item that could not be judged is now told apart by its place (`unjudged:`).
- **A stale screen**: a finished cleanup did not ask for the overview again, and what was cleaned at a path ignored
  since stayed in "You cleaned" until the next cleanup. Both are read again at once.
- **The card**: Open Apps showed for apps Apps has no row of, and "more that grew less" was untrue on a tie.

Known and kept: the design, [section 5](../00-design.md#5-each-way-to-a-false-growth).

### Left for the walk

- The growth on a real home has not been seen: whether each line is true, and whether 100 MB is the right threshold
  ([GR-05](../../../test-cases/growth.md)).
- The sandbox was checked by the autotests, not yet opened in the app's window (GR-01 to GR-04).
- The measurements above, on a quiet Mac.
- The calls of the [design](../00-design.md#agents-calls-to-check), to confirm or overrule.
