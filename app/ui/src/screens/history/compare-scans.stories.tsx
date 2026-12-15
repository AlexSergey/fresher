import type { JSX } from 'react';

import type { ScanComparison } from '../../ipc/bindings.generated';

import { stories as storiesOf } from '../../gallery/story';
import { setCoreDictionary } from '../../i18n';
import { COMPARISON, COMPARISON_NOTES, COMPARISON_NOTHING, HISTORY, HISTORY_DICTIONARY } from '../../test/history';
import { CompareScans } from './compare-scans';

const nothing = (): void => undefined;

const compare = (
  comparison: ScanComparison,
  width: number,
): { readonly render: () => JSX.Element; readonly width: number } => ({
  render: function Story(): JSX.Element {
    setCoreDictionary(HISTORY_DICTIONARY);

    return (
      <CompareScans
        busy={false}
        comparison={comparison}
        onChoose={nothing}
        pair={{ from: comparison.from, to: comparison.to }}
        scans={HISTORY.scans}
      />
    );
  },
  width,
});

// Two scans compared: every part, in a wide window (lists side by side) and the narrowest
// (one under the other); more lines than shown; the three notes with macOS and no disk part; and nothing moved by the threshold.
export const stories = storiesOf('CompareScans', {
  moreLines: compare({ ...COMPARISON, moreCategories: 2, morePlaces: 5 }, 860),
  narrow: compare(COMPARISON, 620),
  notes: compare(COMPARISON_NOTES, 860),
  nothing: compare(COMPARISON_NOTHING, 860),
  wide: compare(COMPARISON, 860),
});
