import type { JSX } from 'react';

import { stories as storiesOf } from '../../gallery/story';
import { FirstRunCard, type FirstRunState } from './first-run-card';

const ignore = (): void => undefined;

const card = (state: FirstRunState): (() => JSX.Element) =>
  function Story(): JSX.Element {
    return (
      <FirstRunCard
        onCheckAgain={ignore}
        onContinue={ignore}
        onOpenSettings={ignore}
        onReopen={ignore}
        onSkip={ignore}
        state={state}
      />
    );
  };

export const stories = storiesOf('FirstRunCard', {
  asking: { render: card('asking'), width: 720 },
  'not-yet': { render: card('not-yet'), width: 720 },
  on: { render: card('on'), width: 720 },
  waiting: { render: card('waiting'), width: 720 },
});
