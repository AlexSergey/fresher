import { describe, expect, it } from 'vitest';

import type { CategoryTotal, DangerLevel, Sizes } from '../ipc/bindings.generated';

import { LARGEST_SIZE } from '../product/sum-sizes';
import { findingOf } from '../test/finding-fixtures';
import { NOTHING_SELECTED, type Picked, type Selection } from './selection';
import { summarize, summarizeBrought } from './selection-summary';

const sizes = (bytes: number, completeness: Sizes['completeness'] = 'complete'): Sizes => ({
  allocated: bytes,
  completeness,
  logical: bytes,
  reclaimable: bytes,
});

const total = (category: string, count: number, bytes: number, highestDanger: DangerLevel): CategoryTotal => ({
  category,
  count,
  highestDanger,
  sizes: sizes(bytes),
});

const pick = (category: string, bytes: number, danger: DangerLevel = 'safe'): Picked =>
  findingOf({ bytes, category, id: 0, level: danger, name: 'picked' });

// A pick of the core's own category at `path`.
const ownAt = (path: string, bytes: number): Picked => ({
  ...pick('core.own-file', bytes, 'high'),
  subject: { kind: 'path', value: path },
});

const TOTALS: readonly CategoryTotal[] = [
  total('demo.caches', 100, 10_000, 'medium'),
  total('demo.downloads', 3, 3_000, 'low'),
];

const selected = (
  categories: readonly (readonly [string, readonly (readonly [number, Picked])[]])[],
  findings: readonly (readonly [number, Picked])[] = [],
): Selection => ({
  brought: new Map(),
  categories: new Map(categories.map(([id, excluded]) => [id, new Map(excluded)])),
  findings: new Map(findings),
  toCheck: new Set(),
});

const NOTHING_TO_CHECK = { categories: 0, unticked: 0 };

// Changed lately in `demo.caches`: held back, in none of its category's sums, at High.
const HELD: Picked = {
  ...findingOf({ bytes: 7, category: 'demo.caches', id: 9, level: 'high', name: 'held' }),
  hold: 'recent',
};

