# 010/02/06 — The timeline chart

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-15 · **Modules:** app/ui

Design: [`readme.md`](./readme.md), sections 4 and 9. One hand-made SVG component in the design system, in two sizes:
the big chart of the disk and the small one of a tile. No chart library (no new dependency). It draws what it is given:
dots at times, a line only where a value says it is linked; it computes only geometry (positions, the range, round
ticks). Needs none of steps 01 to 05: its props are its own types.

## Files and interfaces

- `app/ui/src/design/data/timeline-chart/geometry.ts`:

  ```ts
  export type TimelineLink = 'gap' | 'joined' | 'none';
  // One value of a series at one scan's time (seconds); `bytes` null: not known at that scan.
  export type TimelinePoint = {
    readonly at: number;
    readonly bytes: null | number;
    readonly hollow: boolean;
    readonly link: TimelineLink;
  };
  export type Box = { readonly height: number; readonly width: number; readonly inset: Inset };
  export type Placed = { readonly x: number; readonly y: number; readonly point: TimelinePoint };
  export type Segment = { readonly dashed: boolean; readonly from: Placed; readonly to: Placed };

  // The x of a time between `first` and `last` (a single time: the middle).
  export const xOf: (at: number, first: number, last: number, box: Box) => number;
  // The range drawn: 10 % of the spread under the smallest and over the largest known value; one value or all
  // equal: that value ± 10 % of it (or ± 1 byte at zero), so the dots sit in the middle.
  export const rangeOf: (points: readonly TimelinePoint[]) => { readonly max: number; readonly min: number } | null;
  // Three round values inside the range (steps of 1, 2 or 5 times a power of ten), for the big chart's axis.
  export const ticksOf: (range: { readonly max: number; readonly min: number }) => readonly number[];
  // The dots of the known values, and a segment from each linked value to the value just before it.
  export const layout: (
    points: readonly TimelinePoint[],
    first: number,
    last: number,
    box: Box,
  ) => { readonly dots: readonly Placed[]; readonly segments: readonly Segment[] };
  ```

  A segment joins a point to the **one just before it in the array** only; a point whose link is not `none` while the
  point before has `bytes` null draws no segment.

- `app/ui/src/design/data/timeline-chart/timeline-chart.tsx`, `.module.css`, `.stories.tsx`, `.test.tsx`:

  ```ts
  export type TimelineTone = 'used' | Level; // Level from danger-badge
  export type TimelineMark = { readonly at: number; readonly label: string };
  export type TimelineChartProps = {
    // The chart's accessible name, written by the caller.
    readonly label: string;
    readonly points: readonly TimelinePoint[];
    // The span of the x axis: every chart of a screen gets the same, so they line up in time.
    readonly first: number;
    readonly last: number;
    readonly size: 'large' | 'small';
    readonly tone: TimelineTone;
    readonly marks?: readonly TimelineMark[];
    // The title of a dot, "Dec 6, 2026: 400 GB used"; and a tick's label, "400 GB" (large only).
    readonly describe: (point: TimelinePoint) => string;
    readonly tick?: (bytes: number) => string;
    // The dates under the axis (large only).
    readonly dates?: { readonly first: string; readonly last: string };
  };
  ```

- The data of the stories in `app/ui/src/design/data/chart-stories.ts`: `STORY_TIMELINE` (ten scans over 60 days, one
  gap, one break, one hollow value, one mark) and `STORY_TIMELINE_ONE`.

## Rules

- An `svg` with `role="img"` and `aria-label={label}`; its width follows its container (a `ResizeObserver`, or the
  project's existing hook for it if there is one); `large` 200 px high, `small` 48 px. Circles are never stretched: no
  `preserveAspectRatio="none"`.
- Colours by token only: `used` draws in `--part-files-and-apps`; a level in `--level-<level>-fg`. A hollow dot: stroke in
  the tone, fill `--surface-raised`. Grid lines `--border-subtle`, tick and date labels `--text-secondary` at the
  caption size, marks `--part-mac-os` (dashed vertical line, its label above the plot). Never a grey line for data.
- `large`: dots 4 px radius, lines 2 px, three horizontal grid lines at `ticksOf` with their labels on the left, the
  first and last dates under the plot, the marks. `small`: dots 2.5 px, lines 1.5 px, no grid, no labels, no marks.
- A `joined` segment is solid, a `gap` segment dashed (`stroke-dasharray` 4 4). No area fill, no curve, no gradient
  under the line, no value invented between two scans.
- Each dot has a `<title>` from `describe`. Dots are not focusable.
- An empty series (no known value): only the frame (grid for `large`), nothing else; the caller says why.
- Motion: the dots and lines fade in once with the design's motion tokens and the reduced-motion rule of the other
  charts; nothing moves on a re-render with the same data.

## Tests (negative first)

- `geometry.test.ts`: negative `draws no segment to the first point`; `draws no segment where the link is none`;
  `draws no segment over an unknown value`; `places nothing for an unknown value`; `keeps a single time in the middle`;
  `has no range without a known value`; `keeps a flat series in the middle of the height`. Positive
  `places the points by their time`; `dashes a gap`; `pads the range so no dot touches an edge`;
  `gives three round ticks inside the range`.
- `timeline-chart.test.tsx`: negative `draws no dot for an empty series`; `draws no axis, label or mark when small`.
  Positive `names the chart for assistive technology`; `gives each dot its title`; `draws a hollow dot for a partial
value`; `draws a mark with its label`; `draws a dashed line for a gap`.
- Stories: large with marks and a gap, large with one scan, small in each level's colour, small with a break.

## Checks

From the root: `npm run lint:ts`, `npm run lint:code`, `npm run knip`; from `app/ui`:
`npx vitest run src/design/data/timeline-chart`. Look at the stories in the gallery at 900 px and at the default
width. Visual baselines are step 08's.

Commit: `feat(ui): a timeline chart that joins only the scans it may`
