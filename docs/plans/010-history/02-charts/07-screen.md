# 010/02/07 — History: the tabs, the disk, the tiles, two scans

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-15 · **Modules:** app/ui

Design: [`readme.md`](./readme.md), section 9 (the layout, word for word). The core gives everything: `History` and
`ScanComparison`. The interface draws them and works nothing out: no difference, sign, order, threshold or filter of its
own; it maps the core's values to the chart's points and formats sizes and dates through `t`.

## Files and interfaces

- `app/ui/src/state/navigation.ts`: `{ readonly kind: 'cleanups'; readonly tab?: HistoryTab }` with
  `export type HistoryTab = 'cleanups' | 'disk';` (absent means `disk`). `screenKey` stays `'cleanups'`.
- `app/ui/src/screens/cleanups/cleanups-screen.tsx`: the toolbar and the header as today (subtitle
  `ui.screen.cleanups.subtitle`, new text below), then `Tabs` (`label` `ui.screen.history.tabs`, values `disk` and
  `cleanups`), whose panel is `<DiskHistory />` or `<CleanupsList />`. Choosing a tab navigates to the same screen with
  that `tab` (so Back and the sidebar behave), without leaving the page.
- `app/ui/src/screens/cleanups/cleanups-list.tsx` (new): today's content of the screen, moved as it is, with
  `useCleanups` (so the journal is read only when the Cleanups tab shows).
- `app/ui/src/screens/cleanups/cleanup-screen.tsx`: its two `navigate({ kind: 'cleanups' })` become
  `navigate({ kind: 'cleanups', tab: 'cleanups' })`.
- `app/ui/src/screens/history/` (new):
  - `use-history.ts`: `getHistory()` when mounted (once per mount); then `compareScans(pair)` for `history.pair`, and
    again for each pair the user chooses; an answer `null` reads the history again and compares its new pair. A failure
    goes to the frame (`command-failed`), as `useCleanups` does. Returns
    `{ history: History | null; comparison: ScanComparison | null; comparing: boolean; pair: ScanPair | null;
choose: (pair: ScanPair) => void }`.
  - `disk-history.tsx`: the problem notice, or the empty state, or the disk card, the categories and the comparison.
  - `disk-card.tsx`, `.module.css`: the `Tile` with the big `TimelineChart`, the "now" size, the legend, the one-scan
    line, the no-volume line.
  - `category-tiles.tsx`, `.module.css`: the separator, the line, the grid of `CategoryHistoryTile`
    (`category-history-tile.tsx`): icon chip of the danger level, name via `textOf(\`${category}.name\`)` as the
    category tile does, newest value and date, change line, small chart.
  - `compare-scans.tsx`, `.module.css`: the separator, the two `Select`s, the disk tile, the cleaned line, the two
    lists (`change-list.tsx`: one `Surface` with a heading and a `ul`), the nothing line, the notes, the macOS line.
  - `to-points.ts`: `History` → `TimelinePoint[]` (`at` from `scans`, `bytes`, `hollow = partial`, `link`) and the
    marks (`macos` of each scan); nothing else.
  - each with its `.test.tsx`; stories for `disk-card`, `category-history-tile`, `compare-scans` from
    `src/test/history.ts`.
- `app/ui/src/design/icons/icons.ts`: `ChartLine`, `HardDrive` (if not there).
- `app/ui/e2e/core-mock.ts`: answers `get_history` with `HISTORY_EMPTY` and `compare_scans` with `null` by default, so
  the existing Playwright tests that open History still pass; step 08 adds the scripts with a history.
