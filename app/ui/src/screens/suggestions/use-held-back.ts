import { useEffect, useState } from 'react';

import type { FindingsPage, ScanId } from '../../ipc/bindings.generated';
import type { CoreState } from '../../state/reduce';

import { failureOf, getFindings } from '../../ipc';
import { useCore, useCoreStore } from '../../state/store';

// At most this many held-back findings are listed; a line counts the rest.
const LISTED = 100;

type Answer = {
  readonly page: 'failed' | FindingsPage;
  readonly scan: null | ScanId;
};

// The scan whose findings the core holds: the newest of the one the events told of and the overview's last one.
const scanOf = ({ overview, scan }: CoreState): null | ScanId => {
  const last = overview?.lastScan?.scan ?? null;

  return scan === null || last === null ? (scan ?? last) : Math.max(scan, last);
};

// What the list depends on, as one value: the core's sum of the section, and the scan the overview counts (a scan that
// ends with the same sums still has other findings); `null` when nothing is held back.
const sumOf = ({ overview }: CoreState): null | string => {
  const total = overview?.suggestions.find(({ section }) => section === 'held-back');

  return total === undefined ? null : JSON.stringify([overview?.lastScan?.scan ?? null, total]);
};

// The held-back findings, the largest first, asked again whenever the section's sum changes or a scan starts; the last
// page of the same scan stays until the new one comes. `null` before the scan's first answer: a page of an earlier scan
// is never given, as its ids are that scan's. `failed` when the core could not list them. Only `get_findings` lists
// them: the scan's stream carries them too, and is never read for them.
export const useHeldBack = (): 'failed' | FindingsPage | null => {
  const store = useCoreStore();
  const scan = useCore(scanOf);
  const sum = useCore(sumOf);
  const [answer, setAnswer] = useState<Answer | null>(null);

  useEffect(() => {
    if (sum === null) {
      return;
    }
    let live = true;
    const query = {
      category: null,
      limit: LISTED,
      module: null,
      offset: 0,
      order: 'largest',
      set: 'held-back',
    } as const;
    getFindings(query)
      .then((page) => {
        if (live) {
          setAnswer({ page, scan });
        }
      })
      .catch((error: unknown) => {
        store.dispatch({ failure: failureOf(error), type: 'command-failed' });
        if (live) {
          setAnswer({ page: 'failed', scan });
        }
      });

    return (): void => {
      live = false;
    };
  }, [scan, store, sum]);

  return sum !== null && answer?.scan === scan ? answer.page : null;
};
