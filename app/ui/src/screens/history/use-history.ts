import { useCallback, useEffect, useRef, useState } from 'react';

import type { History, ScanComparison, ScanPair } from '../../ipc/bindings.generated';

import { compareScans, failureOf, getHistory } from '../../ipc';
import { useCoreStore } from '../../state/store';

export type HistoryView = {
  // Asks for the comparison of two scans.
  readonly choose: (pair: ScanPair) => void;
  // A comparison is being asked: the one shown is the previous.
  readonly comparing: boolean;
  // The comparison of `pair`; `null` until it came, or when the core has none.
  readonly comparison: null | ScanComparison;
  // The history as the core tells it; `null` until it came.
  readonly history: History | null;
  // The two scans compared, or about to be: the core's own pair at first, then the user's.
  readonly pair: null | ScanPair;
};

type Shown = Pick<HistoryView, 'comparison' | 'history' | 'pair'>;

const NOTHING: Shown = { comparison: null, history: null, pair: null };

// The history of scans, read when the tab opens, and the comparison of two of its scans: the core's pair first, then
// each pair the user chooses. A pair the core no longer has (the file was trimmed) reads the history again and compares
// its new pair. A failure is the frame's, as for the cleanups.
export const useHistory = (): HistoryView => {
  const store = useCoreStore();
  const [shown, setShown] = useState<Shown>(NOTHING);
  const [comparing, setComparing] = useState(false);
  // Counts the questions: an answer to an older one, or after the tab closed, is dropped.
  const askedRef = useRef(0);

  const compare = useCallback(async (history: History, wanted: null | ScanPair, id: number): Promise<void> => {
    const pair = wanted ?? history.pair;

    if (pair === null) {
      setShown({ comparison: null, history, pair });
      setComparing(false);

      return;
    }

    setShown((previous) => ({ comparison: previous.comparison, history, pair }));
    setComparing(true);
    const comparison = await compareScans(pair);

    if (id !== askedRef.current) {
      return;
    }

    if (comparison === null && wanted !== null) {
      const fresh = await getHistory();

      if (id === askedRef.current) {
        await compare(fresh, null, id);
      }

      return;
    }

    setShown({ comparison, history, pair });
    setComparing(false);
  }, []);

  const ask = useCallback(
    (run: (id: number) => Promise<void>): void => {
      askedRef.current += 1;
      const id = askedRef.current;

      run(id).catch((error: unknown) => {
        if (id === askedRef.current) {
          setComparing(false);
          store.dispatch({ failure: failureOf(error), type: 'command-failed' });
        }
      });
    },
    [store],
  );

  useEffect(() => {
    ask(async (id) => {
      const history = await getHistory();

      if (id === askedRef.current) {
        await compare(history, null, id);
      }
    });

    return (): void => {
      askedRef.current += 1;
    };
  }, [ask, compare]);

  const choose = useCallback(
    (pair: ScanPair): void => {
      const history = shown.history;

      if (history !== null) {
        ask((id) => compare(history, pair, id));
      }
    },
    [ask, compare, shown.history],
  );

  return { choose, comparing, comparison: shown.comparison, history: shown.history, pair: shown.pair };
};