describe('summarize', () => {
  describe('negative cases', () => {
    it('counts nothing when nothing is selected', () => {
      expect(summarize(NOTHING_SELECTED, TOTALS)).toEqual({
        count: 0,
        highest: null,
        sizes: sizes(0),
        toCheck: NOTHING_TO_CHECK,
      });
    });

    it('a partial size makes the summary partial', () => {
      const partial: Picked = { ...pick('demo.other', 5), sizes: sizes(5, 'partial') };

      const summary = summarize(selected([['demo.downloads', []]], [[7, partial]]), TOTALS);

      expect(summary.sizes).toEqual(sizes(3_005, 'partial'));
      expect(
        summarize(selected([], [[7, { ...partial, sizes: sizes(0, 'unknown') }]]), TOTALS).sizes.completeness,
      ).toBe('unknown');
    });

    it('a sum past the largest size saturates', () => {
      const huge = pick('demo.other', LARGEST_SIZE - 10);

      expect(summarize(selected([['demo.downloads', []]], [[7, huge]]), TOTALS).sizes).toEqual(sizes(LARGEST_SIZE));
    });

    it('an exclusion does not lower the category highest level', () => {
      const summary = summarize(selected([['demo.caches', [[1, pick('demo.caches', 10, 'medium')]]]]), TOTALS);

      expect(summary.highest).toBe('medium');
    });

    it('a pick inside another picked folder adds nothing to the size', () => {
      const folder = ownAt('/Users/me/Old', 3_000);
      const inside = ownAt('/Users/me/Old/movie.mov', 2_000);

      const summary = summarize(
        selected(
          [],
          [
            [1, folder],
            [2, inside],
          ],
        ),
        TOTALS,
      );

      expect(summary.sizes).toEqual(sizes(3_000));
      expect(summary.count).toBe(2);
    });

    it('a pick beside a folder of a longer name is not inside it', () => {
      const summary = summarize(
        selected(
          [],
          [
            [1, ownAt('/Users/me/Old', 3_000)],
            [2, ownAt('/Users/me/Older/movie.mov', 2_000)],
          ],
        ),
        TOTALS,
      );

      expect(summary.sizes).toEqual(sizes(5_000));
    });

    it('a category to check counts nothing that goes', () => {
      const summary = summarize({ ...NOTHING_SELECTED, toCheck: new Set(['demo.caches']) }, TOTALS);

      expect(summary.count).toBe(0);
      expect(summary.highest).toBeNull();
      expect(summary.sizes).toEqual(sizes(0));
    });

    it('a category to check the overview no longer lists is not to check', () => {
      expect(summarize({ ...NOTHING_SELECTED, toCheck: new Set(['demo.gone']) }, TOTALS).toCheck).toEqual(
        NOTHING_TO_CHECK,
      );
    });

    it('a category the overview no longer lists counts nothing', () => {
      expect(summarize(selected([['demo.gone', []]]), TOTALS)).toEqual(summarize(NOTHING_SELECTED, TOTALS));
    });
  });

  describe('positive cases', () => {
    it('selecting a category counts its total', () => {
      expect(summarize(selected([['demo.caches', []]]), TOTALS)).toEqual({
        count: 100,
        highest: 'medium',
        sizes: sizes(10_000),
        toCheck: NOTHING_TO_CHECK,
      });
    });

    it('a category to check counts its unticked items', () => {
      const ticked = pick('demo.caches', 400, 'medium');
      const summary = summarize(
        { ...NOTHING_SELECTED, findings: new Map([[1, ticked]]), toCheck: new Set(['demo.caches']) },
        TOTALS,
      );

      expect(summary.toCheck).toEqual({ categories: 1, unticked: 99 });
      expect(summary.count).toBe(1);
      expect(summary.sizes).toEqual(sizes(400));
    });

    it('a category minus an exclusion counts the rest', () => {
      const summary = summarize(selected([['demo.caches', [[1, pick('demo.caches', 400)]]]]), TOTALS);

      expect(summary.count).toBe(99);
      expect(summary.sizes).toEqual(sizes(9_600));
    });

    it('the summary highest level is the highest selected', () => {
      const summary = summarize(
        selected(
          [['demo.downloads', []]],
          [
            [9, pick('demo.other', 10, 'high')],
            [8, pick('demo.other', 10, 'safe')],
          ],
        ),
        TOTALS,
      );

      expect(summary).toEqual({ count: 5, highest: 'high', sizes: sizes(3_020), toCheck: NOTHING_TO_CHECK });
    });
  });
});

describe('summarizeBrought', () => {
  describe('negative cases', () => {
    it('a Look category brought counts nothing but what is ticked of it, and is to check', () => {
      const summary = summarizeBrought({ ...NOTHING_SELECTED, toCheck: new Set(['demo.caches']) }, TOTALS);

      expect(summary).toEqual({ count: 0, highest: null, sizes: sizes(0), toCheck: { categories: 1, unticked: 100 } });
    });

    it('a held-back pick is not one of its category to check', () => {
      const summary = summarizeBrought(
        { ...NOTHING_SELECTED, findings: new Map([[HELD.id, HELD]]), toCheck: new Set(['demo.caches']) },
        TOTALS,
      );

      expect(summary).toEqual({
        count: 1,
        highest: 'high',
        sizes: sizes(7),
        toCheck: { categories: 1, unticked: 100 },
      });
    });
  });

  describe('positive cases', () => {
    it('a Low category brought counts whole, and a finding brought counts as one', () => {
      const summary = summarizeBrought(
        {
          ...NOTHING_SELECTED,
          brought: new Map([[9, pick('demo.other', 10, 'high')]]),
          toCheck: new Set(['demo.downloads']),
        },
        TOTALS,
      );

      expect(summary).toEqual({ count: 4, highest: 'high', sizes: sizes(3_010), toCheck: NOTHING_TO_CHECK });
    });

    it('a held-back pick counts beside its category brought whole, at High', () => {
      const summary = summarizeBrought(
        {
          ...NOTHING_SELECTED,
          findings: new Map([[HELD.id, { ...HELD, category: 'demo.downloads' }]]),
          toCheck: new Set(['demo.downloads']),
        },
        TOTALS,
      );

      expect(summary).toEqual({ count: 4, highest: 'high', sizes: sizes(3_007), toCheck: NOTHING_TO_CHECK });
    });
  });
});
