import { describe, expect, it } from 'vitest';

import type { CategoryTotal, DangerLevel, Finding } from '../../ipc/bindings.generated';

import { NOTHING_SELECTED } from '../../state/selection';
import { findingOf } from '../../test/finding-fixtures';
import { reviewGroups, reviewLevels } from './review-groups';

const total = (category: string, level: DangerLevel, count: number, allocated: number): CategoryTotal => ({
  category,
  count,
  highestDanger: level,
  sizes: { allocated, completeness: 'complete', logical: allocated, reclaimable: allocated },
});

// A "Look before removing" category of 3 findings, 3,000 bytes in all.
const PHOTOS = total('demo.photos', 'medium', 3, 3_000);

const CACHES = total('demo.caches', 'safe', 2, 5_000);

const LOGS = total('demo.logs', 'low', 1, 9_000);

const ARCHIVES = total('demo.archives', 'safe', 1, 8_000);

const PHOTO = findingOf({ bytes: 1_000, category: 'demo.photos', id: 7, level: 'medium', name: 'holiday.jpg' });

const CACHE = findingOf({ bytes: 2_000, category: 'demo.caches', id: 3, level: 'safe', name: 'cache' });

const TOTALS = [PHOTOS, CACHES, LOGS, ARCHIVES];

// Changed lately: held back, so its category (`demo.temp`, nothing offered) has no total; at High, with the module's
// left-out reason as its own.
const HELD: Finding = {
  ...findingOf({ bytes: 4_000, category: 'demo.temp', id: 30, level: 'high', name: 'fresh' }),
  hold: 'recent',
  reason: { args: {}, key: 'demo.left-out.recent' },
};

// Held back in `demo.photos`, a category to check.
const HELD_PHOTO: Finding = { ...HELD, category: 'demo.photos', id: 31 };

const selected = (...categories: readonly string[]): typeof NOTHING_SELECTED => ({
  ...NOTHING_SELECTED,
  categories: new Map(categories.map((category) => [category, new Map()])),
});

