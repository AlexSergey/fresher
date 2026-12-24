import type { JSX } from 'react';

import type { LeftOutCount, SuggestionTotal } from '../../ipc/bindings.generated';

import { stories as storiesOf } from '../../gallery/story';
import { setCoreDictionary } from '../../i18n';
import { CoreContext, createCoreStore } from '../../state/store';
import { ACCESS_DICTIONARY } from '../../test/demo-scan';
import { leftOutEntry } from '../../test/left-out';
import { STORY_DICTIONARY } from '../../test/story-data';
import { quitStep, STEP_COUNT, SUGGESTIONS_DICTIONARY } from '../../test/suggestions-scan';
import { Section } from './section';
import { CoverageStepTile, StepGrid, StepList, StepTile } from './step-tiles';

const MB = 1_000_000;
const HOME = '/Users/someone';

// Music is open too: three of its caches, the largest listed, the others only counted.
const MUSIC: LeftOutCount = {
  ...STEP_COUNT,
  items: 3,
  shown: [
    leftOutEntry(
      { args: { app: { kind: 'text', value: 'Music' } }, key: 'app-caches.title.own' },
      `${HOME}/Library/Caches/com.example.music`,
      { allocated: 980 * MB, completeness: 'complete', logical: 980 * MB, reclaimable: 980 * MB },
    ),
  ],
  sizes: { allocated: 1_240 * MB, completeness: 'complete', logical: 1_240 * MB, reclaimable: 1_240 * MB },
  step: {
    args: { size: { kind: 'size', value: 1_240 * MB }, subject: { kind: 'text', value: 'Music' } },
    key: 'app-caches.left-out.app-open.step',
  },
  subject: 'Music',
};

// The section's total: Slack's and Music's caches.
const STEP_TOTAL: SuggestionTotal = {
  lines: 2,
  notable: 2,
  section: 'step',
  sizes: { allocated: 1_860 * MB, completeness: 'complete', logical: 1_860 * MB, reclaimable: 1_860 * MB },
};

// The section with two steps, as Suggestions draws it; the second one's items opened when `open`.
const steps = (open: boolean) => (): JSX.Element => {
  setCoreDictionary({ ...STORY_DICTIONARY, ...SUGGESTIONS_DICTIONARY });

  return (
    <Section total={STEP_TOTAL}>
      <StepGrid>
        <StepTile count={STEP_COUNT} home={HOME} icon="cache" />
        <StepTile count={MUSIC} home={HOME} icon="cache" open={open} />
      </StepGrid>
    </Section>
  );
};

// The section with the steps a limited scan needs, then Slack's: Desktop not looked at (the opt-in) and Full Disk
// Access off (the permission card), each across the grid and titled with its step. The store is only there for the
// notices' actions, which a story never takes.
const coverage = function Story(): JSX.Element {
  setCoreDictionary({ ...STORY_DICTIONARY, ...SUGGESTIONS_DICTIONARY, ...ACCESS_DICTIONARY });

  return (
    <CoreContext value={createCoreStore()}>
      <Section total={{ ...STEP_TOTAL, lines: 3, notable: 3, sizes: STEP_COUNT.sizes }}>
        <StepGrid>
          <CoverageStepTile
            current="not-asked"
            entry={{ access: 'not-asked', capability: { kind: 'folder', value: 'desktop' }, folders: 0 }}
            id="desktop"
          />
          <CoverageStepTile
            current="denied"
            entry={{ access: null, capability: { kind: 'all-files' }, folders: 312 }}
            id="all-files"
          />
          <StepTile count={STEP_COUNT} home={HOME} icon="cache" />
        </StepGrid>
      </Section>
    </CoreContext>
  );
};

// The section over open apps with caches of these sizes, in MB, as Suggestions splits them: the large ones in view.
const quitting =
  (notable: number, ...sizes: readonly (readonly [app: string, megabytes: number])[]) =>
  (): JSX.Element => {
    setCoreDictionary({ ...STORY_DICTIONARY, ...SUGGESTIONS_DICTIONARY });
    const bytes = sizes.reduce((sum, [, megabytes]) => (megabytes < 100 ? sum : sum + megabytes * MB), 0);

    return (
      <Section
        total={{
          lines: sizes.length,
          notable,
          section: 'step',
          sizes: { allocated: bytes, completeness: 'complete', logical: bytes, reclaimable: bytes },
        }}
      >
        <StepList
          counts={sizes.map(([app, megabytes]) => quitStep(app, app, megabytes * MB))}
          coverage={[]}
          home={HOME}
          iconFor={() => 'cache'}
          minSize={100 * MB}
          onSettings={() => undefined}
        />
      </Section>
    );
  };

export const stories = storiesOf('StepTile', {
  coverage: { render: coverage, width: 820 },
  folded: {
    render: quitting(
      6,
      ['Slack', 620],
      ['Music', 480],
      ['Photos', 350],
      ['Mail', 240],
      ['Notes', 180],
      ['Maps', 120],
      ['Books', 35],
    ),
    width: 820,
  },
  opened: { render: steps(true), width: 820 },
  small: { render: quitting(0, ['Notes', 60], ['Books', 35]), width: 820 },
  steps: { render: steps(false), width: 820 },
});
