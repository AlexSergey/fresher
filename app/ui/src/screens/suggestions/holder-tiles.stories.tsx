import type { JSX } from 'react';

import type { Insight, SuggestionTotal } from '../../ipc/bindings.generated';

import { stories as storiesOf } from '../../gallery/story';
import { setCoreDictionary } from '../../i18n';
import { STORY_DICTIONARY } from '../../test/story-data';
import { PHOTOS_INSIGHT, SUGGESTIONS_DICTIONARY, SWAP_INSIGHT } from '../../test/suggestions-scan';
import { HolderList } from './holder-tiles';
import { Section } from './section';

const GB = 1_000_000_000;

// Another holder of the user-data module, by its identity and size.
const userData = (identity: string, size: number): Insight => ({
  ...PHOTOS_INSIGHT,
  figures: [{ label: { args: {}, key: 'user-data.figure.size' }, size }],
  identity,
  place: { args: {}, key: `user-data.${identity}.place` },
  size,
  summary: { args: {}, key: `user-data.${identity}.summary` },
  title: { args: {}, key: `user-data.${identity}.title` },
});

// A macOS update waiting, as the core describes it.
const UPDATE: Insight = {
  ...SWAP_INSIGHT,
  identity: 'pending-update',
  place: { args: {}, key: 'core.holder.update.place' },
  size: 12 * GB,
  summary: { args: {}, key: 'core.holder.update.summary' },
  title: { args: {}, key: 'core.holder.update.title' },
};

const HOLDERS = [
  { insight: PHOTOS_INSIGHT, module: 'user-data' },
  { insight: userData('messages-attachments', 6.8 * GB), module: 'user-data' },
  { insight: userData('mail', 3.1 * GB), module: 'user-data' },
  { insight: SWAP_INSIGHT, module: 'core' },
  { insight: UPDATE, module: 'core' },
];

const total = (count: number): SuggestionTotal => {
  const allocated = HOLDERS.slice(0, count).reduce((sum, { insight }) => sum + insight.size, 0);

  return {
    lines: count,
    notable: count,
    section: 'holder',
    sizes: { allocated, completeness: 'complete', logical: allocated, reclaimable: allocated },
  };
};

// "Your data and the system" as Suggestions draws it: the first `count` holders, the last one across both columns when
// it is alone on its row.
const holders = (count: number) => (): JSX.Element => {
  setCoreDictionary({ ...STORY_DICTIONARY, ...SUGGESTIONS_DICTIONARY });

  return (
    <Section total={total(count)}>
      <HolderList holders={HOLDERS.slice(0, count)} />
    </Section>
  );
};

export const stories = storiesOf('HolderTiles', {
  even: { render: holders(4), width: 820 },
  'one-wide': { render: holders(5), width: 820 },
});