- `app/ui/src/locales/en.json`, exactly these texts (sizes `{ kind: 'size' }`, dates `{ kind: 'date' }`, moments
  `{ kind: 'moment' }`, counts `{ kind: 'count' }`):

  | Key                                          | Text                                                                                                                        |
  | -------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- |
  | `ui.screen.cleanups.subtitle` (changed)      | How your disk changed, and what Fresher removed.                                                                            |
  | `ui.screen.history.tabs`                     | What History shows                                                                                                          |
  | `ui.screen.history.tab.disk`                 | Disk over time                                                                                                              |
  | `ui.screen.history.tab.cleanups`             | Cleanups                                                                                                                    |
  | `ui.screen.history.disk.title`               | Your disk over time                                                                                                         |
  | `ui.screen.history.disk.text`                | Used space at each scan. Fresher looks only when you scan, so a line only joins two scans.                                  |
  | `ui.screen.history.disk.now`                 | {used} used of {capacity}                                                                                                   |
  | `ui.screen.history.disk.chart`               | Used space at each scan: {count} scans, from {first} to {last}                                                              |
  | `ui.screen.history.disk.point`               | {date}: {size} used                                                                                                         |
  | `ui.screen.history.disk.no-volume`           | No disk space was recorded at these scans.                                                                                  |
  | `ui.screen.history.legend.used`              | Used space                                                                                                                  |
  | `ui.screen.history.legend.macos`             | macOS updated                                                                                                               |
  | `ui.screen.history.legend.gap`               | No scan for more than two weeks                                                                                             |
  | `ui.screen.history.legend.partial`           | Not read in full                                                                                                            |
  | `ui.screen.history.mark.macos`               | macOS {version}                                                                                                             |
  | `ui.screen.history.one-scan`                 | One scan so far. Scan again on another day to see how your disk changes.                                                    |
  | `ui.screen.history.empty.title`              | No scans remembered yet                                                                                                     |
  | `ui.screen.history.empty.text`               | Each scan you make is remembered here, so you can see how your disk changes.                                                |
  | `ui.screen.history.problem.title`            | The history of your scans cannot be read                                                                                    |
  | `ui.screen.history.problem.newer`            | A newer version of Fresher wrote it. Scans still work, but they are not added to it.                                        |
  | `ui.screen.history.problem.unreadable`       | Fresher cannot read it now. Scans still work.                                                                               |
  | `ui.screen.history.categories`               | Categories over time                                                                                                        |
  | `ui.screen.history.categories.text`          | The space each category took at each scan                                                                                   |
  | `ui.screen.history.category.latest`          | {size} on {date}                                                                                                            |
  | `ui.screen.history.category.grew`            | {size} more since {date}                                                                                                    |
  | `ui.screen.history.category.shrank`          | {size} less since {date}                                                                                                    |
  | `ui.screen.history.category.chart`           | {name}, scan by scan                                                                                                        |
  | `ui.screen.history.category.point`           | {date}: {size}                                                                                                              |
  | `ui.screen.history.category.point-partial`   | {date}: at least {size}, not read in full                                                                                   |
  | `ui.screen.history.compare`                  | Compare two scans                                                                                                           |
  | `ui.screen.history.compare.from`             | From                                                                                                                        |
  | `ui.screen.history.compare.to`               | To                                                                                                                          |
  | `ui.screen.history.compare.scan`             | {moment}                                                                                                                    |
  | `ui.screen.history.compare.scan-partial`     | {moment}, not read in full                                                                                                  |
  | `ui.screen.history.compare.disk`             | Used space                                                                                                                  |
  | `ui.screen.history.compare.disk-values`      | From {from} to {to}. Everything on the disk counts here: macOS, apps and other accounts too.                                |
  | `ui.screen.history.compare.more`             | {size} more                                                                                                                 |
  | `ui.screen.history.compare.less`             | {size} less                                                                                                                 |
  | `ui.screen.history.compare.same`             | About the same                                                                                                              |
  | `ui.screen.history.compare.cleaned`          | You cleaned {size} with Fresher between these scans.                                                                        |
  | `ui.screen.history.compare.places`           | Apps and folders                                                                                                            |
  | `ui.screen.history.compare.categories`       | Categories                                                                                                                  |
  | `ui.screen.history.compare.grew`             | +{size}                                                                                                                     |
  | `ui.screen.history.compare.shrank`           | −{size}                                                                                                                     |
  | `ui.screen.history.compare.more-lines.one`   | and {count} more                                                                                                            |
  | `ui.screen.history.compare.more-lines.other` | and {count} more                                                                                                            |
  | `ui.screen.history.compare.nothing`          | Nothing Fresher could compare changed by {size} or more.                                                                    |
  | `ui.screen.history.note.older-scan`          | The earlier scan was made by an older version of Fresher, which kept less, so only folders and the used space are compared. |
  | `ui.screen.history.note.partial-scan`        | One of the two scans could not read everything. What it missed is left out.                                                 |
  | `ui.screen.history.note.other-disk`          | The two scans were made on disks of different sizes, so the used space is not compared.                                     |
  | `ui.screen.history.note.macos`               | macOS was updated to {version} in between, so some of it may come from the update.                                          |

  The kind of an app or a folder in a list reuses `ui.screen.scan.growth.app` and `ui.screen.scan.growth.folder`. The
  minus in `shrank` is U+2212.

