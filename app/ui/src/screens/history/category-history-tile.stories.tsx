import type { JSX } from 'react';

import type { CategorySeries } from '../../ipc/bindings.generated';

import { stories as storiesOf } from '../../gallery/story';
import { setCoreDictionary } from '../../i18n';
import { HISTORY, HISTORY_DICTIONARY } from '../../test/history';
import { CategoryHistoryTile } from './category-history-tile';
import { spanOf } from './to-points';

const tile = (series: CategorySeries | undefined): { readonly render: () => JSX.Element; readonly width: number } => ({
  render: function Story(): JSX.Element {
    setCoreDictionary(HISTORY_DICTIONARY);

    return series === undefined ? (
      <></>
    ) : (
      <CategoryHistoryTile {...spanOf(HISTORY.scans)} scans={HISTORY.scans} series={series} />
    );
  },
  width: 280,
});

// A category over time: grew in the accent, shrank in green, and one with a partial scan and no change line.
export const stories = storiesOf('CategoryHistoryTile', {
  grew: tile(HISTORY.categories[0]),
  partialNoChange: tile(HISTORY.categories[3]),
  shrank: tile(HISTORY.categories[1]),
});
