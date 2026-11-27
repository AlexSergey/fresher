# 047/02/02 — The state and the routing

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** app/ui

The store learns whether the first-run screen is due, the frame shows it instead of the shell while it is, and an
answer lands on Scan with Scan ready. The design: [`../00-design.md`](../00-design.md), sections 4 and 5; agent's
call 11.

## Read first

01/02's commit; `app/ui/src/state/reduce.ts` (the actions, `fullDiskSettingsOpened`, the agreement's slice
`state/agreement.ts`); `app/ui/src/state/connect.ts` (`connectCore`, `requestAccess`); `app/ui/src/state/navigation.ts`
(`START`); `app/ui/src/screens/app-frame.tsx` (what renders once the dictionary is loaded); `app/ui/src/app.test.tsx`
and `screens/app-frame.test.tsx`; `app/ui/src/test/` (the fake core the unit tests use).

## Files

- `app/ui/src/state/onboarding.ts` (new) — `type OnboardingState = 'hidden' | 'loading' | 'shown'`, its actions
  (`onboarding-loaded` with the core's `OnboardingView`, `onboarding-failed`, `onboarding-answered`) and
  `reduceOnboarding`; the slice is `'loading'` at start.
- `app/ui/src/state/reduce.ts` — the slice in `CoreState` and its actions routed to `reduceOnboarding`.
- `app/ui/src/state/connect.ts` — `connectCore` asks `getOnboarding()` beside the agreement: `due` → `shown`,
  otherwise `hidden`; a failure → `hidden` through `onboarding-failed` only, never `failed(store)`, no toast: `failureOf` makes an
  unanswered command `unreachable`, and the frame would show its unreachable error state (the screen never blocks
  the app).
- `app/ui/src/state/onboarding-actions.ts` (new) — `answerFirstRun(store, navigation)`: dispatches
  `onboarding-answered`, navigates to `{ kind: 'scan' }`, then calls `answerOnboarding()`, whose refusal is swallowed
  (the design's agent's call 4); and `openFirstRunSettings(store)`: calls `answerOnboarding()` first and swallows its
  refusal (the answer must be saved before macOS can quit the app, and a read-only file must not toast here), then
  dispatches `full-disk-settings-opened` and calls `openAccessSettings({ kind: 'all-files' })` with the usual `failed`
  toast (the store stays `shown`: the user is still on the screen). No `startScan` anywhere here.
- `app/ui/src/screens/app-frame.tsx` — once the dictionary is loaded and the slice is not `loading`: the onboarding
  screen while `shown` (in this step a placeholder component whose heading is `t('ui.first-run.asking.title')`, replaced by 02/03), otherwise
  the shell as today. The build banner shows in both.
- `app/ui/src/locales/en.json` — `ui.first-run.asking.title`, added here and reused by 02/03: no English is
  hard-coded, and `i18n/chrome-keys.test.ts` needs every key named literally.

## Interfaces produced

- `useCore((state) => state.onboarding)`, `answerFirstRun`, `openFirstRunSettings` for 02/03.

## Tests (negatives first)

- `state/onboarding.test.ts` — `negative`: `a failed ask hides the screen`, `an answered first run hides it`,
  `not due hides it`; `positive`: `due shows it`, `answering hides it and stays hidden after another load`.
- `state/onboarding-actions.test.ts` — `negative`: `answering starts no scan`, `a refused answer shows no toast and
  still lands on Scan`; `positive`: `Skip lands on Scan`, `Open System Settings marks the settings opened, opens the
  all-files pane and answers once`.
- `screens/app-frame.test.tsx` — `negative`: `nothing renders while the first run is loading`, `no sidebar while the
  first-run screen shows`; `positive`: `the first-run screen shows when due`, `the shell shows when not due`.

## Checks

- `npx vitest run src/state src/screens/app-frame.test.tsx src/app.test.tsx`, then the whole `npx vitest run` once:
  the frame's new gate (nothing while `loading`) touches every test that renders App or AppFrame
- `npm run lint:ts`

Commit: `feat(ui): the first-run screen's state and the frame that shows it`.
