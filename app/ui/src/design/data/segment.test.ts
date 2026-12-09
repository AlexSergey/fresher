import { describe, expect, it } from 'vitest';

import { chartLabel, type Segment, type Tone } from './segment';

const segment = (key: string, value: number, size: string): Segment => ({
  key,
  label: key,
  size,
  tone: 'safe',
  value,
});

describe('chartLabel', () => {
  describe('negative cases', () => {
    it('an empty chart is named by its name alone', () => {
      expect(chartLabel('Space found', [])).toBe('Space found');
    });

    it('leaves out a segment of 0', () => {
      expect(chartLabel('Space found', [segment('Caches', 0, '0 B'), segment('Logs', 3, '3 GB')])).toBe(
        'Space found: Logs 3 GB',
      );
    });
  });

  describe('positive cases', () => {
    it('names a suggestion section by its own tone', () => {
      const tones: readonly Tone[] = [
        'suggestion-step',
        'suggestion-tool',
        'suggestion-held',
        'suggestion-only-you',
        'suggestion-holder',
      ];
      const label = chartLabel(
        'Suggestions',
        tones.map((tone, index) => ({ ...segment(tone, index + 1, `${index + 1} GB`), tone })),
      );

      expect(label).toBe(
        'Suggestions: suggestion-step 1 GB, suggestion-tool 2 GB, suggestion-held 3 GB, suggestion-only-you 4 GB, suggestion-holder 5 GB',
      );
    });

    it('lists every segment with its size, in order', () => {
      expect(chartLabel('Space found', [segment('Caches', 42, '42 GB'), segment('Logs', 3, '3 GB')])).toBe(
        'Space found: Caches 42 GB, Logs 3 GB',
      );
    });
  });
});
