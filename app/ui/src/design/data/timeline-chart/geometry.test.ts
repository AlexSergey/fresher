import { describe, expect, it } from 'vitest';

import { type Box, layout, rangeOf, ticksOf, type TimelineLink, type TimelinePoint, xOf, yOf } from './geometry';

const BOX: Box = { height: 100, inset: { bottom: 10, left: 10, right: 10, top: 10 }, width: 110 };

// A label as coarse as a size in gigabytes with one decimal, or terabytes past 1,000 GB.
const coarse = (bytes: number): string =>
  bytes >= 1e12 ? `${(bytes / 1e12).toFixed(1)} TB` : `${(bytes / 1e9).toFixed(1)} GB`;

const point = (at: number, bytes: null | number, link: TimelineLink = 'joined', hollow = false): TimelinePoint => ({
  at,
  bytes,
  hollow,
  link,
});

describe('layout', () => {
  describe('negative cases', () => {
    it('draws no segment to the first point', () => {
      const { segments } = layout([point(0, 10, 'joined'), point(10, 20, 'none')], 0, 10, BOX);

      expect(segments).toHaveLength(0);
    });

    it('draws no segment where the link is none', () => {
      const { dots, segments } = layout([point(0, 10), point(5, 20, 'none'), point(10, 30, 'none')], 0, 10, BOX);

      expect(dots).toHaveLength(3);
      expect(segments).toHaveLength(0);
    });

    it('draws no segment over an unknown value', () => {
      const { segments } = layout([point(0, 10), point(5, null), point(10, 30, 'joined')], 0, 10, BOX);

      expect(segments).toHaveLength(0);
    });

    it('places nothing for an unknown value', () => {
      const { dots } = layout([point(0, 10), point(5, null), point(10, 30)], 0, 10, BOX);

      expect(dots.map(({ point: { at } }) => at)).toEqual([0, 10]);
    });

    it('keeps a single time in the middle', () => {
      expect(xOf(7, 7, 7, BOX)).toBe(55);
    });

    it('has no range without a known value', () => {
      expect(rangeOf([])).toBeNull();
      expect(rangeOf([point(0, null)])).toBeNull();
    });

    it('keeps a flat series in the middle of the height, and gives a zero series one byte', () => {
      const range = rangeOf([point(0, 500), point(1, 500)]);

      expect(range).toEqual({ max: 550, min: 450 });
      expect(range === null ? 0 : yOf(500, range, BOX)).toBe(50);
      expect(rangeOf([point(0, 0)])).toEqual({ max: 1, min: 0 });
    });

    it('never draws a range or a tick under zero', () => {
      expect(rangeOf([point(0, 0), point(1, 10)])).toEqual({ max: 11, min: 0 });
      expect(ticksOf({ max: 11, min: 0 }).every((tick) => tick >= 0)).toBe(true);
      expect(ticksOf({ max: 1, min: 0 }).every((tick) => tick >= 0)).toBe(true);
    });

    it('draws a move under 1 % of the largest value small, not across the whole height', () => {
      const range = rangeOf([point(0, 412.1e9), point(1, 412.18e9)]) ?? { max: 1, min: 0 };
      const moved = yOf(412.1e9, range, BOX) - yOf(412.18e9, range, BOX);

      expect(moved).toBeGreaterThan(0);
      expect(moved).toBeLessThan(2);
    });

    it('never gives two ticks that read the same', () => {
      const ranges = [
        rangeOf([point(0, 412.1e9), point(1, 412.18e9)]),
        rangeOf([point(0, 1.2e12), point(1, 1.201e12)]),
        { max: 412.2e9, min: 412.08e9 },
      ].filter((range) => range !== null);
      const labels = ranges.map((range) => ticksOf(range, coarse).map(coarse));

      expect(labels).toHaveLength(3);
      expect(labels.every((texts) => texts.length > 0 && new Set(texts).size === texts.length)).toBe(true);
    });

    it('keeps the plot width at zero in a box narrower than its insets', () => {
      expect(xOf(5, 0, 10, { ...BOX, width: 5 })).toBe(10);
    });
  });

  describe('positive cases', () => {
    it('places the points by their time', () => {
      const { dots } = layout([point(0, 10), point(5, 20), point(10, 30)], 0, 10, BOX);

      expect(dots.map(({ x }) => x)).toEqual([10, 55, 100]);
    });

    it('dashes a gap', () => {
      const { segments } = layout([point(0, 10), point(5, 20, 'gap'), point(10, 30, 'joined')], 0, 10, BOX);

      expect(segments.map(({ dashed }) => dashed)).toEqual([true, false]);
    });

    it('pads the range so no dot touches an edge', () => {
      expect(rangeOf([point(0, 100), point(1, 200)])).toEqual({ max: 210, min: 90 });
    });

    it('gives three round ticks inside the range', () => {
      expect(ticksOf({ max: 100, min: 0 })).toEqual([0, 50, 100]);

      const ticks = ticksOf({ max: 412e9, min: 281e9 });

      expect(ticks).toHaveLength(3);
      expect(ticks.every((tick) => tick >= 281e9 && tick <= 412e9)).toBe(true);
      expect(ticks.map((tick) => tick / 1e9)).toEqual([300, 350, 400]);
    });
  });
});
