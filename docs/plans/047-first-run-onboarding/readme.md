# 047 — A first-run onboarding

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** core, engine,
sandbox, app/tauri, app/ui, e2e, docs

From the second tester's feedback on 0.1.0 (the idea [A first-run onboarding](../../ideas/first-run-onboarding.md),
approved by the user on 2026-11-27 as the next plan). The design, with its open questions and agent's calls:
[`00-design.md`](./00-design.md). Builds on plan [006](../006-permissions/readme.md) (the Full Disk Access check, the
access notice, "Reopen Fresher") and takes, in its smallest form, the third screen of the draft
[014](../014-onboarding/readme.md). Branch `feat/047-first-run-onboarding`, squash-merged into `main` once, when plan
03 is done.

## Intent

The second tester (2026-11-27, translated): "I opened it, scanned, and then saw many folders were not scanned; better
if it asked for the permission at once, with an option to skip, so I scan everything right away — a very minimal
onboarding."

## Goals

1. **Asked before the first scan.** On the first open, one screen asks for Full Disk Access, with **Open System
   Settings** and **Skip for now** of equal weight.
2. **Nothing without the user.** The screen scans nothing, starts nothing and adds no read of the disk at start; its
   own check of the permission runs only when the user presses **Check again**.
3. **A grant reaches the scan.** Whether macOS applies the grant at once or only after Fresher reopens, the user ends
   on the Scan screen with Scan ready (never started), seeing every folder.
4. **Shown once.** Any answer (Skip, Open System Settings, Continue) is kept; the screen never comes back. Skipping is a
   full answer: the scan works as today, and the access notice after a scan stays.

## Plans

| #   | Plan                                                   | Status   | Depends on | What                                                                                    |
| --- | ------------------------------------------------------ | -------- | ---------- | --------------------------------------------------------------------------------------- |
| 01  | [The core and the state](./01-core-and-state/readme.md) | ✔️ done        | —          | the first-run answer in the settings, the engine's view of it, the commands, the sandbox |
| 02  | [The screen](./02-ui/readme.md)                         | ✔️ done        | 01         | the mockup (approved first), the state and the routing, the screen and its texts, e2e    |
| 03  | [Docs, test cases and the walk](./03-docs-and-walk/readme.md) | ✔️ done        | 02   | architecture, ideas, deferred, plan 014, testing; FR-01 to FR-06; the walk on a release build |

### Order

```
01/01 ─ 01/02 ─ 01/03 ─ 02/01 ─ 02/02 ─ 02/03 ─ 02/04 ─ 03/01 ─ 03/02
                          └─ the user approves the mockup before 02/02
```

Nine steps, one subagent each, one at a time: 01/02 to 02/04 share `bindings.generated.ts`, and `Cargo.lock`,
`package-lock.json` and the bindings are never merged by hand. 02/01 (the mockup) may be drawn while 01 is built,
but 02/03 builds only from the mockup the user approved. Every step is one commit and leaves the workspace green
(`cargo nextest` of the crates it touches, clippy, fmt, `npm run lint:ts`, the unit tests and the e2e specs it
touches).

## Conclusions

**Done on 2026-11-30, after the user's walk.** The user's word (translated): "everything works well, let's release".

**What was built** (squash-merged as `aea3d1f5`): on the first open, one screen asks for Full Disk Access, with three
promise tiles, **Open System Settings** and **Skip for now** of equal weight, **Check again** (a probe of the system's
permissions only, on a press) and **Continue** to a ready, never started Scan. Nothing scans or reads at start. The
answer is a hidden setting, saved before macOS may quit the app, and the screen never comes back. `npm run dev:fresh`
starts a development app on the real home with a new data folder, and `--pretend-no-access` reports Full Disk Access
off until Check again; both are refused in release builds. The changes from the design and the calls are in the
conclusions of plans [01](./01-core-and-state/readme.md) and [02](./02-ui/readme.md).

**What the walk showed**:

- The FR cases passed; those that need a real grant (FR-01 to FR-05) on a local release build with the grant reset.
- In a development build the grant goes to Terminal (or the editor) that started it, not to Fresher: expected, and
  written in [`first-run.md`](../../test-cases/first-run.md) and the permissions doc; the cases that need a real grant
  run on a release build.
- With Full Disk Access already granted, the screen is skipped and Fresher opens on Scan (FR-05).

Nothing changed after the walk. **Left**: 0.1.0's users without Full Disk Access see the screen once in 0.2.0 (call 3,
taken).