describe('reviewGroups', () => {
  describe('negative cases', () => {
    it('a category to check with no tick sums to nothing, all of it unchecked', () => {
      const [group] = reviewGroups({ ...NOTHING_SELECTED, toCheck: new Set(['demo.photos']) }, [PHOTOS]);

      expect(group).toMatchObject({
        category: 'demo.photos',
        count: 0,
        highest: 'medium',
        rows: { kind: 'to-check', listed: 3, ticked: new Map() },
        sizes: { allocated: 0, completeness: 'complete', logical: 0, reclaimable: 0 },
        unchecked: 3,
      });
    });

    it('a picked finding not ticked yet is shown, summing to nothing, at its own level', () => {
      const [group] = reviewGroups({ ...NOTHING_SELECTED, brought: new Map([[PHOTO.id, PHOTO]]) }, TOTALS);

      expect(group).toMatchObject({
        category: 'demo.photos',
        count: 0,
        highest: 'medium',
        rows: { findings: [PHOTO], kind: 'picked', ticked: new Map() },
        sizes: { allocated: 0 },
        unchecked: 1,
        whole: { allocated: 1_000 },
      });
    });

    it('a category ticked whole with every item ticked off stays shown', () => {
      const [group] = reviewGroups(
        { ...NOTHING_SELECTED, categories: new Map([['demo.caches', new Map([[CACHE.id, CACHE]])]]) },
        [total('demo.caches', 'safe', 1, 2_000)],
      );

      expect(group).toMatchObject({ category: 'demo.caches', count: 0, unchecked: 1 });
    });

    it('a category to check the overview no longer lists is not shown', () => {
      expect(reviewGroups({ ...NOTHING_SELECTED, toCheck: new Set(['demo.photos']) }, [])).toStrictEqual([]);
    });

    it('a held-back pick is not one of its category to check', () => {
      const groups = reviewGroups(
        { ...NOTHING_SELECTED, findings: new Map([[HELD_PHOTO.id, HELD_PHOTO]]), toCheck: new Set(['demo.photos']) },
        TOTALS,
      );

      expect(groups.map(({ category, count, rows }) => [category, rows.kind, count])).toStrictEqual([
        ['demo.photos', 'to-check', 0],
        ['demo.photos', 'picked', 1],
      ]);
      expect(groups[0]?.unchecked).toBe(3);
    });

    it('an ordinary pick is not drawn at High beside a held-back pick of its category', () => {
      const groups = reviewGroups(
        {
          ...NOTHING_SELECTED,
          findings: new Map([
            [HELD_PHOTO.id, HELD_PHOTO],
            [PHOTO.id, PHOTO],
          ]),
        },
        TOTALS,
      );

      expect(
        groups.map(({ category, highest, rows }) => [category, rows.kind === 'picked' && rows.held, highest]),
      ).toStrictEqual([
        ['demo.photos', false, 'medium'],
        ['demo.photos', true, 'high'],
      ]);
    });
  });

  describe('positive cases', () => {
    it('a held pick of a category without a total is listed', () => {
      const [group, ...rest] = reviewGroups({ ...NOTHING_SELECTED, findings: new Map([[HELD.id, HELD]]) }, TOTALS);

      expect(rest).toStrictEqual([]);
      expect(group).toMatchObject({
        category: 'demo.temp',
        count: 1,
        highest: 'high',
        rows: { findings: [HELD], held: true, kind: 'picked' },
        sizes: { allocated: 4_000 },
        unchecked: 0,
      });
      expect(group?.rows.kind === 'picked' ? group.rows.findings[0]?.reason.key : null).toBe('demo.left-out.recent');
    });

    it('a picked finding ticked in Review goes, the others of its tile stay listed', () => {
      const other = { ...PHOTO, id: 8, sizes: { ...PHOTO.sizes, allocated: 500 } };
      const [group] = reviewGroups(
        { ...NOTHING_SELECTED, brought: new Map([[other.id, other]]), findings: new Map([[PHOTO.id, PHOTO]]) },
        TOTALS,
      );

      expect(group).toMatchObject({ count: 1, sizes: { allocated: 1_000 }, unchecked: 1, whole: { allocated: 1_500 } });
      expect(group?.rows).toMatchObject({ findings: [PHOTO, other], kind: 'picked' });
    });

    it('a category to check is listed with its ticked items', () => {
      const ticked = new Map([[PHOTO.id, PHOTO]]);
      const groups = reviewGroups({ ...NOTHING_SELECTED, findings: ticked, toCheck: new Set(['demo.photos']) }, [
        PHOTOS,
      ]);

      expect(groups).toHaveLength(1);
      expect(groups[0]?.rows).toStrictEqual({ kind: 'to-check', listed: 3, ticked });
      expect(groups[0]?.count).toBe(1);
      expect(groups[0]?.unchecked).toBe(2);
      expect(groups[0]?.sizes.allocated).toBe(1_000);
    });

    it('orders the groups Safe to High, largest first within one', () => {
      const groups = reviewGroups(
        { ...selected('demo.logs', 'demo.caches', 'demo.archives'), toCheck: new Set(['demo.photos']) },
        TOTALS,
      );

      expect(groups.map((group) => group.category)).toStrictEqual([
        'demo.archives',
        'demo.caches',
        'demo.logs',
        'demo.photos',
      ]);
    });

    it("a selected category's items ticked off count as unchecked", () => {
      const [group] = reviewGroups(
        { ...NOTHING_SELECTED, categories: new Map([['demo.caches', new Map([[CACHE.id, CACHE]])]]) },
        TOTALS,
      );

      expect(group?.count).toBe(1);
      expect(group?.unchecked).toBe(1);
      expect(group?.sizes.allocated).toBe(3_000);
    });
  });
});

describe('reviewLevels', () => {
  describe('negative cases', () => {
    it('leaves out a group with no category', () => {
      expect(
        reviewLevels(reviewGroups(selected('demo.logs'), TOTALS), TOTALS).map((level) => level.level),
      ).toStrictEqual(['low']);
      expect(reviewLevels([], TOTALS)).toStrictEqual([]);
    });
  });

  describe('positive cases', () => {
    it('sums each group with the store rule and counts what is not checked', () => {
      const selection = {
        ...selected('demo.caches', 'demo.archives', 'demo.logs'),
        findings: new Map([[PHOTO.id, PHOTO]]),
        toCheck: new Set(['demo.photos']),
      };

      expect(reviewLevels(reviewGroups(selection, TOTALS), TOTALS)).toStrictEqual([
        {
          level: 'safe',
          sizes: { allocated: 13_000, completeness: 'complete', logical: 13_000, reclaimable: 13_000 },
          unchecked: 0,
        },
        {
          level: 'low',
          sizes: { allocated: 9_000, completeness: 'complete', logical: 9_000, reclaimable: 9_000 },
          unchecked: 0,
        },
        {
          level: 'medium',
          sizes: { allocated: 1_000, completeness: 'complete', logical: 1_000, reclaimable: 1_000 },
          unchecked: 2,
        },
      ]);
    });
  });
});
