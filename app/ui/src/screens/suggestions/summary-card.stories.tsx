import { stories as storiesOf } from '../../gallery/story';
import { SUGGESTION_TOTALS, SUGGESTIONS_TOTAL } from '../../test/suggestions-scan';
import { SummaryCard } from './summary-card';

const WIDTH = 820;

// Every section, the ring split by them; and one section alone, on one row with no ring.
export const stories = storiesOf('SummaryCard', {
  'one-section': {
    render: () => (
      <SummaryCard
        total={{ lines: 1, sizes: { ...SUGGESTIONS_TOTAL.sizes, allocated: 1_048_576 } }}
        totals={SUGGESTION_TOTALS.filter(({ section }) => section === 'tool')}
      />
    ),
    width: WIDTH,
  },
  sections: { render: () => <SummaryCard total={SUGGESTIONS_TOTAL} totals={SUGGESTION_TOTALS} />, width: WIDTH },
});
