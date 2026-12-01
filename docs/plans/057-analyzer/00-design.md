# 057 — Design: the analyzer

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** tools, scripts, docs

## Intent

The user, 2026-12-01 (translated): "One of the testers has a very cluttered Mac. Fresher did not help: it freed only
5 GB, and where the rest of the space went is unclear. Let's make an analyzer: a more advanced scan of the whole
system — which processes hold files and folders, how many users the Mac has, how much each account takes, and
everything else that can help. The result is a big log file saved to `~/Downloads`. I send it to the tester, they run
it and send us the log. We write a script that reads the log, and we see what is wrong on their Mac and what we miss."

Then, the same day: "Make it a separate CLI tool that has nothing to do with the app. In two stages: first a simple one
without root, we see what Fresher may have missed; if we still do not understand, we add root access and think then."
And: "The tester says Largest showed nothing to them, so I am not sure that only files over 1 GB make sense; this has to
be thought through properly."

## Goals

1. `tools/analyzer/analyze.sh`: one Bash script on the tools macOS ships with, run by the tester in Terminal
   (`bash analyze.sh`). It reads, measures and writes one report file to `~/Downloads`; nothing else.
2. The report answers: _the disk says X GB used; where is each part of it?_ — by place (folders and files that are big
   for this disk, however they are made of), and by what is not files at all (snapshots, swap, files held open after
   deletion, other accounts, what could not be read and why).
3. `tools/analyzer/read.ts`: `npm run analysis:read -- <report>` prints a summary, the gaps first, and marks each big
   place Fresher already knows or not.
4. Stage 2 (root) is not built: the report says how much space lies where only root can look; the user decides then.

## Non-goals

- Any part of the app: no flag, no screen, no change to the app's restrictions. The script is not shipped in the app.
- Removing, moving or writing anything but the one report file.
- Sending the report: the tester sends it by hand.
- Root (stage 2), a privileged helper, a password prompt.
- Reading file contents; naming small files.

## Design

### Why a shell script

Every tool it needs is part of macOS (`du`, `df`, `diskutil`, `tmutil`, `lsof`, `dscl`, `sysctl`, `sw_vers`); a script
run by `bash` is not a downloaded program Gatekeeper checks, so nothing is signed; the tester can read it before
running it; stage 2 is `sudo bash analyze.sh`, the same script. Bash 3.2 (the one macOS ships), `set -euo pipefail`,
checked by `shellcheck`.

### What it reads, without root

