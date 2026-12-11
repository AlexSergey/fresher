import { useCallback, useEffect, useState } from 'react';

import type { Diagnostics } from '../../../ipc/bindings.generated';

import { failureOf, getDiagnostics, recordSessionLog } from '../../../ipc';
import { useCoreStore } from '../../../state/store';

export type UseDiagnostics = {
  // Reads the page again; the retry of the error state.
  readonly reload: () => void;
  // Turns the session log on or off, then reads the page again.
  readonly setRecording: (on: boolean) => void;
  readonly state: DiagnosticsState;
  // The switch's call is running.
  readonly switching: boolean;
};

type DiagnosticsState =
  | { readonly diagnostics: Diagnostics; readonly kind: 'ready' }
  | { readonly kind: 'failed' }
  | { readonly kind: 'loading' };

// What the Advanced page shows: asked of the core when the page opens and after the switch. The core answers from
// memory, so a read costs no disk.
export const useDiagnostics = (): UseDiagnostics => {
  const store = useCoreStore();
  const [state, setState] = useState<DiagnosticsState>({ kind: 'loading' });
  const [switching, setSwitching] = useState(false);
  const [round, setRound] = useState(0);

  useEffect(() => {
    let current = true;

    getDiagnostics().then(
      (diagnostics) => {
        if (current) {
          setState({ diagnostics, kind: 'ready' });
        }
      },
      () => {
        if (current) {
          setState({ kind: 'failed' });
        }
      },
    );

    return (): void => {
      current = false;
    };
  }, [round]);

  const reload = useCallback((): void => {
    setState({ kind: 'loading' });
    setRound((value) => value + 1);
  }, []);

  const setRecording = useCallback(
    (on: boolean): void => {
      setSwitching(true);
      recordSessionLog(on)
        .catch((error: unknown) => {
          store.dispatch({ failure: failureOf(error), type: 'command-failed' });
        })
        .finally(() => {
          setSwitching(false);
          setRound((value) => value + 1);
        });
    },
    [store],
  );

  return { reload, setRecording, state, switching };
};
