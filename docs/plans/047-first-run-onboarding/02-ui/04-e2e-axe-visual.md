# 047/02/04 — e2e, axe and visual

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** app/ui, e2e

The first-run flows in the browser against the mock, their accessibility, their keys and their baselines. The
design: [`../00-design.md`](../00-design.md), "Tests" and section 8.

## Read first

02/02 and 02/03's commits; `app/ui/e2e/core-mock.ts` (the scripts, `agreement?: AgreementScript` ~219-232) and
`app/ui/e2e/support/agreement-mock.ts` (the model of a script); `app/ui/e2e/{axe,keyboard,visual,gallery}.spec.ts`;
`app/ui/e2e/scan.spec.ts` (how a spec asserts that no scan started).

## Files

- `app/ui/e2e/support/onboarding-mock.ts` (new) — the script `{ onboarding?: 'answered' | 'due'; probe?: 'denied' |
  'granted' }`, default `answered` and `denied`: `get_onboarding` (answers `{ due: script === 'due' && start all-files !== 'granted' }`, so a granted world opens on
  Scan: the mock states only what the core can produce), `answer_onboarding` (counted), and
  `probe_system_access` (answers the script's state for `all-files` and, when the stated state changes, sends
  `access-changed` through `CLEANUP_HOOKS.send`, as the core's probe publishes it); `open_access_settings` and `relaunch` counted.
- `app/ui/e2e/core-mock.ts` — the script wired in; every existing spec unchanged (default `answered`).
- `app/ui/e2e/onboarding.spec.ts` (new) — `negative`: `an answered world opens on Scan`, `a granted world opens on
  Scan`, `the first-run screen starts no scan` (`start_scan` never called, also after Skip), `Escape leaves the
  screen as it is`; `positive`: `Skip for now lands on Scan with Scan ready and answers once`, `Open System Settings
  then Check again granted shows On and Continue lands on Scan`, `Check again denied offers Reopen Fresher`, `Open
  System Settings answers once and opens the all-files pane`.
- `app/ui/e2e/axe.spec.ts` — the four states.
- `app/ui/e2e/keyboard.spec.ts` — Tab order (Asking: Open System Settings, Skip for now; Waiting: Check again, Open
  System Settings, Skip for now); Enter on a focused button presses it; no button is pressed by Enter on the heading.
- `app/ui/e2e/visual.spec.ts` — `first-run-asking.png`, `first-run-waiting.png`, `first-run-not-yet.png`,
  `first-run-on.png` (chromium and webkit); no other baseline changes (the default script is `answered`).
- `app/ui/e2e/gallery.spec.ts` — no spec code: it iterates every story, so the four stories of `FirstRunCard` (02/03)
  get their baselines here, taken now.

## Interfaces produced

- None (checks).

## Tests (negatives first)

As listed, negatives first in each spec.

## Checks

- `npx playwright test e2e/onboarding.spec.ts e2e/axe.spec.ts e2e/keyboard.spec.ts e2e/visual.spec.ts e2e/gallery.spec.ts`
- the other specs' baselines unchanged (`npx playwright test e2e/visual.spec.ts` passes without an update)
- `npm run lint:ts`

Commit: `test(e2e): the first-run screen`.
