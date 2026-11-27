# 047/03/01 — Docs and test cases

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** docs

Every doc the plan touched, updated, and the cases only a person can see. The design:
[`../00-design.md`](../00-design.md), sections 1 to 8.

## Read first

Every commit of the branch; `docs/architecture/README.md` (the commands list ~195, the UI's start ~696) and
`docs/architecture/permissions.md` ("When macOS may prompt", "The places and the probes", the shell's line 54);
`docs/testing.md` ("Sandboxes", the demo header ~1029); `docs/ideas/{README,first-run-onboarding}.md` (how a taken
idea is marked); `docs/deferred/{README,tester-feedback-0.1.0}.md`; `docs/plans/014-onboarding/readme.md`;
`docs/test-cases/{README,sandbox-cleanup}.md` (the shape of a case file); `docs/manual-testing.md`.

## Files

- `docs/architecture/README.md` — the commands: `get_onboarding` (a read of memory), `answer_onboarding` (an
  action; `SettingsReadOnly` on a file not `Loaded`) and `probe_system_access` (the system's permissions only, no
  tool); the hidden key `core.onboarding.answered` (`SettingGroup::FirstRun`), written only by
  `Engine::answer_onboarding`, kept by a reset; the UI's start: the frame shows the first-run screen while it is due.
- `docs/architecture/permissions.md` — the first-run screen is one more place that offers Full Disk Access, before
  the first scan; it adds no check at start; its Check again is the focus's check; the shell's line gains
  `probe_system_access`; "When macOS may prompt" unchanged (the screen raises no prompt). What the walk found about
  the relaunch (03/02) is written into "The places and the probes" there.
- `docs/testing.md` — "Sandboxes": a fresh sandbox opens on the first-run screen (the header's sentence); a case's
  `[settings]` cannot name `core.onboarding.answered`; the demo header's `onboarding = "shown" | "answered"`
  (default `answered`).
- `docs/ideas/first-run-onboarding.md` and `docs/ideas/README.md` — taken by plan 047, as the README marks a taken
  idea; the open question of the idea ("whether it can be reached again") answered: no, Settings → Permissions.
- `docs/deferred/tester-feedback-0.1.0.md` — the second tester's point 3 is taken by plan 047 and leaves the file;
  the first tester's point 1 (the remove step) stays, unchanged.
- `docs/plans/014-onboarding/readme.md` — a line under "Design": its "What it may see" screen is built, in its
  smallest form, by plan 047; its agent's call 7 (the agreement at the end of the first run) is not taken by 047
  (047's design, section 6). 014 stays a draft.
- `docs/test-cases/first-run.md` (new) — setup: a local release build of the branch ([`../../../release.md`](../../../release.md)),
  Full Disk Access reset with `tccutil reset SystemPolicyAllFiles <bundle id>`, the settings file moved aside (and put
  back after); FR-06 in a sandbox. The cases:
  - **FR-01 The first open asks, and starts nothing**: the window shows "Give Fresher Full Disk Access" with Open
    System Settings and Skip for now, no sidebar; no scan starts; no prompt of macOS appears.
  - **FR-02 Skip for now**: Scan with Scan ready, not started; quit and open again: Scan, not the screen; a scan
    shows the access notice "Fresher cannot see every folder", as in 0.1.0.
  - **FR-03 Grant, and let macOS reopen Fresher**: Open System Settings opens Full Disk Access; Fresher is in the
    list; turning it on, macOS's offer to quit and reopen is accepted; Fresher opens on Scan with Scan ready; the
    scan shows no access notice; Settings → Permissions says Full Disk Access is on. The words of macOS's dialog are
    written down.
  - **FR-04 Grant, come back, Check again**: macOS's offer declined ("Later"); back in Fresher, Check again shows
    either "Full Disk Access is on" (Continue → Scan) or "Not on yet" with Reopen Fresher, which reopens Fresher on
    Scan; which one happened is written down.
  - **FR-05 Already granted**: with Full Disk Access on and the settings file moved aside, Fresher opens on Scan.
  - **FR-06 A fresh sandbox** (`npm run dev:sandbox -- trial`): it opens on the screen; Skip for now goes on; the
    scan finds the trial's items as its `EXPECTED.md` says.
- `docs/test-cases/README.md` — the file's row in "Files"; rows FR-01 to FR-06 in "Results", "—" under 0.1.0, empty
  under 0.2.0.

## Interfaces produced

- The cases 03/02's walk runs and the 0.2.0 release runs again.

## Tests

None (documentation). Each case is checked against the e2e specs of 02/04 and the sandbox's header, so a case asks
nothing the app does not do.

## Checks

- `npm run check:readme`, `npx prettier --check docs`
- `npm run check:typos`

Commit: `docs(docs): the first-run screen`.
