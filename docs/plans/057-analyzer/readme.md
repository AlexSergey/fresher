# 057 — The analyzer: a report of the whole disk for a tester to send

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** tools, scripts, docs

Drafted on 2026-12-01 and approved by the user the same day, reshaped by their answers: a separate shell script in
`tools/`, not part of the app; stage 1 without root. The design, its decisions and the agent's calls:
[`00-design.md`](./00-design.md). The idea: [Analyzer mode](../../ideas/analyzer-mode.md). Branch
`feat/057-analyzer`, squash-merged into `main` once, when plan 03 is done. Goes before 053–056: the tester's
report may change what 0.3.0 adds.

## Goal

A tester's Mac is full and Fresher freed 5 GB. `bash tools/analyzer/analyze.sh` writes one report of the whole disk
to `~/Downloads`, read-only and without root; the tester sends it by hand; `npm run analysis:read -- <report>` tells
where the space is and which big places Fresher does not know.

## Plans

| #   | Plan                                                  | Status      | Depends on | What                                                          |
| --- | ----------------------------------------------------- | ----------- | ---------- | ------------------------------------------------------------- |
| 01  | [The collector](./01-collector/readme.md)             | ✔️ done    | —          | `analyze.sh`, its fixture, fake tools and tests, `shellcheck` |
| 02  | [The reader](./02-reader/readme.md)                   | ✔️ done    | 01 (format) | `read.ts`, `known-places.txt`, tests, `analysis:read`         |
| 03  | [Docs and the first run](./03-docs-and-run/readme.md) | ✔️ done    | 01, 02     | the repository map and docs; a run on the user's Mac          |

01 and 02 run in parallel once the report format (design, "The report format") is fixed by 01/01's fixture.

## Conclusions

**Done on 2026-12-01, after the tester's report.** Built as designed: `tools/analyzer/analyze.sh` writes one
read-only report without root, `npm run analysis:read` summarises it. Two runs on the user's Mac (with and without
Full Disk Access) and two on the tester's; the reports stay in `NO_COMMIT/analyses/`.

**What the tester's report showed** (macOS 26.5.2, 494 GB disk, 10 GB free, four accounts): the walk found 293 of the
Data volume's 437 GB. The 143 GB left were **other accounts' closed homes**: Storage settings counted "Other Users &
Shared" at 194 GB, of which the walk could read 58 GB. Disk Utility showed **no snapshots** on the Data volume. The
system's own share ("macOS", 49 GB against 28 GB on the user's Mac) was swollen by a pending macOS update (Update
volume 1 GB, Preboot 7 GB larger) and 8.4 GB of swap.

**Fixed on the way:**

- The analyzer listed the snapshots of `/`, which are the sealed system itself, and the reader offered them as where
  the unexplained space "may be". It now lists the walked volume's snapshots; a test keeps `/`'s out.
- Fresher looked for OrbStack's disk at `data.img`; OrbStack names it `data.img.raw` now, so 7.9 GB went unseen. Fixed
  on `main` (`f5721032`); `known-places.txt` follows.

**Where it went:**

- Ideas: [Storage explainer](../../ideas/storage-explainer.md) (what can be told without root: a pending update and
  swap named with the step, no snapshot sizes), [Yours to decide](../../ideas/yours-to-decide.md) ("Needs a step from
  you" gets them), [Other users on the Mac](../../ideas/other-users-on-the-mac.md) (the map's remainder names the
  closed accounts; an admin's scan conflicts with plan [006](../006-permissions/readme.md)).
- Big places Fresher does not claim, already written down elsewhere: iOS simulator runtimes, 16.5 GB in
  `/System/Library/AssetsV2` ([deferred](../../deferred/xcode-simulator-devices.md)); Homebrew's old versions in
  `/opt/homebrew/Cellar`, 7.2 GB ([idea](../../ideas/developer-environment-cleaner.md)). New: Claude's desktop app
  keeps a 10.7 GB virtual machine image (`~/Library/Application Support/Claude/vm_bundles`), a candidate for plan
  [053](../053-ai-assistants-data/readme.md) when it is designed.

**Stage 2 (root) is not built**: the tester could not use `sudo` on a managed Mac, and it was
not needed. Without root, Disk Utility (View → Show APFS Snapshots on the Data volume) gives the snapshots' sizes, and
the script run in each account covers the closed homes.
