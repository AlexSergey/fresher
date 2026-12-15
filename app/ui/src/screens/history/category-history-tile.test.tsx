import { render, screen } from '@testing-library/react';
import { beforeEach, describe, expect, it } from 'vitest';

import type { CategorySeries } from '../../ipc/bindings.generated';

import { setCoreDictionary } from '../../i18n';
import { setMotion } from '../../test/animation';
import { HISTORY, HISTORY_DICTIONARY } from '../../test/history';
import { CategoryHistoryTile } from './category-history-tile';
import { spanOf } from './to-points';

const categoryOf = (category: string): CategorySeries => {
  const found = HISTORY.categories.find((series) => series.category === category);

  if (found === undefined) {
    throw new Error(`The sample history has no ${category}`);
  }

  return found;
};

const caches = categoryOf('demo.caches');
const downloads = categoryOf('demo.downloads');
const logs = categoryOf('demo.logs');

const tile = (series: CategorySeries): void => {
  render(<CategoryHistoryTile {...spanOf(HISTORY.scans)} scans={HISTORY.scans} series={series} />);
};

beforeEach(async () => {
  setCoreDictionary(HISTORY_DICTIONARY);
  await setMotion('off');
});

describe('CategoryHistoryTile', () => {
  describe('negative cases', () => {
    it('has no change line without a change', () => {
      tile(logs);

      expect(screen.getByText('800 MB on Feb 15, 2025')).toBeInTheDocument();
      expect(screen.queryByText(/more since|less since/u)).toBeNull();
    });

    it('is not a button', () => {
      tile(caches);

      expect(screen.queryByRole('button')).toBeNull();
    });
  });

  describe('positive cases', () => {
    it('says how much more since when', () => {
      tile(caches);

      expect(screen.getByText('Example caches')).toBeInTheDocument();
      expect(screen.getByText('9.7 GB on Feb 15, 2025')).toBeInTheDocument();
      expect(screen.getByText('4.2 GB more since Jan 1, 2025')).toHaveAttribute('data-direction', 'grew');
    });

    it('says how much less since when, in green', () => {
      tile(downloads);

      const line = screen.getByText('3 GB less since Jan 1, 2025');

      expect(line).toHaveAttribute('data-direction', 'shrank');
    });

    it("draws its chart in its danger level's colour", () => {
      tile(downloads);

      expect(screen.getByRole('img', { name: 'Example downloads, scan by scan' })).toHaveAttribute(
        'data-tone',
        'medium',
      );
    });

    it('says the newest value is a lower bound when that scan was not read in full', () => {
      tile({ ...logs, latest: 760_000_000, values: logs.values.slice(0, 5) });

      expect(screen.getByText('At least 760 MB on Feb 11, 2025')).toBeInTheDocument();
    });

    it('says a partial value is a lower bound in its dot title', () => {
      tile(logs);

      expect(screen.getByText('Feb 11, 2025: at least 760 MB, not read in full')).toBeInTheDocument();
    });
  });
});
