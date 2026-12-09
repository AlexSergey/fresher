import { useRef, useState } from 'react';

import type { ModuleId } from '../../ipc/bindings.generated';

import { checkInsights, failureOf } from '../../ipc';
import { useCoreStore } from '../../state/store';

export type CheckInsights = {
  // Asks the core to read the module's tool again; a press while it asks is ignored.
  readonly check: () => void;
  readonly state: CheckState;
};

// Whether the core is asking the module's tool again.
type CheckState = 'asking' | 'idle';

// Check again of one module's cards: nothing is read before the press. The new figures arrive with `insights-changed`;
// the core may answer without one (nothing described, a scan started meanwhile), so the asking ends with the answer.
// A refusal is the frame's toast, with the core's text.
export const useCheckInsights = (module: ModuleId): CheckInsights => {
  const store = useCoreStore();
  const [state, setState] = useState<CheckState>('idle');
  const askingRef = useRef(false);

  const check = (): void => {
    if (askingRef.current) {
      return;
    }

    askingRef.current = true;
    setState('asking');
    checkInsights(module)
      .finally(() => {
        askingRef.current = false;
        setState('idle');
      })
      .catch((error: unknown) => {
        store.dispatch({ failure: failureOf(error), type: 'command-failed' });
      });
  };

  return { check, state };
};
