# Test cases by hand

The checks a person runs on a real Mac **before every release**: what the autotests cannot hold (the system's Trash,
Finder, the real process table, the real window, quitting). They are kept and grown from release to release; a run
by hand of a plan ([`../manual-testing.md`](../manual-testing.md)) is a one-off walk of new work, these are run again
every time. [`../release.md`](../release.md), "Cutting a release", step 5, runs them.

A bug found by a run gets its fix and an autotest where one can hold it, and a case here when only a person can see it.
A defect we keep for now goes to [`../known-issues/`](../known-issues/README.md) and its case says so.

## Files

One file per area, each with its setup, then its cases: an id, the steps, what must happen. The results of each run
are in the table below, one column per release.

| File                                                   | Area                                                                                                                                              |
| ------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`sandbox-cleanup.md`](./sandbox-cleanup.md)           | scan, move to the Trash, put back, permanent delete, an item in use, quitting, in a sandbox with the system's Trash                               |
| [`high-and-largest.md`](./high-and-largest.md)         | the "Only if you are sure" group, the High tick in the confirmation, Largest's ticks, an uninstall of everything, in a sandbox                    |
| [`largest-folders.md`](./largest-folders.md)           | Largest's Folders and Browse: the folders left alone, Show in Finder, ignore, the smallest-folder setting, a real home                                 |
| [`uninstall-everything.md`](./uninstall-everything.md) | Uninstall… on an Apps row, everything in the confirmation, two copies of one app counted once, in a sandbox and on the real Mac                   |
| [`left-out-lines.md`](./left-out-lines.md)             | the left-out lines under Found, but left out (never in a card), folded, and a category with everything left out, on a real scan                         |
| [`first-run.md`](./first-run.md)                       | the first-run screen: Skip for now, a real grant of Full Disk Access with and without macOS's reopen, Check again, a granted Mac, a fresh sandbox |
| [`signed-release.md`](./signed-release.md) | the signed release: no warning on a downloaded image, the signer named, 0.1.0's data carried over, Full Disk Access for the new id |
| [`other-accounts.md`](./other-accounts.md)             | the disk card's line naming the Mac's other accounts: a sandbox with two, a real Mac with a second account, a Mac with one account               |
| [`stale-projects.md`](./stale-projects.md)             | old projects of more kinds: the new kinds and tagged folders in a sandbox, all moved to the Trash and back, a real Mac's dry run, a hand-made Python environment |
| [`more-places.md`](./more-places.md)                   | the new developer caches (test browsers, node-gyp, TypeScript) and Cursor's caches: a sandbox of each, the developer's Mac as a dry run |
| [`ai-assistants.md`](./ai-assistants.md)               | old Claude Code sessions at High, titled by their projects: a sandbox, an assistant working, what cannot be told, a real Mac, a write after the scan |
| [`updates.md`](./updates.md)                           | Settings → Updates: the installed version, Open getfresher.app in the real browser, the Homebrew command copied, the website's version and date   |

## Results

✔️ passed (0.2.0: on the user's word after the walk of 2026-11-30; 0.3.0: the walks of plans 053 to 060, 2026-12-01 and 2026-12-05, and the user's run of the other cases) · ❌ failed (the link says what was done) · ⚠️ passed with a known issue · — not run

