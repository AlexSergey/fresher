import type { JSX } from 'react';

import type { Sizes, SuggestionTotal } from '../../ipc/bindings.generated';

import { stories as storiesOf } from '../../gallery/story';
import { setCoreDictionary } from '../../i18n';
import { FINDING_DICTIONARY } from '../../test/finding-fixtures';
import { STORY_DICTIONARY } from '../../test/story-data';
import { LOCKED_FINDING, SUGGESTIONS_DICTIONARY } from '../../test/suggestions-scan';
import { CannotRemoveCard, type CannotRemoveLine } from './cannot-remove';
import { Section } from './section';

const MB = 1_000_000;
const HOME = '/Users/someone';

const sized = (bytes: number): Sizes => ({
  allocated: bytes,
  completeness: 'complete',
  logical: bytes,
  reclaimable: bytes,
});

// What needs an administrator (three items of the system's temporary folder) and the export the user locked.
const LINES: readonly CannotRemoveLine[] = [
  { entries: [], findings: [], items: 3, sizes: sized(35 * MB), why: 'needs-administrator' },
  { entries: [], findings: [LOCKED_FINDING], items: 1, sizes: LOCKED_FINDING.sizes, why: 'locked' },
];

const TOTAL: SuggestionTotal = { lines: 2, notable: 2, section: 'only-you', sizes: sized(155 * MB) };

const ignore = (): void => undefined;

// "Only you can remove" as Suggestions draws it: a row per reason, folded.
const rows = (): JSX.Element => {
  setCoreDictionary({ ...STORY_DICTIONARY, ...FINDING_DICTIONARY, ...SUGGESTIONS_DICTIONARY });

  return (
    <Section total={TOTAL}>
      <CannotRemoveCard home={HOME} lines={LINES} onReveal={ignore} />
    </Section>
  );
};

export const stories = storiesOf('CannotRemove', {
  rows: { render: rows, width: 820 },
});
