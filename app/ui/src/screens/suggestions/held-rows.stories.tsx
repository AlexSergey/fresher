import type { JSX } from 'react';

import type { Finding, LeftOutCount, SuggestionTotal } from '../../ipc/bindings.generated';

import { stories as storiesOf } from '../../gallery/story';
import { setCoreDictionary } from '../../i18n';
import { FINDING_DICTIONARY } from '../../test/finding-fixtures';
import { STORY_DICTIONARY } from '../../test/story-data';
import { HELD_FINDING, heldFinding, RECENT_COUNT, recentOf, SUGGESTIONS_DICTIONARY } from '../../test/suggestions-scan';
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
  notable: 3,
  section: 'held-back',
  sizes: {
    allocated: HELD_FINDING.sizes.allocated + SECOND.sizes.allocated + RECENT_COUNT.sizes.allocated,
    completeness: 'complete',
    logical: HELD_FINDING.sizes.allocated + SECOND.sizes.allocated + RECENT_COUNT.sizes.allocated,
    reclaimable: HELD_FINDING.sizes.allocated + SECOND.sizes.allocated + RECENT_COUNT.sizes.allocated,
  },
};

const ignore = (): void => undefined;

// "Held back for now" as Suggestions draws it over these lines; the findings of the ids `ticked` ticked by the user.
const held =
  (
    total: SuggestionTotal,
    findings: readonly Finding[],
    counts: readonly LeftOutCount[],
    ...ticked: readonly number[]
  ) =>
  (): JSX.Element => {
    setCoreDictionary({ ...STORY_DICTIONARY, ...FINDING_DICTIONARY, ...SUGGESTIONS_DICTIONARY });

    return (
      <Section total={total}>
        <HeldList
          counts={counts}
          findings={findings}
          home={HOME}
          isTicked={({ id }) => ticked.includes(id)}
          minSize={100 * MB}
          notable={total.notable}
          onReveal={ignore}
          onSettings={ignore}
          onToggle={ignore}
          total={findings.length}
        />
      </Section>
    );
  };

const totalOf = (lines: number, notable: number, megabytes: number): SuggestionTotal => ({
  lines,
  notable,
  section: 'held-back',
  sizes: {
    allocated: megabytes * MB,
    completeness: 'complete',
    logical: megabytes * MB,
    reclaimable: megabytes * MB,
  },
});

const TWO: readonly Finding[] = [HELD_FINDING, SECOND];

// Five lines in view (the recent count among them), one large past the fifth folded, two small ones only counted.
const MANY: readonly Finding[] = [
  ...TWO,
  heldFinding(904, 'video-render', 240 * MB),
  heldFinding(905, 'photo-import', 180 * MB),
  heldFinding(906, 'disk-image', 130 * MB),
  heldFinding(907, 'mail-attachments', 64 * MB),
  heldFinding(908, 'print-queue', 12 * MB),
];
const MANY_TOTAL = totalOf(8, 6, 2_020);

const SMALL: readonly Finding[] = [
  heldFinding(907, 'mail-attachments', 64 * MB),
  heldFinding(908, 'print-queue', 12 * MB),
];

export const stories = storiesOf('HeldRows', {
  folded: { render: held(MANY_TOTAL, MANY, [RECENT_COUNT]), width: 820 },
  rows: { render: held(HELD_TOTAL, TWO, [RECENT_COUNT]), width: 820 },
  small: { render: held(totalOf(3, 0, 0), SMALL, [recentOf('temp.old-files', 45 * MB)]), width: 820 },
  ticked: { render: held(HELD_TOTAL, TWO, [RECENT_COUNT], HELD_FINDING.id), width: 820 },
  'ticked-small': { render: held(MANY_TOTAL, MANY, [RECENT_COUNT], 908), width: 820 },
});
