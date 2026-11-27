# 047/02 — The screen

**Status:** 🔨 in progress · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** app/ui, e2e, docs

The first-run screen: its mockup first (drawn first; approved by the user on 2026-11-27, the tiles form), then the store's state and the frame's routing, the
screen with its four states and its texts, and its e2e, axe, keyboard and visual checks. The UI decides nothing:
whether the screen is due and the permission's state come from the core. The design:
[`../00-design.md`](../00-design.md), sections 3 and 5; agent's calls 6, 7 and 11.

## Steps

| #   | Step                                                  | Status   | Shared files |
| --- | ----------------------------------------------------- | -------- | ------------ |
| 01  | [The mockup](./01-mockup.md)                          | ✔️ done | `docs/mockups/0.2.0/first-run.dc.html` (new), `docs/mockups/README.md` |
| 02  | [The state and the routing](./02-state-and-routing.md) | ✔️ done | `app/ui/src/state/{reduce,connect}.ts`, `app/ui/src/state/onboarding.ts` (new), `app/ui/src/screens/app-frame.tsx` |
| 03  | [The screen](./03-onboarding-screen.md)               | ✔️ done | `app/ui/src/screens/onboarding/` (new), `app/ui/src/product/first-run-card/` (new), `app/ui/src/locales/en.json` |
| 04  | [e2e, axe and visual](./04-e2e-axe-visual.md)         | ✔️ done | `app/ui/e2e/onboarding.spec.ts` (new), `app/ui/e2e/{axe,keyboard,visual,gallery}.spec.ts`, `app/ui/e2e/support/onboarding-mock.ts` (new), `app/ui/e2e/core-mock.ts` |

01 first; the user approves it before 03 starts. 02 may run while the mockup waits (it renders a placeholder screen
that 03 replaces), then 03, then 04, one at a time.

## Conclusions

Built in four steps, each one commit; the user's walk is plan 03's.

- **The mockup** (`docs/mockups/0.2.0/first-run.dc.html`): five frames, dark and a light sketch, Asking with the
  tiles and text only. The user delegated and was away, so the screen was built with the tiles at once; the user
  approved the published mockup on 2026-11-27 ("good"), and the tiles form stays.
- **The state and the frame**: the store's `onboarding` (`loading`, `shown`, `hidden`); `connectCore` asks
  `get_onboarding` and a failed ask dispatches `onboarding-failed` (the screen hides), never `failed`, which would
  show the core as unreachable. The frame renders nothing while `loading`, the screen while `shown`, and an
  unreachable core's error state over both. Open System Settings answers first and swallows a refused answer, then
  opens the pane, so macOS's quit and reopen comes back on Scan; the Waiting state therefore shows one round trip
  after the press.
- **The screen**: Asking, Waiting, Not yet and On as the mockup draws them. Check again calls `probe_system_access`
  and the store learns a change from the `access-changed` event it publishes (not an `access-loaded`, which the
  reducer ignores once access is known). The keys follow the text check: `ui.first-run.skip-for-now` (`skip` is a
  sentence kind) and `ui.first-run.not-yet` followed by the reused `ui.coverage.reopen.text`. Every Not yet is said
  through the app's Announcer (the live region the app always holds), so a second denied Check again is heard too.
- **New design pieces**: four primitive tokens and five semantic ones (the tiles' hairlines at 28 %, the steps'
  chips, the centred rule; the tiles reuse the disk's `--part-*` colours), and the `MonitorCheck` icon.
- **e2e**: `onboarding.spec.ts` against `support/onboarding-mock.ts` (answered by default, so no other spec changed;
  due only in a world the core can produce), axe on every state, the keys, baselines of the four states in WebKit and
  Chromium, four gallery stories and a focus baseline.
- **Known edges**: WebKit does not focus a button on a mouse click, so the focus after a click is not asserted there
  (the keyboard path is); the Not yet baseline was taken with the pointer's hover colour on a button; the tiles'
  icons are 20 px where the mockup draws 18; the steps' connector sits at a fixed `top: 30px`. The gallery baseline
  of Browse's folder row (`OwnItemRow/folder`, stale since plan 044 changed its text) was taken again in 03/01.
