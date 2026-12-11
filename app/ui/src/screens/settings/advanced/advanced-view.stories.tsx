import type { JSX } from 'react';

import type { Diagnostics } from '../../../ipc/bindings.generated';

import { stories as storiesOf } from '../../../gallery/story';
import { setCoreDictionary } from '../../../i18n';
import { ACCESS_DICTIONARY, DEMO_MODULES } from '../../../test/demo-scan';
import { BEFORE_A_SCAN, WITH_PROBLEMS } from '../../../test/diagnostics';
import { AdvancedView } from './advanced-view';

const ignore = (): void => undefined;

const DICTIONARY = {
  ...ACCESS_DICTIONARY,
  'core.access.state.granted': 'Allowed',
  'core.access.state.not-asked': 'Not asked yet',
  'core.problem.module-failed': 'The Demo module could not finish.',
  'core.problem.scan-stopped': 'The scan was stopped before it finished.',
};

const INFO = {
  build: { kind: 'release' },
  flags: { high: 'offered', largest: 'shown' },
  home: '/Users/someone',
  now: 1_735_689_600,
  version: '0.4.0',
} as const;

const page = (diagnostics: Diagnostics, switching = false): (() => JSX.Element) =>
  function Story(): JSX.Element {
    // Set here, so a story shown alone has its texts whatever else the gallery loads.
    setCoreDictionary(DICTIONARY);

    return (
      <AdvancedView
        diagnostics={diagnostics}
        info={INFO}
        modules={DEMO_MODULES}
        onOpenPermissions={ignore}
        onOpenReport={ignore}
        onRecord={ignore}
        switching={switching}
      />
    );
  };

export const stories = storiesOf('AdvancedPage', {
  'before-a-scan': { render: page(BEFORE_A_SCAN), width: 640 },
  recording: { render: page({ ...WITH_PROBLEMS, problems: { dropped: 0, problems: [] } }), width: 640 },
  'with-problems': { render: page(WITH_PROBLEMS), width: 640 },
});