| Section      | From                                                                    | Why                                                                                      |
| ------------ | ----------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| `meta`       | `sw_vers`, `uname -m`, the script's version, the date, root or not      | which Mac, which run                                                                     |
| `access`     | whether a folder only Full Disk Access opens (`~/Library/Safari`) reads | without it, many folders are unreadable: the report says so                              |
| `df`         | `df -k -l`                                                              | used and free of every local volume                                                      |
| `apfs`       | `diskutil apfs list -plist`, turned into JSON by `plutil`               | every APFS volume, its role and its used space                                           |
| `snapshots`  | `tmutil listlocalsnapshots`, `diskutil apfs listSnapshots` of the walked volume | local snapshots: names and dates (not `/`'s: that is the sealed system)                                                      |
| `vm`         | `sysctl vm.swapusage`, the sizes in `/System/Volumes/VM`                | swap and the sleep image                                                                 |
| `accounts`   | `dscl . -list /Users UniqueID`, each home's owner and readability       | other accounts on the Mac                                                                |
| `held`       | `lsof -nP +L1`                                                          | files deleted while a process still holds them: their space comes back only when it ends |
| `tree`       | one `du -x -k -a` walk of `/System/Volumes/Data`, folded by `awk`       | where the space is, by place                                                             |
| `unreadable` | the walk's errors, folded to the highest unreadable folders             | what was not seen, and why (permission, Full Disk Access)                                |

### The tree: big for this disk, not over a fixed size

Largest showed the tester nothing, so the space is likely not in a few big files: many small files, places outside the
home, or no files at all. The walk lists every file and folder (`du -a`, allocated size, one volume, no link
followed); `awk` keeps:

- every **folder** whose size is at least the threshold, with its size and its **item count** — files, links and empty folders under it (a folder of a million
  small files shows up even if no file in it is big);
- every **file** at least the threshold;
- for each kept folder, the part its kept children do not explain is the reader's "smaller things" line.

The threshold is relative: 0.5 % of the Data volume's used space, at least 200 MB, so a 2 TB disk is not drowned and a
256 GB one still shows a 1.3 GB folder. It can be set: `bash analyze.sh --threshold-mb 100`.

### Privacy

- Only places at least the threshold are named; nothing smaller is listed by name. No file is opened.
- The home folder is written `~`; other accounts' names become `account-1`, `account-2` in every path and in the
  accounts section.
- The script prints, before it starts, what the report holds and where it goes; at the end, the file's path and "read it
  before sending it".
- The report never leaves the Mac by the script.

### The report format

Plain text, so the tester can read it: a header line, then sections `## <name>` with tab-separated rows (the `apfs`
section is the JSON `plutil` wrote). Named `fresher-analysis-<YYYYMMDD-HHMMSS>.txt` in `~/Downloads`; an existing name
is never overwritten. Progress goes to the terminal, never into the report.

### Testable without the real Mac

Every system tool is called by its absolute path, from a folder that defaults to the system's own and that the test sets
(`ANALYZE_BIN`); the walked root (`ANALYZE_ROOT`), the home (`HOME`), the output folder (`ANALYZE_OUT`) and the clock
(`ANALYZE_NOW`) are injected. The tests run the script on a temporary fixture tree with fake tools that print fixed
outputs, and compare the report to the expected one. They never read the real home.

### The reader

`tools/analyzer/read.ts` (Node, no dependency, the repository's TypeScript rules):

1. **The reconciliation:** the Data volume's used space; the walk's sum; the rest split into snapshots, held deleted
   files, unreadable places (by reason), other accounts, and what is still unexplained.
2. **The biggest places**, each marked _Fresher knows_ or _unknown_, from `tools/analyzer/known-places.txt` (path
   patterns of the places Fresher's modules look at, kept by hand next to `docs/categories/`).
3. **Many small files:** folders with the most files.
4. **Held deleted files**, **snapshots**, **accounts**, **what Full Disk Access would open**.

Received reports go to `NO_COMMIT/analyses/`, never committed.

## Plans

| #   | Plan                                                  | What                                                              |
| --- | ----------------------------------------------------- | ----------------------------------------------------------------- |
| 01  | [The collector](./01-collector/readme.md)             | `analyze.sh`, its fixture, fake tools and tests, `shellcheck`     |
| 02  | [The reader](./02-reader/readme.md)                   | `read.ts`, `known-places.txt`, its tests, `npm run analysis:read` |
| 03  | [Docs and the first run](./03-docs-and-run/readme.md) | the repository map, the docs, a run on the user's Mac             |

## Open questions

None.

## Decisions

The user, 2026-12-01 (translated):

1. **A separate CLI tool, not part of the app**, in the repository's `tools/`, with this plan.
2. **A shell script**, not a Rust binary.
3. **Two stages**: first without root; root only if the first report does not explain the space.
4. **No fixed 1 GB threshold**: the tester's Largest showed nothing, so the report must catch space made of many small
   files and space that is not files.

## Agent's calls (to check)

1. **The threshold is 0.5 % of used space, at least 200 MB**, with `--threshold-mb` to change it.
2. **Item counts per folder** come from the same `du -a` walk, folded by `awk`: one walk, no second pass.
3. **Other accounts' names are replaced** by `account-N`; the home by `~`.
4. **Plain text with tab-separated sections**, not JSON: Bash writes it safely and the tester can read it.
5. **`known-places.txt` kept by hand**, not parsed from the catalogue: the catalogue names places in prose.
6. **The tester gives Terminal Full Disk Access** before running it, as the script's first lines say; without it the
   report still runs and names what it could not read.
7. **`shellcheck` joins the hooks** for `*.sh` (already installed, recorded in `docs/dependencies.md`).
