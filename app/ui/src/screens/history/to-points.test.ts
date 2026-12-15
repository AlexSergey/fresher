import { describe, expect, it } from 'vitest';

import { HISTORY, HISTORY_SCANS } from '../../test/history';
import { marksOf, pointsOf, spanOf } from './to-points';

describe('to-points', () => {
  describe('negative cases', () => {
    it('marks nothing when no scan has a macOS version', () => {
      expect(marksOf(HISTORY_SCANS.filter(({ macos }) => macos === null))).toEqual([]);
    });

    it('makes a point with no size and no link for a scan the series has no value for', () => {
      expect(pointsOf(HISTORY_SCANS.slice(0, 1), [])).toEqual([
        { at: HISTORY_SCANS[0]?.at, bytes: null, hollow: false, link: 'none' },
      ]);
    });

    it('spans nothing without a scan', () => {
      expect(spanOf([])).toEqual({ first: 0, last: 0 });
    });
  });

  describe('positive cases', () => {
    it('gives each scan its time and the core value, link and partial flag as they are', () => {
      const points = pointsOf(HISTORY.scans, HISTORY.categories[2]?.values ?? []);

      expect(points).toHaveLength(6);
      expect(points[3]).toEqual({ at: HISTORY.scans[3]?.at, bytes: 780_000_000, hollow: false, link: 'gap' });
      expect(points[4]).toMatchObject({ bytes: 760_000_000, hollow: true });
    });

    it('marks the scan whose macOS version the core gave', () => {
      expect(marksOf(HISTORY.scans)).toEqual([{ at: HISTORY.scans[3]?.at, label: 'macOS 27.2' }]);
    });

    it('spans from the first scan to the last', () => {
      expect(spanOf(HISTORY.scans)).toEqual({ first: HISTORY.scans[0]?.at, last: HISTORY.scans[5]?.at });
    });

    it('spans from the earliest scan to the latest, whatever their order', () => {
      expect(spanOf(HISTORY.scans.toReversed())).toEqual({
        first: HISTORY.scans[0]?.at,
        last: HISTORY.scans[5]?.at,
      });
    });
  });
});
