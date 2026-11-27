# 047 — A first-run onboarding

**Status:** 🔨 in progress (awaiting the user's walk) · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** core, engine,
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
| 01  | [The core and the state](./01-core-and-state/readme.md) | 🔨 in progress | —          | the first-run answer in the settings, the engine's view of it, the commands, the sandbox |
| 02  | [The screen](./02-ui/readme.md)                         | 🔨 in progress | 01         | the mockup (approved first), the state and the routing, the screen and its texts, e2e    |
| 03  | [Docs, test cases and the walk](./03-docs-and-walk/readme.md) | 🔨 in progress | 02   | architecture, ideas, deferred, plan 014, testing; FR-01 to FR-06; the walk on a release build |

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

To be written when plan 03 is done: what was built, what changed from the design, the calls taken while building, and
the user's walk (whether macOS applied the grant at once or only after a reopen, and what its dialog said).
