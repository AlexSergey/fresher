# 010/03/04 — Look at what keeps growing, on History

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-15 · **Modules:** app/ui

Design: [`readme.md`](./readme.md), section 9 (the layout and the texts, word for word). The core gives everything in
`History.findings`; the interface draws them and works nothing out: no sum, rate, order, threshold or filter of its
own. It formats sizes, counts and dates through `t`.

## Files and interfaces

- `app/ui/src/screens/history/findings.tsx`, `.module.css`, `.test.tsx` (new):

  ```ts
  export type FindingsProps = { readonly findings: readonly Finding[] };
  // "Look at what keeps growing": a tile per finding, in the core's order; nothing, not even the heading, without one.
  export const Findings = ({ findings }: FindingsProps): JSX.Element | null;
  ```

  A `section` labelled by `ui.screen.history.findings`, the `SectionSeparator` with that label, the line
  `ui.screen.history.findings.text`, then a `ul` (`role="list"`, as `category-tiles.tsx` does, with its eslint comment)
  of `FindingTile`s. Its CSS module repeats the four rules of `category-tiles.module.css` (`.section`, `.text`, `.grid`,
  `.cell` and the container query at 800 px); it does not import another component's module.

- `app/ui/src/screens/history/finding-tile.tsx`, `.module.css`, `.test.tsx`, `.stories.tsx` (new):

  ```ts
  export type FindingTileProps = { readonly finding: Finding };
  export const FindingTile = ({ finding }: FindingTileProps): JSX.Element;
  ```

  - A `Tile` as `article`, labelled by the name's `h3` (`useId`), with `tone` the category's danger level, no tone for an
    app or a folder.
  - The icon: a category's `CategoryIconBadge` (`icon`, `level`); an app's or a folder's `Icon` `AppWindow` or `Folder`
    (size 20, as `compare-scans.tsx` draws them) in a neutral round chip of the same size as the badge, made with
    existing tokens in the tile's module.
  - The name: a category's `tText({ args: {}, key: \`${category}.name\` })`; an app's or a folder's `name`, with its
    kind under it, `ui.screen.scan.growth.app` or `ui.screen.scan.growth.folder`. A long name is cut with an ellipsis and
    has `title`.
  - The pattern line in `--accent-text`: `TrendingUp` (aria-hidden, size 14) and
    `ui.screen.history.finding.keeps-growing` with `{ count: { kind: 'count', value: scans } }`; or `RotateCw` and
    `ui.screen.history.finding.came-back`, then the line `ui.screen.history.finding.cleaned` (`size` the pattern's
    `cleaned`, `date` its `cleanedAt`).
  - The measure, in `--text-secondary`, `data-numeric`, through `wholeSizes` as the category tiles do:
    `ui.screen.history.finding.grew` (`size` = `by`, `date` = `since`), then `ui.screen.history.finding.rate` (`size` =
    `perDay`).
  - Not a button, no link, no hover state of its own.

- `app/ui/src/screens/history/disk-history.tsx`: `<Findings findings={history.findings} />` between `<DiskCard />` and
  `<CategoryTiles />`.
- `app/ui/src/locales/en.json`: the eight texts of the design's section 9, exactly.
- `app/ui/src/test/history.ts`, so the test data stays a state the core can make (agent's call 17):
  - `HISTORY_DICTIONARY` gets `'demo.mail.name': 'Example mail'`.
  - A fourth series `mail` (`category: 'demo.mail'`, `icon: 'generic'`, `danger: 'low'`), values in MB 2 000, 2 100,
    2 300, 2 600, 150, 900 with the links of `JOINED`, `latest` 900 MB, `change` shrank 1 100 MB since `at(0)`; added
    to `HISTORY.categories` after `caches` (the order the core gives: by `latest`, so caches 9 700, downloads 2 000,
    mail 900, logs 800).
  - `COMPARISON.categories` gets `{ category: 'demo.mail', icon: 'generic', moved: { by: 1_700 * MB, direction:
    'shrank' } }` first (the largest move).
  - `HISTORY.findings`, in this order:

    | Subject                         | Pattern                                                | `by`     | `since`  | `scans` | `perDay`      |
    | ------------------------------- | ------------------------------------------------------ | -------- | -------- | ------- | ------------- |
    | category `demo.caches`          | keeps-growing                                          | 4 200 MB | `at(0)`  | 6       | 93 333 333    |
    | app `Recorder`                  | keeps-growing                                          | 1 200 MB | `at(38)` | 3       | 171 428 571   |
    | category `demo.mail`            | came-back, `cleaned` 2 500 MB, `cleanedAt` `at(39)`    | 750 MB   | `at(41)` | 2       | 187 500 000   |

    The other constants keep `findings: []`.
- Stories (`finding-tile.stories.tsx`): a category that keeps growing, a category that came back, an app, a folder
  with a long name; each from `HISTORY.findings` or a variant of it.

## Rules

- The section is absent when `findings` is empty; it is never an empty box.
- The texts and the order are the core's; the interface never filters, sorts or limits.
- Sizes are whole as on the category tiles; a number never wraps; at 900 px nothing is cut.
- Nothing animates but what `Tile` already does.

## Tests (negative first)

- `findings.test.tsx`: negative `shows nothing, not even the heading, without a finding`. Positive `lists each
  finding in the core's order under its heading and line`.
- `finding-tile.test.tsx`: negative `has no cleaned line for a run that keeps growing`; `has no kind line for a
  category`; `is not a button and has no link`. Positive `names a category by the dictionary in its danger level's
  tone`; `names an app and a folder with their kind`; `says how many scans it grew at`; `says what was cleaned and when
  for a category that came back`; `says how much more since when and about how much a day`.
- `disk-history.test.tsx`: positive `shows the findings between the disk card and the categories`.

## Checks

From the root: `npm run lint:ts`, `npm run lint:code`, `npm run check:texts`, `npm run knip`, then from `app/ui`
`npx vitest run src/screens/history`. Look at the stories at 900 px and at the default width.

Baselines: from `app/ui`, `npx playwright test --project gallery --update-snapshots` for the new stories and the
compare stories the data changes, and `npx playwright test e2e/visual.spec.ts --project webkit --project chromium
--update-snapshots -g "history"` for `history-disk.png` and `history-narrow.png`. Look at each new image before it is
kept; `git status` must show no other baseline changed. The existing Playwright tests of History stay green.

Commit: `feat(ui): what keeps growing and what came back, on History`
