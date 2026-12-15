import type { JSX } from 'react';

import type { HistoryFinding } from '../../ipc/bindings.generated';

import { stories as storiesOf } from '../../gallery/story';
import { setCoreDictionary } from '../../i18n';
import { HISTORY, HISTORY_DICTIONARY } from '../../test/history';
import { FindingTile } from './finding-tile';

const tile = (finding: HistoryFinding | undefined): { readonly render: () => JSX.Element; readonly width: number } => ({
  render: function Story(): JSX.Element {
    setCoreDictionary(HISTORY_DICTIONARY);

    return finding === undefined ? <></> : <FindingTile finding={finding} />;
  },
  width: 280,
});

const [caches, recorder, mail] = HISTORY.findings;

// A finding: a category that keeps growing, one that came back after a cleanup, an app, and a folder whose long name
// is cut.
export const stories = storiesOf('FindingTile', {
  app: tile(recorder),
  cameBack: tile(mail),
  category: tile(caches),
  longFolder: tile(
    recorder === undefined
      ? undefined
      : { ...recorder, subject: { kind: 'folder', name: 'Interviews recorded for the podcast, second season' } },
  ),
});
