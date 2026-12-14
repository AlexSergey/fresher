import { stories as storiesOf } from '../../gallery/story';
import { SMALL_TOTAL, SMALL_TOTALS, SUGGESTION_TOTALS, SUGGESTIONS_TOTAL } from '../../test/suggestions-scan';
import { SummaryCard } from './summary-card';

const WIDTH = 820;

const onOpen = (): void => undefined;

// Every section, the ring split by them; and one section alone, on one row with no ring; only small
// things.
export const stories = storiesOf('SummaryCard', {
  'one-section': {
    render: () => (
      <SummaryCard
        onOpen={onOpen}
        total={{ lines: 1, notable: 1, sizes: { ...SUGGESTIONS_TOTAL.sizes, allocated: 1_048_576 } }}
        totals={SUGGESTION_TOTALS.filter(({ section }) => section === 'tool')}
      />
    ),
    width: WIDTH,
  },
  sections: {
    render: () => <SummaryCard onOpen={onOpen} total={SUGGESTIONS_TOTAL} totals={SUGGESTION_TOTALS} />,
    width: WIDTH,
  },
  small: { render: () => <SummaryCard onOpen={onOpen} total={SMALL_TOTAL} totals={SMALL_TOTALS} />, width: WIDTH },
});