## Rules

- **The order and the layout** are those of the design's section 9, with its tokens. Sections are absent, never empty
  boxes: no tile, no categories section; fewer than two scans, no comparison section; `disk` null, no disk tile;
  `cleaned` zero, no line; an empty list, no list.
- **The legend** shows "Used space" always; "macOS updated" only when a scan has `macos`; the dashed line only when a
  `used` value links by `gap`. The tiles have no legend; a hollow dot's title says "not read in full".
- **The charts' span**: every chart gets `first` = the first scan's `at` and `last` = the last one's.
- **The selects** list the scans newest first, each by `compare.scan` or `compare.scan-partial`. From lists the scans
  before To's, To the scans after From's. Their values are the scans' `at`. While a comparison is asked, the previous
  result stays with `opacity` of the disabled state and `aria-busy`.
- **A move** is coloured by its direction only: grew `--accent-text` (bar `--accent-fill`), shrank `--level-safe-fg`
  (bar the same). A bar's width is its move over the largest move of its list, never under 2 %, `aria-hidden`.
- **A problem** shows only the notice (warning tone): its title and `problem.<problem>`.
- Nothing animates but what `Tile` and the chart already do. The narrowest window (900 px) cuts no number and puts the
  two lists one under the other.
- The tab bar keeps the keyboard behaviour of `Tabs`; the focus moves into the panel by Tab as usual.

## Tests (negative first)

- `cleanups-screen.test.tsx`: negative `opens on Disk over time and asks for no cleanup`; `asks for no history on the
Cleanups tab`. Positive `the Cleanups tab shows the cleanups as before`; `choosing a tab keeps it in the navigation`.
- `cleanup-screen` test (where its back link is tested): positive `going back opens the Cleanups tab`.
- `disk-history.test.tsx`: negative `shows only the notice when the history cannot be read` (both problems);
  `shows the empty state with no scan`; `shows the one-scan line and no comparison with one scan`;
  `shows no categories section without a tile`; `shows no legend entry for what the chart does not draw`;
  `shows the no-volume line when no scan has a volume`. Positive `shows the used space of the newest scan of the disk's
size`; `draws a dot per scan with its title`; `marks the macOS update`.
- `category-history-tile.test.tsx`: negative `has no change line without a change`. Positive `says how much more since
when`; `says how much less since when, in green`; `draws its chart in its danger level's colour`.
- `compare-scans.test.tsx`: negative `offers no From scan after To`; `says that nothing changed by the threshold when
both lists are empty`; `shows no disk tile without a disk change`; `reads the history again when the comparison
answers null`. Positive `compares the core's pair on opening`; `compares again when From changes`;
  `shows a growth with a plus in the accent and a shrink with a minus in green`; `counts the lines past eight`;
  `shows each note in the core's order and the macOS line`; `shows what was cleaned between the scans`;
  `about the same when the used space did not move`.
- `navigation.test.tsx`: `a History screen without a tab is the Disk tab`.

## Checks

From the root: `npm run lint:ts`, `npm run lint:code`, `npm run check:texts`, `npm run knip`, `npm run test:ui`. Look at
the stories at 900 px and at the default width. The new Playwright files and baselines are step 08's. The existing
Playwright tests of History (`e2e/visual.spec.ts` "the cleanups", flows, keyboard) must stay green in this commit: their
steps click the Cleanups tab, and the cleanups baselines that change by the tab row are updated here
(`npm run test:e2e:ui -- --update-snapshots` limited to those tests), each new image looked at before it is kept. No
other baseline may change.

Commit: `feat(ui): the disk over time and two scans compared, on History`
