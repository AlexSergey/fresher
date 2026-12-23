import { describe, expect, it } from 'vitest';

import { timeText } from './time-text';

describe('timeText', () => {
  describe('negative cases', () => {
    it('never rounds up to a minute or an hour that is not over', () => {
      expect(timeText(59)).toBe('59 s');
      expect(timeText(119)).toBe('1 min');
      expect(timeText(3599)).toBe('59 min');
    });
  });

  describe('positive cases', () => {
    it.each([
      [5, '5 s'],
      [60, '1 min'],
      [3600, '1 h 0 min'],
      [7320, '2 h 2 min'],
    ])('writes %i seconds', (seconds, text) => {
      expect(timeText(seconds)).toBe(text);
    });
  });
});
