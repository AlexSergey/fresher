import type { JSX } from 'react';

import type { Sizes } from '../../ipc/bindings.generated';

import { stories as storiesOf } from '../../gallery/story';
import { createNavigation, NavigationContext } from '../../state/navigation';
import { SMALL_TOTAL, SMALL_TOTALS, SUGGESTION_TOTALS, SUGGESTIONS_TOTAL } from '../../test/suggestions-scan';
import { SuggestionsTile, type SuggestionsTileProps } from './suggestions-tile';

const WIDTH = 820;

const UNSIZED: Sizes = { allocated: 0, completeness: 'complete', logical: 0, reclaimable: 0 };

const tile =
  ({ suggestions, total }: SuggestionsTileProps) =>
  (): JSX.Element => (
    <NavigationContext value={createNavigation()}>
      <SuggestionsTile suggestions={suggestions} total={total} />
    </NavigationContext>
  );

// Clean up's tile after its groups: every section, the bar in their colours; and two steps with no size (the access
// a limited scan missed), with no bar; and only small things.
export const stories = storiesOf('SuggestionsTile', {
  sections: { render: tile({ suggestions: [...SUGGESTION_TOTALS], total: SUGGESTIONS_TOTAL }), width: WIDTH },
  small: { render: tile({ suggestions: [...SMALL_TOTALS], total: SMALL_TOTAL }), width: WIDTH },
  unsized: {
    render: tile({
      suggestions: [{ lines: 2, notable: 2, section: 'step', sizes: UNSIZED }],
      total: { lines: 2, notable: 2, sizes: UNSIZED },
    }),
    width: WIDTH,
  },
});
