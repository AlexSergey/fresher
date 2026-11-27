# 047/02/03 — The screen

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** app/ui

The first-run screen as the approved mockup draws it: Asking, Waiting, Not yet and On, their texts and actions. The
design: [`../00-design.md`](../00-design.md), section 3; agent's calls 6 and 7.

## Read first

02/01's drawn mockup (approved at the walk) and 02/02's commit; `app/ui/src/product/permission-card/` (the access card: its texts and its
"never the default action"); `app/ui/src/screens/permission/permissions-group.tsx` (how Check again, Open System
Settings and Reopen Fresher are called there); `app/ui/src/design/` (the surface, the button, the tile and icon
primitives the scan screen's tiles use); `app/ui/src/locales/en.json` (`ui.coverage.*`, `ui.permissions.check-again`);
`scripts/check-texts.ts` (what the texts' guard asks).

## Files

- `app/ui/src/product/first-run-card/` (new) — `FirstRunCard`, presentational: props `state: 'asking' | 'waiting' |
  'not-yet' | 'on'` and one callback per action (`onOpenSettings`, `onSkip`, `onCheckAgain`, `onReopen`,
  `onContinue`); the heading, the body, the tiles (Asking) or the steps (Waiting, Not yet), the actions; no
  `invoke`, no store. Its `.module.css` from the mockup; its `.stories.tsx` with the four states (the gallery).
- `app/ui/src/screens/onboarding/onboarding-screen.tsx` (new) — the screen: derives the state from the store
  (`access` all-files `granted` → `on`; else `fullDiskSettingsOpened` false → `asking`; else the local `checked`
  → `not-yet`, otherwise `waiting`), wires the actions: Open System Settings → `openFirstRunSettings`; Skip for now
  and Continue → `answerFirstRun`; Check again → `probeSystemAccess()` and nothing dispatched from its answer (`access-loaded` is ignored
  once access is known, reduce.ts:313-315: the store learns the change from the `access-changed` event the probe
  publishes, as `permissions-group`'s Check again does), then `checked = true` after the promise settles; Reopen Fresher → `relaunch()`. It calls `requestAccess(store)` on mount (an answer from
  memory). The heading takes the focus on mount.
- `app/ui/src/screens/app-frame.tsx` — the placeholder of 02/02 replaced by `OnboardingScreen`.
- `app/ui/src/locales/en.json` — `ui.first-run.*` (`asking.title` already added by 02/02; `skip` is a sentence kind in `scripts/check-texts.ts`, so the
  key is `skip-for-now`): `asking.title`, `asking.lead`, `tile.names.{title,text}`,
  `tile.local.{title,text}`, `tile.you.{title,text}`, `later`, `skip-for-now`, `waiting.title`, `step.find`, `step.turn-on`,
  `step.come-back`, `not-yet` ("Not on yet.", followed by the existing `ui.coverage.reopen.text`, "If you turned it
  on, Fresher sees it after it reopens.", reused not copied), `on.title`, `on.text`, `continue`; the existing `ui.coverage.open-settings`,
  `ui.coverage.reopen` and `ui.permissions.check-again` are reused, not copied. Words as the drawn mockup.

## Interfaces produced

- `FirstRunCard` and its stories for 02/04's gallery and visual checks.

## Tests (negatives first)

- `product/first-run-card/first-run-card.test.tsx` — `negative`: `Asking has no Check again and no Reopen Fresher`,
  `Waiting has no Reopen Fresher`, `On has no Skip for now`, `no action is the default` (no `type="submit"`, no
  autofocus on a button); `positive`: each state's heading and texts, the tiles in Asking as a list, each button
  calls its callback once.
- `screens/onboarding/onboarding-screen.test.tsx` — `negative`: `the screen probes nothing on mount`
  (`probeSystemAccess` and `refreshAccess` not called), `Skip starts no scan`, `a granted status after Check again
  needs Continue to leave`; `positive`: `Open System Settings shows Waiting`, `Check again denied shows Not yet with
  Reopen Fresher`, `Check again granted shows On`, `an access-changed to granted shows On` (the test pushes the event; `Check again granted shows On` does the same), `Continue lands on Scan
  with Scan ready`, `the heading has the focus`.

## Checks

- `npx vitest run src/product/first-run-card src/screens/onboarding src/screens/app-frame.test.tsx`
- `npm run lint:ts`, `npm run check:texts`

Commit: `feat(ui): the first-run screen asks for Full Disk Access`.
