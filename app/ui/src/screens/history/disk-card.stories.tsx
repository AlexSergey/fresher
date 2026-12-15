import type { JSX } from 'react';

import type { History } from '../../ipc/bindings.generated';

import { stories as storiesOf } from '../../gallery/story';
import { setCoreDictionary } from '../../i18n';
import { HISTORY, HISTORY_DICTIONARY, HISTORY_ONE_SCAN } from '../../test/history';
import { DiskCard } from './disk-card';

const card = (history: History, width: number): { readonly render: () => JSX.Element; readonly width: number } => ({
  render: function Story(): JSX.Element {
    setCoreDictionary(HISTORY_DICTIONARY);

    return <DiskCard history={history} />;
  },
  width,
});

// The disk over time: six scans with a gap, a macOS update and a partial scan, in the narrowest window and in a wide
// one; one scan alone; and scans that recorded no volume.
export const stories = storiesOf('HistoryDiskCard', {
  narrow: card(HISTORY, 620),
  noVolume: card({ ...HISTORY, capacity: null, used: HISTORY.used.map((value) => ({ ...value, bytes: null })) }, 820),
  oneScan: card(HISTORY_ONE_SCAN, 820),
  wide: card(HISTORY, 820),
});
