import type { JSX } from 'react';

import type { SuggestionTotal } from '../../ipc/bindings.generated';

import { Announcer } from '../../design/feedback/announcer/announcer';
import { stories as storiesOf } from '../../gallery/story';
import { setCoreDictionary } from '../../i18n';
import { DOCKER_DESKTOP_STOPPED_INSIGHT, DOCKER_DICTIONARY, ORBSTACK_INSIGHT } from '../../test/docker-scan';
import { STORY_DICTIONARY } from '../../test/story-data';
import { Section } from './section';
import { StepGrid } from './step-tiles';
import { ToolCard, ToolHint } from './tool-cards';

// The section's total: OrbStack's and Docker Desktop's disk files.
const TOOL_TOTAL: SuggestionTotal = {
  lines: 2,
  notable: 2,
  section: 'tool',
  sizes: {
    allocated: ORBSTACK_INSIGHT.size + DOCKER_DESKTOP_STOPPED_INSIGHT.size,
    completeness: 'complete',
    logical: ORBSTACK_INSIGHT.size + DOCKER_DESKTOP_STOPPED_INSIGHT.size,
    reclaimable: ORBSTACK_INSIGHT.size + DOCKER_DESKTOP_STOPPED_INSIGHT.size,
  },
};

// "Your tools" with OrbStack answered and Docker Desktop stopped, and the hint under them, as Suggestions draws it;
// OrbStack being asked again when `asking`.
const tools = (asking: boolean) => (): JSX.Element => {
  setCoreDictionary({ ...STORY_DICTIONARY, ...DOCKER_DICTIONARY });

  return (
    <Announcer>
      <Section total={TOOL_TOTAL}>
        <StepGrid>
          <li>
            <ToolCard
              asking={asking}
              insight={ORBSTACK_INSIGHT}
              onCheck={() => undefined}
              onDetails={() => undefined}
            />
          </li>
          <li>
            <ToolCard
              asking={false}
              insight={DOCKER_DESKTOP_STOPPED_INSIGHT}
              onCheck={() => undefined}
              onDetails={() => undefined}
            />
          </li>
        </StepGrid>
        <ToolHint />
      </Section>
    </Announcer>
  );
};

export const stories = storiesOf('ToolCard', {
  asking: { render: tools(true), width: 820 },
  tools: { render: tools(false), width: 820 },
});
