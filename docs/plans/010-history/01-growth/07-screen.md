# 010/01/07 — The card, the tiles and the Apps rows

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** app/ui

Design: [`../00-design.md`](../00-design.md), section 10. The core gives everything: `Overview.growth`
(`{ since, macos, largest, more, categories, cleaned }` or `null`) and `AppSummary.grew` (`{ by, since }` or `null`). The
interface draws it and works nothing out.

## Files and interfaces

- `app/ui/src/screens/scan/growth-card.tsx`, `.module.css`, `.stories.tsx`, `.test.tsx`:
  `GrowthCard({ growth }: { readonly growth: Growth | null })`.
- `app/ui/src/screens/scan/scan-screen.tsx`: `<GrowthCard growth={overview.growth} />` after the other volumes' cards and
  before the "What you can remove" separator, only when `scanned`.
- `app/ui/src/product/category-tile/category-tile.tsx`: a prop
  `growth?: { readonly by: number; readonly cleaned: number; readonly since: Timestamp } | undefined`.
  `category-grid.tsx` takes `growth?: ReadonlyMap<CategoryId, …>`; `scan-groups.tsx` builds the map from the overview.
- `app/ui/src/product/app-row/app-row.tsx`: a line from `summary.grew`.
- `app/ui/src/design/icons/icons.ts`: `TrendingUp`.
- `app/ui/src/state/reduce.ts`: an action `{ type: 'cleanups-changed' }` that marks the overview stale;
  `screens/cleanups/use-cleanup.ts` dispatches it after a put back that answered.
- `app/ui/src/test/growth.ts`: the data shared by tests, stories and the e2e mock.
- `app/ui/src/locales/en.json`, exactly these texts:

  | Key                                  | Text                                                                              |
  | ------------------------------------ | --------------------------------------------------------------------------------- |
  | `ui.screen.scan.growth.title`        | What grew since {date}                                                            |
  | `ui.screen.scan.growth.text`         | App data and folders in your home that take more room now                         |
  | `ui.screen.scan.growth.app`          | App data                                                                          |
  | `ui.screen.scan.growth.folder`       | Folder in your home                                                               |
  | `ui.screen.scan.growth.by`           | +{size}                                                                           |
  | `ui.screen.scan.growth.more.one`     | and {count} more                                                                  |
  | `ui.screen.scan.growth.more.other`   | and {count} more                                                                  |
  | `ui.screen.scan.growth.macos`        | macOS was updated to {version} in between, so some of it may come from the update. |
  | `ui.screen.scan.growth.cleaned`      | You cleaned {size} with Fresher since then.                                       |
  | `ui.screen.scan.growth.only-cleaned` | You cleaned {size} with Fresher since {date}.                                     |
  | `ui.screen.scan.growth.open-apps`    | Open Apps                                                                         |
  | `ui.category-card.grew`              | Grew by {size} since {date}                                                       |
  | `ui.category-card.grew-cleaned`      | Grew by {size} since {date}, even after you cleaned {cleaned}                     |
  | `ui.category-card.cleaned`           | You cleaned {cleaned} since {date}                                                |
  | `ui.product.app-row.grew`            | Its data grew by {size} since {date}                                              |

  Dates are `{ kind: 'date' }` args and sizes `{ kind: 'size' }`.

## Rules

- **The card** is a `Tile` `as="section"` labelled by its `h2`, as `SuggestionsTile` is: a round icon (`TrendingUp`),
  the title, the text, "Open Apps" (ghost) on the right when `largest` has an app; then a list (`ul`) with a row per
  item: an icon (`AppWindow` or `Folder`), the name with its kind under it, a thin bar, the growth. Then, when they
  apply, in this order: `more`, `macos`, `cleaned`, each a quiet line.
- A bar's width is the item's growth over the largest one's, never under 2 %; it is hidden from assistive
  technology, since the number says it. Colour: the accent (`--accent-fill`), never a danger colour.
- `largest` empty and `cleaned` above zero: only the line `only-cleaned`, in the style of the screen's `ignored` line,
  no card. `growth` null: nothing at all, no empty box.
- A long name is cut with an ellipsis and has its full text as `title`; the number never wraps.
- **The tile's line** sits under the category's description, `--accent-text`, at the size of the description:
  `grew` with `by` above zero, `grew-cleaned` with both, `cleaned` with `cleaned` alone. A tile that is unavailable or of
  a running scan has none. The tile's height changes only where there is a line.
- **The Apps row's line** sits under the summary sentence, inside the row's button, same colour.
- Nothing animates but what `Tile` already does. The narrowest window (900 px) cuts no number.

## Tests (negative first)

- `growth-card.test.tsx`: negative `draws nothing without a growth`; `draws one line and no card when something was
  only cleaned`; `offers no Open Apps when only folders grew`; `says nothing of macOS when it was not updated`.
  Positive `names each app and folder with its growth, the largest first`; `counts the ones past five`;
  `names the macOS update`; `says what was cleaned`; `Open Apps opens Apps`.
- `category-tile.test.tsx`: negative `has no growth line when the core gives none`; `has none while scanning`. Positive
  `says by how much it grew and since when`; `says both when some of it was cleaned`; `says only what was cleaned`.
- `app-row.test.tsx`: negative `has no growth line without one`; positive `says by how much its data grew`.
- `scan-screen.test.tsx`: negative `shows no growth while a scan runs`; positive `shows the card between the disk card
  and what can be removed`.
- `reduce.test.ts`: `a put back marks the overview stale`.
- Stories: the card with five and more, with one folder, with the macOS line, only cleaned; a tile and a row with a
  line.

## Checks

From the root: `npm run lint:ts`, `npm run lint:code`, `npm run check:texts`, `npm run knip`, `npm run test:ui`. Look at the
stories in the gallery at 900 px and at the default width. The Playwright files are step 08's.

Commit: `feat(ui): what grew since the last scan, on Clean up and Apps`
