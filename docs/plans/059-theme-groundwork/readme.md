# 059 — Groundwork for themes

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-04 · **Modules:** app/ui, docs

Approved as this one file (the user, 2026-12-04): the work is small enough that this file is its design and its one
step; no `00-design.md` and no plan folders.

## Intent

The user plans themes for later, and a theme is not only a new set of colours: it may bring components that look
different. The user (2026-12-04): lay the groundwork in the architecture now, "while we have not run far", and keep it
to what is enough for now. No theme, no switch and no engine for swapping components is built.

What is there today (checked 2026-12-04): the UI's layers are already apart (the core computes, `state/` and the
screens' hooks hold the logic, `product/` and `design/` only render, and ESLint keeps the boundaries). No component
style holds a raw colour: every colour goes through the semantic tokens of `design/tokens/semantic.css`, which take
their values from the palette in `primitive.css`. What is left: three component styles read the palette directly
(`design/layout/tile/tile.module.css`, `design/brand/logo-mark.module.css`,
`product/first-run-card/first-run-card.module.css`), 18 corner radii are written in pixels, `color-scheme: dark` sits
in `:root`, the contrast test checks one set of values, and none of it is enforced.

## Goals

1. **A place for a theme**: the root element carries `data-theme="graphite"`, today's look under its name; a later
   theme is a second block of the same semantic tokens.
2. **Components use only semantic tokens**: no palette token, no raw colour and no raw radius in a component's style,
   checked by a test, so a theme can never miss a place.
3. **The contrast test runs over every theme block**, so a new theme meets the same bars on the day it is added.
4. **Props say what, not how**: a written rule that a `design/` component's props describe meaning (`tone`,
   `variant`, `level`), never a look (`color`, `radius` in pixels). Then a theme can redraw a component without
   touching its callers.
5. **The idea is recorded**: [Themes](../../ideas/themes.md), with the seams named for when a theme changes the form
   of data, not only its colours.

## Non-goals

- A light theme or any second theme, a setting, a menu or following the system's appearance.
- A registry, context or switch that picks components per theme: built when the first theme that changes a form is
  designed, at the one or two places it needs.
- Any visible change: the app looks the same, pixel for pixel (the e2e gallery screenshots do not change).

## Design

- `design/tokens/semantic.css`: today's values stay on `:root` as the default and are the "graphite" theme; a theme
  block is `:root[data-theme='<name>']` holding the same token names. `index.html` sets `data-theme="graphite"`.
- The three palette reads become semantic tokens (new ones only if no existing token means the same).
- The raw radii: a value on the scale (4/6/10/14/20) takes the scale's token; a value off it (2, 3, 5, 9, 12, 18)
  gets a named semantic token for what it is (for example `--radius-card: 18px` for the disk card, the scanning card
  and Review's summary), so nothing moves.
- A test beside the contrast test, `design/tokens/usage.test.ts`: every `*.module.css` under `src/` outside
  `design/tokens/` holds no hex colour, no colour function (`rgb`, `rgba`, `hsl`, `oklch`, `color-mix` on raw
  values), no palette token (the names read from `primitive.css`) and no `border-radius` in pixels; `transparent`,
  `currentColor` and `inherit` are allowed. It runs with the UI's tests in the pre-push hook.
- `contrast.test.ts` reads each theme block and checks its pairs; with one theme the checks are today's.
- Docs: the architecture's UI section gets "Themes" (the slot, the token rule, the props rule and where a form would be
  swapped later: a `design/` component behind its props, a `product/` component behind its props); `rules.md` gets the
  token and props rules if it lists UI rules.

## Plans (after approval)

| #   | Plan        | What                                                                     |
| --- | ----------- | ------------------------------------------------------------------------ |
| 01  | The tokens  | the theme slot, the three palette reads, the radii, `color-scheme`       |
| 02  | The checks  | `usage.test.ts`, the contrast test over every theme block                |
| 03  | Docs        | architecture "Themes", the rules, the idea file, gallery screenshots same |

## Ideas this touches

[Themes](../../ideas/themes.md) (its groundwork), [UI translations](../../ideas/ui-translations.md) (no overlap: texts
stay in i18n).

## Decisions

1. **Groundwork only, enough for now**: the theme slot, only semantic tokens in components (checked), the props rule,
   the idea recorded; no theme engine (the user, 2026-12-04).
2. **Approved with the agent's calls as written, built before 0.3.0** (the user, 2026-12-04).

## Agent's calls (to check)

1. **Version 0.3.0** if it is built before the release (nothing visible changes, so it does not need the walk);
   otherwise 0.4.0.
2. **The check is a vitest test, not a new script or a new linter**: it sits beside the contrast test, which already
   reads the token files, and adds no dependency.
3. **Off-scale radii get their own named tokens**, not snapped to the scale: snapping would move pixels, and this plan
   changes nothing visible.
4. **`color-scheme` moves with the theme block**: each theme says whether it is dark or light, so the system's
   controls (scroll bars, form fields) follow it.
5. **Sizes and spacing in pixels stay as they are**: a theme that changes density is not in sight, and turning 386
   pixel values into tokens now is work on a guess.
6. **No `data-theme` in the gallery's own styles**: the gallery shows the app's one theme; when a second theme comes,
   the gallery gets a switch in that plan.

## Conclusions

**Done on 2026-12-05, after the user's look: nothing on the screens changed.** The user's word (translated): "items 1, 4, 5, 6 I checked, all good, these plans can be closed".

- Built on `feat/059-theme-groundwork`. The theme slot is `data-theme="graphite"` on the root of `index.html` and
  `gallery.html`; graphite stays the default block of `semantic.css`, whose header says how another theme is written.
- The three palette reads became `--elevation-1-shadow` (the tile and the first-run card's inset line, the same
  value) and a new `--logo-body-bottom`. Of the 18 radii in pixels, 11 took the scale (`--radius-xs/sm/md`, the
  placeholder's 5 px line on its 10 px height is `--radius-full`), the rest got tokens: `--radius-3xs` 2 px,
  `--radius-2xs` 3 px, `--radius-badge-small` 9 px, `--radius-bar` 12 px, `--radius-card` 18 px.
- `usage.test.ts` found all 21 places on the old styles and none on the new; `contrast.test.ts` now reads each theme
  block over the default one. The UI's e2e (1066 tests, every screenshot of the gallery and the screens in WebKit and
  Chromium) passed unchanged: nothing moved.
- The props rule needed no change: no `design/` or `product/` component takes a colour or a radius in pixels by props
  (`Surface.radius` is a named step).
