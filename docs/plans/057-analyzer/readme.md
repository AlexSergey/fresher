# 057 — The analyzer: a report of the whole disk for a tester to send

**Status:** 📝 draft · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** core, macos, system, engine, app/tauri,
app/ui, scripts, ci, e2e, docs

A one-file draft: the design in short, with the recommended decisions taken as agent's calls. Plans, steps and
`00-design.md` are written when the draft is approved.

## Intent

The user, 2026-12-01 (translated): "One of the testers has a very cluttered Mac. Fresher did not help: it freed
only 5 GB, and where the rest of the space went is unclear. Let's make an analyzer mode: a special build of the app
with an Analyze button in the sidebar. A more advanced scan: it scans the whole system, looks at which processes hold
files and folders, how many users the Mac has, how much each account takes, and everything else that can help. The
result is a big log file saved to `~/Downloads` by default. I send the tester the build, they run the scan and send us
the log. We write a script that reads the log, and we see what is wrong on their Mac and what we miss."

The idea: [Analyzer mode](../../ideas/analyzer-mode.md).

## Goals

1. **A flag, not a fork.** `flags.toml` gets `analyzer` (`shown` / `hidden`): hidden in a release, shown in a
   development build. The special build is the release build with `FRESHER_FLAGS=analyzer=shown`, signed and
   notarized by the release workflow, so the tester opens it with no warning.
2. **The Analyze screen** in the sidebar, only while the flag is shown: what the report holds and what it never holds,
   one button **Analyze the disk**, progress with Cancel, then the file's name with **Show in Finder**.
3. **One report file**, `~/Downloads/fresher-analysis-<date>-<time>.json`, readable by eye and by the script. It
   answers one question: *the disk says X GB used; where is every gigabyte, and which of them did Fresher's scan not
   explain?*
4. **A reader script**, `npm run analysis:read -- <file>`: a plain-text summary that puts the gaps first.
5. **Read-only, local, on a press.** The analyzer writes one new file and nothing else; it removes nothing, runs no
   elevated command, makes no network request, and starts only when the user presses the button.

## What the report holds

- **The build and the Mac:** Fresher's version and flags, the macOS version, the chip family, whether Full Disk Access
  is granted, how long each part took.
- **Volumes:** every mounted volume and every APFS volume of the start-up container (System, Data, Preboot, Recovery,
  VM, Update): role, capacity, used, free, purgeable. The local snapshots (`tmutil listlocalsnapshots /`): names and
  dates; their space is the container's used minus its volumes' sum, named as such.
- **The whole Data volume, by place:** a walk of `/System/Volumes/Data` that follows no link and never leaves the
  volume. Written as a tree of folders: every folder of 1 GB or more down to depth 10, its size, its item count, and
  whether part of it could not be read (and why: Full Disk Access, another owner, a system-only folder). Files of
  1 GB or more by name. Smaller things are summed into their parent, never listed.
- **The reconciliation:** the Data volume's used space against the walk's sum: the gap is what the walk could not
  read (by reason) plus what the volume holds outside any file (snapshots, purgeable, the APFS bookkeeping).
- **Fresher's own scan:** the scan's categories with their sizes, the left-outs with their reasons and what it could
  not look at, so the script can lay the scan over the tree and show the big folders no category claims.
- **Accounts:** every account with a home folder (uid 500 or more), whether its home is readable, its size when it is,
  the shared folder `/Users/Shared`. The home of another account is not readable without administrator rights: its
  size is the part of the gap the report names "other accounts".
- **Files held open:** the current user's processes that hold a file of 100 MB or more (the process's name and the
  file's size), and every file held open after it was deleted (no link left on the disk; its space comes back only
  when the process ends) — the same process table the cleaner already reads. Processes of other users cannot be seen
  without administrator rights; the report says how many were not seen.
- **Known heavy places** the walk already covers, named for the script: swap files and the sleep image, iOS device
  backups, the Photos and Mail libraries, iCloud Drive's local copies, Docker's and the simulators' disk images, the
  user's Trash, `/private/var/folders`, `/Library/Caches`, `/Library/Developer`.

## Non-goals

