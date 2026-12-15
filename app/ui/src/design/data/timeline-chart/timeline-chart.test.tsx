import { render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import type { TimelinePoint } from './geometry';

import { TimelineChart, type TimelineChartProps } from './timeline-chart';

const point = (
  at: number,
  bytes: null | number,
  link: TimelinePoint['link'] = 'joined',
  hollow = false,
): TimelinePoint => ({
  at,
  bytes,
  hollow,
  link,
});

const POINTS: readonly TimelinePoint[] = [
  point(0, 100, 'none'),
  point(10, 200, 'joined'),
  point(20, 250, 'gap', true),
  point(30, null, 'none'),
];

const chart = (props: Partial<TimelineChartProps> = {}): TimelineChartProps => ({
  dates: { first: 'Oct 1', last: 'Dec 6' },
  describe: ({ bytes }) => `${String(bytes)} used`,
  first: 0,
  label: 'Disk over time',
  last: 30,
  marks: [{ at: 15, label: 'macOS 27.2' }],
  points: POINTS,
  size: 'large',
  tick: (bytes) => `${String(bytes)} B`,
  tone: 'used',
  ...props,
});

// The drawing has no roles but the chart's: its parts are found by their markers.
/* eslint-disable testing-library/no-node-access -- the chart's lines and dots are drawing, without roles */
const all = (selector: string): readonly Element[] => [...document.querySelectorAll(selector)];
/* eslint-enable testing-library/no-node-access */

beforeEach(() => {
  vi.stubGlobal(
    'ResizeObserver',
    class {
      disconnect(): void {
        return;
      }

      observe(): void {
        return;
      }
    },
  );
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('TimelineChart', () => {
  describe('negative cases', () => {
    it('draws no dot for an empty series', () => {
      render(<TimelineChart {...chart({ points: [point(0, null, 'none')] })} />);

      expect(all('[data-dot]')).toHaveLength(0);
      expect(all('[data-segment]')).toHaveLength(0);
      expect(all('[data-label]').filter((node) => node.textContent.endsWith(' B'))).toHaveLength(0);
    });

    it('draws no axis, label or mark when small', () => {
      render(<TimelineChart {...chart({ size: 'small' })} />);

      expect(all('[data-grid]')).toHaveLength(0);
      expect(all('[data-label]')).toHaveLength(0);
      expect(all('[data-mark]')).toHaveLength(0);
      expect(all('[data-dot]')).toHaveLength(3);
    });
  });

  describe('positive cases', () => {
    it('keeps two scans of the same second, without a segment unless the data joins them', () => {
      const error = vi.spyOn(console, 'error').mockImplementation(() => undefined);
      const same = [point(0, 100, 'none'), point(0, 120, 'none'), point(10, 150, 'joined')];

      render(<TimelineChart {...chart({ points: same })} />);

      expect(all('[data-dot]')).toHaveLength(3);
      expect(all('[data-segment]')).toHaveLength(1);
      expect(error).not.toHaveBeenCalled();
      error.mockRestore();
    });

    it('names the chart for assistive technology', () => {
      render(<TimelineChart {...chart()} />);

      expect(screen.getByRole('img', { name: 'Disk over time' })).toBeInTheDocument();
    });

    it('gives each dot its title', () => {
      render(<TimelineChart {...chart()} />);

      expect(all('[data-dot] title').map((node) => node.textContent)).toEqual(['100 used', '200 used', '250 used']);
    });

    it('draws a hollow dot for a partial value', () => {
      render(<TimelineChart {...chart()} />);

      expect(all('[data-dot][data-hollow]')).toHaveLength(1);
    });

    it('draws a mark with its label', () => {
      render(<TimelineChart {...chart()} />);

      expect(all('[data-mark]')).toHaveLength(1);
      expect(screen.getByText('macOS 27.2')).toBeInTheDocument();
    });

    it('draws a dashed line for a gap', () => {
      render(<TimelineChart {...chart()} />);

      const segments = all('[data-segment]');

      expect(segments).toHaveLength(2);
      expect(segments.map((node) => node.hasAttribute('data-dashed'))).toEqual([false, true]);
      expect(segments[1]).toHaveAttribute('stroke-dasharray', '4 4');
    });
  });
});
