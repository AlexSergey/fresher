import { fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import { setCoreDictionary } from '../../i18n';
import {
  DEMO_INSIGHT,
  DEMO_INSIGHT_DICTIONARY,
  DEMO_INSIGHT_STOPPED,
  DEMO_INSIGHT_UNKNOWN,
} from '../../test/demo-insight';
import { InsightCard } from './insight-card';

// The figures' list: a `dl` has no role to query by, so it is found from its first term.
// eslint-disable-next-line testing-library/no-node-access -- a description list has no role to query by
const figures = (): HTMLElement | null => screen.getAllByRole('term')[0]?.closest('dl') ?? null;

describe('InsightCard', () => {
  beforeEach(() => {
    setCoreDictionary(DEMO_INSIGHT_DICTIONARY);
  });

  describe('negative cases', () => {
    it('shows no figure list when the insight has no figure', () => {
      render(<InsightCard insight={DEMO_INSIGHT_UNKNOWN} onDetails={vi.fn()} />);

      expect(screen.queryByRole('term')).toBeNull();
      expect(screen.getByText('Nothing is known about it.')).toBeVisible();
    });

    it('has no checkbox', () => {
      render(<InsightCard insight={DEMO_INSIGHT} onDetails={vi.fn()} />);

      expect(screen.queryByRole('checkbox')).toBeNull();
    });

    it('draws no bar when the insight has no part', () => {
      render(<InsightCard insight={DEMO_INSIGHT_STOPPED} onDetails={vi.fn()} />);

      expect(screen.queryByRole('img')).toBeNull();
    });

    it('does not mark the figures busy unless told', () => {
      render(<InsightCard insight={DEMO_INSIGHT} onDetails={vi.fn()} />);

      expect(figures()).not.toHaveAttribute('aria-busy');
      expect(screen.getAllByRole('button').map((button) => button.textContent)).toStrictEqual(['Details']);
    });
  });

  describe('positive cases', () => {
    it('shows the title, the summary and every figure with its size', () => {
      render(<InsightCard insight={DEMO_INSIGHT} onDetails={vi.fn()} />);

      expect(screen.getByRole('heading', { level: 3, name: 'Example tool' })).toBeVisible();
      expect(screen.getByText('Made-up data of a made-up tool: a disk file and what is inside it.')).toBeVisible();
      expect(screen.getAllByRole('term').map((term) => term.textContent)).toStrictEqual([
        'Largest it can grow',
        'Takes on the disk',
        'Used inside',
      ]);
      expect(screen.getAllByRole('definition').map((size) => size.textContent)).toStrictEqual([
        expect.stringContaining('68.7 GB'),
        expect.stringContaining('21.5 GB'),
        expect.stringContaining('9.7 GB'),
      ]);
    });

    it("draws the parts as a bar with the core's sizes", () => {
      render(<InsightCard insight={DEMO_INSIGHT} onDetails={vi.fn()} />);

      expect(screen.getByRole('img', { name: /^Example tool: / })).toHaveAccessibleName(
        'Example tool: Build cache 4.3 GB, Unused images 3.2 GB, Unused volumes 1.1 GB',
      );
    });

    it('shows what it is given under the figures', () => {
      render(
        <InsightCard insight={DEMO_INSIGHT} onDetails={vi.fn()}>
          <p>Under the figures</p>
        </InsightCard>,
      );

      expect(screen.getByText('Under the figures')).toBeVisible();
    });

    it('calls onDetails from Details', () => {
      const onDetails = vi.fn();
      render(<InsightCard insight={DEMO_INSIGHT} onDetails={onDetails} />);

      fireEvent.click(screen.getByRole('button', { name: 'Details' }));

      expect(onDetails).toHaveBeenCalledTimes(1);
    });

    it('marks the figures busy and shows the given actions before Details', () => {
      render(
        <InsightCard actions={<button type="button">Act</button>} busy insight={DEMO_INSIGHT} onDetails={vi.fn()} />,
      );

      expect(figures()).toHaveAttribute('aria-busy', 'true');
      expect(screen.getAllByRole('button').map((button) => button.textContent)).toStrictEqual(['Act', 'Details']);
    });
  });
});