- Removing anything from the Analyze screen; an action on a finding is Scan's, Largest's and Review's.
- Sending the report: the tester sends it by hand; the app has no network (privacy restriction).
- Administrator rights to read other accounts or system-only folders: the report names what it could not read.
- File contents, file names below 1 GB, the names of the processes that hold small files.
- The analyzer in a public release: the flag stays hidden there; showing it to everyone is a later decision.

## Design

- **Core:** `AnalysisReport` (serde), its parts as above, and the port calls it needs: the volume facts of plan 012,
  the APFS container's volumes and the local snapshots (new, read through `/usr/sbin/diskutil apfs list -plist` and
  `/usr/bin/tmutil` by absolute path), the accounts (the `/Users` folders and their owners), the open files (the
  `OpenFiles` port gains the deleted-but-held files and the sizes).
- **Engine:** `analyze(roots, cancel)` builds the report: the walk through the existing `DiskWalk` port on an injected
  root (tests run on fixture trees), the tree folded to the 1 GB threshold, the last scan laid beside it (no new scan
  is started by the report: if none was made, the report says so).
- **Shell:** the command `analyze_disk` and its progress events; the file is written by the shell into the
  `Downloads` folder macOS names for the user, under a temporary name, then renamed; an existing name gets a
  ` (2)` suffix, never overwritten.
- **UI:** the screen from `AppInfo.flags.analyzer`; the strings in `en.json`; the e2e mock answers with a small report.
- **Reader:** `scripts/analysis-read.ts` (Node, no dependency): the reconciliation, the gaps by reason, the ten
  biggest folders no category claims, the deleted-but-held files, other accounts, snapshots. Tests on a fixture report.
  Received reports are kept in `NO_COMMIT/analyses/`, never committed.
- **The special build:** the release workflow's manual run gets an input `flags` (empty by default); a run with
  `analyzer=shown` signs and notarizes as usual and keeps the disk image as the run's artifact, never as a release.
  The image is named `Fresher-<version>-analyzer.dmg`.
- **Privacy, written into `restrictions/privacy.md`:** what the report holds (paths of big folders, in `~` form for the
  user's home; sizes; volume facts; names of processes holding big files) and that it never leaves the Mac by the
  app. The screen says the same before the button, so the tester knows what they send.

## Plans (after approval)

| #   | Plan                    | What                                                                                          |
| --- | ----------------------- | --------------------------------------------------------------------------------------------- |
| 01  | The report in the core  | `AnalysisReport`, the new port calls and their macOS adapters, the engine's `analyze`; tests  |
| 02  | The screen and the flag | `analyzer` in `flags.toml`, the command, the file, the Analyze screen, e2e, the privacy rule  |
| 03  | The reader and the build | `analysis:read` with its fixture, the workflow's `flags` input, docs, a run on the user's Mac |

## Ideas this touches

[Analyzer mode](../../ideas/analyzer-mode.md) (becomes this plan), [System Data Analyzer](../../ideas/system-data-analyzer.md)
(snapshots listed with dates), [Other users on the Mac](../../ideas/other-users-on-the-mac.md) (their space named, not
read), [Storage leak detector](../../ideas/storage-leak-detector.md) (files held after deletion).

## Decisions

None yet.

## Agent's calls (to check)

1. **A flag of `flags.toml`, not a separate app.** The special build has the same app id: it is 0.2.0's Fresher plus
   one screen, installed over it, and the next release replaces it.
2. **Signed and notarized by the release workflow** (a manual run with the `flags` input), so the tester gets no
   Gatekeeper warning; the image is a run artifact, not a published release.
3. **JSON, one file**, pretty-printed: the tester can open and read it before sending; the script reads it.
4. **Paths of big folders are kept** (in `~` form), because "what is this 40 GB folder" is the whole point; nothing
   under 1 GB is named, no file content is read. The screen says this before the button.
5. **The report reuses the last scan, it does not start one**; the screen asks to scan first when there is none.
6. **Thresholds:** folders of 1 GB or more down to depth 10, files of 1 GB or more, open files of 100 MB or more.
7. **No administrator rights**, consistent with the restriction: other accounts and system-only folders are named and
   measured from the gap, not read.
8. **The plan goes before 053–056**, since the tester's report may change what 0.3.0 adds.

## Conclusions

Not written yet.
