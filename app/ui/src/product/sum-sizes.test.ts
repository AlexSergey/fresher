import { describe, expect, it } from 'vitest';

import type { Completeness, Sizes } from '../ipc/bindings.generated';

import { addSizes, LARGEST_SIZE, NO_SIZES } from './sum-sizes';

const sized = (bytes: number, completeness: Completeness = 'complete'): Sizes => ({
  allocated: bytes,
  completeness,
  logical: bytes,
  reclaimable: bytes,
});

describe('addSizes', () => {
  describe('negative cases', () => {
    it('is never more sure than the weaker of the two, whichever comes first', () => {
      expect(addSizes(sized(1, 'partial'), sized(2, 'unknown')).completeness).toBe('unknown');
      expect(addSizes(sized(1, 'unknown'), sized(2, 'partial')).completeness).toBe('unknown');
      expect(addSizes(sized(1), sized(2, 'partial')).completeness).toBe('partial');
    });

    it('stays at the largest size the interface holds exactly', () => {
      expect(addSizes(sized(LARGEST_SIZE), sized(10))).toStrictEqual(sized(LARGEST_SIZE));
    });
  });

  describe('positive cases', () => {
    it('adds every byte count', () => {
      expect(addSizes({ ...sized(1), logical: 5 }, sized(2))).toStrictEqual({ ...sized(3), logical: 7 });
      expect(addSizes(NO_SIZES, sized(2))).toStrictEqual(sized(2));
    });
  });
});
