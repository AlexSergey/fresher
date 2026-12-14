import { describe, expect, it } from 'vitest';

import type { Completeness, Sizes } from '../../ipc/bindings.generated';

import { foldLines, type SizedLine, takesNothing } from './fold';

const MB = 1_000_000;
const THRESHOLD = 100 * MB;

const sized = (megabytes: number, completeness: Completeness = 'complete'): Sizes => ({
  allocated: megabytes * MB,
  completeness,
  logical: megabytes * MB,
  reclaimable: megabytes * MB,
});

type Line = SizedLine & { readonly name: string };

const line = (name: string, sizes: Sizes, more: Partial<Line> = {}): Line => ({
  name,
  path: null,
  pinned: false,
  sizes,
  ...more,
});

const names = (lines: readonly Line[]): readonly string[] => lines.map(({ name }) => name);

const SIX_LARGE = [600, 500, 400, 300, 200, 150].map((megabytes) => line(String(megabytes), sized(megabytes)));

describe('takesNothing', () => {
  describe('negative cases', () => {
    it('an incomplete zero or a byte on the disk is not nothing', () => {
      expect(takesNothing(sized(0, 'partial'))).toBe(false);
      expect(takesNothing(sized(0, 'unknown'))).toBe(false);
      expect(takesNothing({ ...sized(0), allocated: 1 })).toBe(false);
    });
  });

  describe('positive cases', () => {
    it('a complete zero on the disk is nothing, whatever its logical size', () => {
      expect(takesNothing({ ...sized(0), logical: 5 * MB })).toBe(true);
    });
  });
});

describe('foldLines', () => {
  describe('negative cases', () => {
    it('folds nothing when five large lines or fewer are there', () => {
      const fold = foldLines(SIX_LARGE.slice(0, 5), THRESHOLD);

      expect(fold.shown).toHaveLength(5);
      expect(fold).toMatchObject({ count: 0, folded: [], sizes: sized(0) });
    });

    it('drops a complete zero and folds an incomplete one', () => {
      const fold = foldLines([line('zero', sized(0)), line('unread', sized(0, 'partial'))], THRESHOLD);

      expect(names(fold.shown)).toStrictEqual([]);
      expect(names(fold.folded)).toStrictEqual(['unread']);
      expect(fold.count).toBe(1);
      expect(fold.sizes.completeness).toBe('partial');
    });

    it('drops a complete zero even when it is pinned', () => {
      const fold = foldLines([line('zero', sized(0), { pinned: true })], THRESHOLD);

      expect(fold).toMatchObject({ count: 0, folded: [], shown: [] });
    });

    it('shows none when every line is under the threshold', () => {
      const fold = foldLines([line('a', sized(40)), line('b', sized(99))], THRESHOLD);

      expect(names(fold.shown)).toStrictEqual([]);
      expect(names(fold.folded)).toStrictEqual(['b', 'a']);
      expect(fold.sizes).toStrictEqual(sized(139));
    });

    it("does not add a nested path's bytes twice", () => {
      const fold = foldLines(
        [
          line('seen', sized(200), { path: '/tmp/seen' }),
          line('in seen', sized(50), { path: '/tmp/seen/part' }),
          line('outer', sized(40), { path: '/tmp/outer' }),
          line('in outer', sized(30), { path: '/tmp/outer/deep/part' }),
        ],
        THRESHOLD,
      );

      expect(fold.count).toBe(3);
      expect(fold.sizes).toStrictEqual(sized(40));
    });

    it('counts two lines about one path once', () => {
      const fold = foldLines(
        [line('a', sized(40), { path: '/tmp/same' }), line('b', sized(40), { path: '/tmp/same' })],
        THRESHOLD,
      );

      expect(fold.count).toBe(2);
      expect(fold.sizes).toStrictEqual(sized(40));
    });

    it('does not blame the list for a size that is not known in full', () => {
      const unread = line('unread', sized(40, 'partial'));

      expect(foldLines([unread], THRESHOLD).onlyUnlisted).toBe(false);
      expect(foldLines([unread], THRESHOLD, 3).onlyUnlisted).toBe(false);
      expect(foldLines([line('small', sized(40))], THRESHOLD).onlyUnlisted).toBe(false);
    });

    it('a path that only starts with the name of another is not inside it', () => {
      const fold = foldLines(
        [line('a', sized(40), { path: '/tmp/build' }), line('b', sized(30), { path: '/tmp/build-2' })],
        THRESHOLD,
      );

      expect(fold.sizes).toStrictEqual(sized(70));
    });
  });

  describe('positive cases', () => {
    it('shows the five largest and folds the sixth', () => {
      const fold = foldLines([...SIX_LARGE].reverse(), THRESHOLD);

      expect(names(fold.shown)).toStrictEqual(['600', '500', '400', '300', '200']);
      expect(names(fold.folded)).toStrictEqual(['150']);
      expect(fold).toMatchObject({ count: 1, sizes: sized(150) });
    });

    it('shows a line exactly at the threshold', () => {
      const under = { ...sized(100), allocated: THRESHOLD - 1 };
      const fold = foldLines([line('under', under), line('at', sized(100))], THRESHOLD);

      expect(names(fold.shown)).toStrictEqual(['at']);
      expect(names(fold.folded)).toStrictEqual(['under']);
    });

    it('pinning one of the five largest changes nothing in view', () => {
      const ticked = SIX_LARGE.map((one) => (one.name === '400' ? { ...one, pinned: true } : one));
      const fold = foldLines(ticked, THRESHOLD);

      expect(names(fold.shown)).toStrictEqual(['600', '500', '400', '300', '200']);
      expect(names(fold.folded)).toStrictEqual(['150']);
    });

    it('a pinned line past the five is in view beside them', () => {
      const ticked = SIX_LARGE.map((one) => (one.name === '150' ? { ...one, pinned: true } : one));
      const fold = foldLines(ticked, THRESHOLD);

      expect(names(fold.shown)).toStrictEqual(['600', '500', '400', '300', '200', '150']);
      expect(fold.count).toBe(0);
    });

    it('a small pinned line stays in view and pushes none of the five out', () => {
      const fold = foldLines([...SIX_LARGE, line('small', sized(3), { pinned: true })], THRESHOLD);

      expect(names(fold.shown)).toStrictEqual(['600', '500', '400', '300', '200', 'small']);
      expect(names(fold.folded)).toStrictEqual(['150']);
    });

    it('counts the lines not listed and marks the size incomplete', () => {
      const fold = foldLines([line('large', sized(200)), line('small', sized(40))], THRESHOLD, 28);

      expect(fold.count).toBe(29);
      expect(fold.sizes).toStrictEqual(sized(40, 'partial'));
      expect(fold.onlyUnlisted).toBe(true);
    });
  });
});
