import type { JSX } from 'react';

import type { Finding, SuggestionTotal } from '../../ipc/bindings.generated';

import { stories as storiesOf } from '../../gallery/story';
import { setCoreDictionary } from '../../i18n';
import { FINDING_DICTIONARY } from '../../test/finding-fixtures';
import { STORY_DICTIONARY } from '../../test/story-data';
import { HELD_FINDING, RECENT_COUNT, SUGGESTIONS_DICTIONARY } from '../../test/suggestions-scan';
import { HeldList } from './held-rows';
import { Section } from './section';

const MB = 1_000_000;
const HOME = '/Users/someone';

// Another temporary item changed lately, smaller.
const SECOND: Finding = {
  ...HELD_FINDING,
  id: 903,
  sizes: { allocated: 260 * MB, completeness: 'complete', logical: 260 * MB, reclaimable: 260 * MB },
  subject: { kind: 'path', value: `${HOME}/Library/Caches/TemporaryItems/export-preview` },
  title: { args: { name: { kind: 'text', value: 'export-preview' } }, key: 'temp.finding.title' },
};

// The section's total: the two held-back findings and the recent count.
const HELD_TOTAL: SuggestionTotal = {
  lines: 3,
  section: 'held-back',
  sizes: {
    allocated: HELD_FINDING.sizes.allocated + SECOND.sizes.allocated + RECENT_COUNT.sizes.allocated,
    completeness: 'complete',
    logical: HELD_FINDING.sizes.allocated + SECOND.sizes.allocated + RECENT_COUNT.sizes.allocated,
    reclaimable: HELD_FINDING.sizes.allocated + SECOND.sizes.allocated + RECENT_COUNT.sizes.allocated,
  },
};

const ignore = (): void => undefined;

// "Held back for now" as Suggestions draws it: two rows and the recent count's folded line; the first row ticked by
// the user when `ticked`.
const held = (ticked: boolean) => (): JSX.Element => {
  setCoreDictionary({ ...STORY_DICTIONARY, ...FINDING_DICTIONARY, ...SUGGESTIONS_DICTIONARY });

  return (
    <Section total={HELD_TOTAL}>
      <HeldList
        counts={[RECENT_COUNT]}
        findings={[HELD_FINDING, SECOND]}
        home={HOME}
        isTicked={(finding) => ticked && finding.id === HELD_FINDING.id}
        onReveal={ignore}
        onToggle={ignore}
        total={2}
      />
    </Section>
  );
};

export const stories = storiesOf('HeldRows', {
  rows: { render: held(false), width: 820 },
  ticked: { render: held(true), width: 820 },
});
