export type Box = { readonly height: number; readonly inset: Inset; readonly width: number };

export type Placed = { readonly point: TimelinePoint; readonly x: number; readonly y: number };

export type Range = { readonly max: number; readonly min: number };

export type Segment = { readonly dashed: boolean; readonly from: Placed; readonly to: Placed };
// How a value is joined to the value just before it: `joined` solid, `gap` dashed, `none` not at all.
export type TimelineLink = 'gap' | 'joined' | 'none';
// One value of a series at one scan's time (seconds); `bytes` null: not known at that scan.
export type TimelinePoint = {
  readonly at: number;
  readonly bytes: null | number;
  readonly hollow: boolean;
  readonly link: TimelineLink;
};
// The room kept round the plot, in pixels.
type Inset = { readonly bottom: number; readonly left: number; readonly right: number; readonly top: number };

const PADDING = 0.1;
// The least spread drawn, as a share of the largest value: a move too small to matter looks small.
const LEAST_SPREAD = 0.01;

// The x of a time between `first` and `last` (a single time: the middle).
export const xOf = (at: number, first: number, last: number, box: Box): number => {
  const { left, right } = box.inset;
  const width = Math.max(0, box.width - left - right);

  return last > first ? left + ((at - first) / (last - first)) * width : left + width / 2;
};

// The y of a value in a range, the largest at the top.
export const yOf = (bytes: number, range: Range, box: Box): number => {
  const { bottom, top } = box.inset;

  return top + ((range.max - bytes) / (range.max - range.min)) * (box.height - top - bottom);
};

// The range drawn: the spread of the known values, widened round its middle to at least 1 % of the largest, with 10 %
// of it under and over; one value or all equal: that value +- 10 % of it (or +- 1 byte at zero); never under zero.
export const rangeOf = (points: readonly TimelinePoint[]): null | Range => {
  const known = points.flatMap(({ bytes }) => (bytes === null ? [] : [bytes]));

  if (known.length === 0) {
    return null;
  }

  const low = Math.min(...known);
  const high = Math.max(...known);

  if (high > low) {
    const spread = Math.max(high - low, high * LEAST_SPREAD);
    const middle = (high + low) / 2;

    return {
      max: middle + spread / 2 + spread * PADDING,
      min: Math.max(0, middle - spread / 2 - spread * PADDING),
    };
  }

  const margin = low === 0 ? 1 : Math.abs(low) * PADDING;

  return { max: low + margin, min: Math.max(0, low - margin) };
};

const STEPS = [5, 2, 1] as const;

// The round steps from the coarsest that fits the spread to ever finer ones.
function* stepsOf(spread: number): Generator<number> {
  for (let power = Math.ceil(Math.log10(spread)); ; power -= 1) {
    for (const factor of STEPS) {
      yield factor * 10 ** power;
    }
  }
}

// The multiples of `step` inside the range, at most three, in its middle; never under zero.
const multiplesOf = (range: Range, step: number): readonly number[] => {
  const from = Math.max(0, Math.ceil(range.min / step));
  const count = Math.floor(range.max / step) - from + 1;

  if (count < 1) {
    return [];
  }

  const start = from + Math.max(0, Math.floor((count - 3) / 2));

  return [start, start + 1, start + 2].slice(0, count).map((index) => index * step);
};

const readsTwice = (ticks: readonly number[], label?: (bytes: number) => string): boolean =>
  label !== undefined && new Set(ticks.map(label)).size < ticks.length;

// Up to three round values inside the range (steps of 1, 2 or 5 times a power of ten), for the big chart's axis. With
// `label`, no two ticks read the same: when the three round values of a finer step would, the coarser ticks are kept.
export const ticksOf = (range: Range, label?: (bytes: number) => string): readonly number[] => {
  let kept: readonly number[] = [];

  for (const step of stepsOf(range.max - range.min)) {
    const ticks = multiplesOf(range, step);

    if (readsTwice(ticks, label)) {
      return kept.length > 0 ? kept : [ticks[Math.floor(ticks.length / 2)] ?? 0];
    }

    if (ticks.length >= 3) {
      return ticks;
    }

    if (ticks.length > 0) {
      kept = ticks;
    }
  }

  return kept;
};

// The dots of the known values, and a segment from each linked value to the value just before it.
export const layout = (
  points: readonly TimelinePoint[],
  first: number,
  last: number,
  box: Box,
): { readonly dots: readonly Placed[]; readonly segments: readonly Segment[] } => {
  const range = rangeOf(points);

  if (range === null) {
    return { dots: [], segments: [] };
  }

  const placed = points.map((point): null | Placed =>
    point.bytes === null ? null : { point, x: xOf(point.at, first, last, box), y: yOf(point.bytes, range, box) },
  );
  const dots = placed.filter((one): one is Placed => one !== null);
  const segments = placed.flatMap((to, index): readonly Segment[] => {
    const from = placed[index - 1];

    return to === null || from == null || to.point.link === 'none'
      ? []
      : [{ dashed: to.point.link === 'gap', from, to }];
  });

  return { dots, segments };
};
