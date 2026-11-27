# The user's review of 2026-11-27: the first-run screen

**Agreed:** 2026-11-27, by the user's delegation (the user was away while plan 047 was built and left the walk for
later) · **Due at:** the user's next session

## What is postponed

The walk of plan [047](../plans/047-first-run-onboarding/readme.md), step
[03/02](../plans/047-first-run-onboarding/03-docs-and-walk/02-walk.md). Steps 01/01 to 03/01 are built on
`feat/047-first-run-onboarding` and reviewed; the mockup and its tiles were approved by the user on 2026-11-27. The
branch is not merged until the walk passes and the conclusions are written. When the user has looked at a section,
it is removed, and the file and its row with the last one.

## The walk

The cases FR-01 to FR-06 of [`../test-cases/first-run.md`](../test-cases/first-run.md), as step 03/02 orders them:

1. `npm run dev:sandbox -- trial`: FR-06.
2. A local release build of the branch (`npm run build`), with Full Disk Access reset for Fresher
   (`tccutil reset SystemPolicyAllFiles <bundle id>`) and the settings file moved aside, kept to be put back: FR-01,
   FR-02.
3. The settings file moved aside again: FR-03 (macOS reopens Fresher).
4. Full Disk Access reset and the settings file moved aside again: FR-04 (Check again, then Reopen Fresher if asked).
5. Full Disk Access left on, the settings file moved aside: FR-05.
6. The user's own settings file put back: Fresher opens as before.

Write down whether macOS applied the grant without a relaunch, the words of its dialog, whether the pane opened at
Full Disk Access, and whether Fresher was listed there before it was added.

## Rulings worth a second look

These calls were taken while building, without the user:

- **The tiles.** The screen's body is three tiles ("Only names and sizes", "Nothing leaves your Mac", "Nothing goes
  without you"), as the approved mockup draws them. Look at them on the real window; the text-only form is the
  fallback.
- **The focus re-check is kept.** Coming back from System Settings, the window's focus check may turn the screen to
  "Full Disk Access is on" before Check again is pressed. The screen still moves on only on Continue.
- **0.1.0's users see it once.** A 0.1.0 user without Full Disk Access has no answer, so 0.2.0 shows them the screen
  once.
- **Check again runs no tool.** It calls `probe_system_access` (the system's permissions only, as the focus does),
  not `refresh_access`, which also runs every module's tool check. The store takes the probe's answer whether its
  `access-changed` event comes before it, after it or not at all.
- **The live region.** "Not on yet." is spoken through the app's Announcer (the live region the app always holds), so
  a second denied Check again is heard too.
- **WebKit's click focus.** In WebKit a mouse click does not move the focus to the button; the e2e specs test the
  keyboard path.
- **New design tokens.** Four primitive colours (`--blue-400-a28`, `--violet-400-a28`, `--pink-400-a28`,
  `--iris-400-a14`, from the first-run mockup) and five semantic ones were added for the CSS guard.
- **Fresher in the Full Disk Access list.** macOS may not list Fresher under Full Disk Access before it asked for
  anything; FR-03 and FR-04 say to write down which and to add it with **+** if it is missing. The screen's step
  `ui.first-run.step.find` ("Find Fresher under Full Disk Access.") assumes it is listed: if it is not, the step's
  words are a finding for the walk.

## After the walk

Write the conclusions of every level of plan 047 and set the statuses to done. Then run `npm run pre-push`,
squash-merge into `main`, and run `cargo clean`.