| Case  | What                                                          | 0.1.0                                                                             | 0.2.0 | 0.3.0 |
| ----- | ------------------------------------------------------------- | --------------------------------------------------------------------------------- | ----- | ----- |
| SC-01 | The scan offers exactly the trial items                       | ✔️                                                                                | ✔️ | ✔️    |
| SC-02 | A folder in use is left out, naming the program               | ✔️                                                                                | ✔️ | ✔️    |
| SC-03 | Move to the system's Trash, same names side by side           | ✔️                                                                                | ✔️ | ✔️    |
| SC-04 | Put back all from Fresher, each to its own place              | ✔️                                                                                | ✔️ | ✔️    |
| SC-05 | Delete permanently                                            | ✔️                                                                                | ✔️ | ✔️    |
| SC-06 | Empty a folder and keep it                                    | ✔️                                                                                | ✔️ | ✔️    |
| SC-07 | Review after a finished cleanup shows the new pick            | ❌ fixed by 6dbf5674, then ✔️                                                     | ✔️ | ✔️    |
| SC-08 | Finder's own Put Back                                         | ⚠️ [known issue](../known-issues/cleaner-finder-put-back-unreliable.md)           | ⚠️ [known issue](../known-issues/cleaner-finder-put-back-unreliable.md) | ⚠️ [known issue](../known-issues/cleaner-finder-put-back-unreliable.md) |
| SC-09 | Put back one item, and an emptied folder's file, from Fresher | ✔️                                                                                | ✔️ | ✔️    |
| SC-10 | Quit during a long cleanup: Keep cleaning, Stop and quit      | ✔️; ⚠️ [known issue](../known-issues/fixed/ui-confirm-dialog-hides-the-method.md) | ✔️ | ✔️    |
| SC-11 | After a stopped cleanup, Cleanups shows it stopped            | ✔️                                                                                | ✔️ | ✔️    |
| SC-12 | The disk chart after a cleanup                                | ⚠️ [known issue](../known-issues/fixed/ui-chart-stale-after-a-cleanup.md)         | ✔️ | ✔️    |
| LO-01 | Many left-out items are folded at the bottom                  | —                                                                                 | ✔️ | ✔️ |
| LO-02 | A category whose items are all left out shows no zeros        | —                                                                                 | ✔️ | ✔️ |
| LO-03 | What Fresher cannot remove is in its own block | — | — | ✔️ |
| HL-01 | The "Only if you are sure" group                              | —                                                                                 | ✔️ | ✔️    |
| HL-02 | The High tick in the confirmation                             | —                                                                                 | ✔️ | ✔️    |
| HL-03 | Largest's ticks                                               | —                                                                                 | ✔️ | ✔️    |
| HL-04 | Uninstall everything                                          | —                                                                                 | ✔️ | ✔️    |
| LF-01 | The folders left alone                                        | —                                                                                 | ✔️ | ✔️    |
| LF-02 | Show in Finder on a folder                                    | —                                                                                 | ✔️ | ✔️    |
| LF-03 | The smallest-folder setting                                   | —                                                                                 | ✔️ | ✔️    |
| LF-04 | Browse is read-only                                           | —                                                                                 | ✔️ | ✔️    |
| LF-05 | A real home's folders                                         | —                                                                                 | ✔️ | ✔️    |
| LF-06 | Ignore on Largest, and its restore                            | —                                                                                 | ✔️ | ✔️    |
| OA-01 | The disk card names the sandbox's accounts                    | —                                                                                 | — | ✔️ |
| OA-02 | A real Mac with a second account                              | —                                                                                 | — | ✔️ |
| OA-03 | A Mac with one account has no line                            | —                                                                                 | — | ✔️ |
| AA-01 | The old sessions of a sandbox | — | — | ✔️ |
| AA-02 | What an assistant works on now | — | — | ✔️ |
| AA-03 | What cannot be told | — | — | ✔️ |
| AA-04 | The developer's Mac, Claude Code running | — | — | ✔️ |
| AA-05 | A session written to after the scan | — | — | ✔️ |
| MP-01 | The new developer caches of a sandbox                         | —                                                                                 | — | ✔️ |
| MP-02 | Without the signs, nothing is offered                         | —                                                                                 | — | ✔️ |
| MP-03 | Cursor's caches are emptied, its data stays                   | —                                                                                 | — | ✔️ |
| MP-04 | The developer's Mac, a dry run                                | —                                                                                 | — | ✔️ |
| EV-01 | Uninstall from the row                                        | —                                                                                 | ✔️ | ✔️    |
| EV-02 | Everything in the confirmation                                | —                                                                                 | ✔️ | ✔️    |
| EV-03 | Two copies counted once                                       | —                                                                                 | ✔️ | ✔️    |
| EV-04 | The copy macOS opens takes everything                         | —                                                                                 | ✔️ | ✔️    |
| EV-05 | A user's app in `/Applications`                               | —                                                                                 | ✔️ | ✔️    |
| EV-06 | The two real copies                                           | —                                                                                 | ✔️ | ✔️    |
| FR-01 | The first open asks, and starts nothing                       | —                                                                                 | ✔️ | ✔️    |
| FR-02 | Skip for now                                                  | —                                                                                 | ✔️ | ✔️    |
| FR-03 | Grant, and let macOS reopen Fresher                           | —                                                                                 | ✔️ | ✔️    |
| FR-04 | Grant, come back, Check again                                 | —                                                                                 | ✔️ | ✔️    |
| FR-05 | Already granted                                               | —                                                                                 | ✔️ | ✔️    |
| FR-06 | A fresh sandbox                                               | —                                                                                 | ✔️ | ✔️    |
| SR-01 | The download opens with no warning | — | ✔️ | ✔️    |
| SR-02 | macOS names the signer | — | ✔️ | ✔️    |
| SR-03 | 0.1.0's settings and cleanups come over once | — | ✔️ | ✔️    |
| SR-04 | Full Disk Access for the new identity | — | ✔️ | ✔️    |
| UP-01 | The page shows the installed version                          | —                                                                                 | ✔️ | ✔️    |
| UP-02 | Open getfresher.app                                           | —                                                                                 | ✔️ | ✔️    |
| UP-03 | The Homebrew command                                          | —                                                                                 | ✔️ | ✔️    |
| UP-04 | The website shows the same version and its date               | —                                                                                 | ✔️ | ✔️    |
| UP-05 | The search finds the page                                     | —                                                                                 | ✔️ | ✔️    |
| SP-01 | The new kinds of old projects in the sandbox | — | — | ✔️ |
| SP-02 | Confirm everything of the new kinds and put it back | — | — | ✔️ |
| SP-03 | A real Mac's old projects, a dry run | — | — | ✔️ |
| SP-04 | A hand-made Python environment is not offered | — | — | ✔️ |
