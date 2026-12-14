import { useRef, useState } from 'react';

import type { ModuleId } from '../../ipc/bindings.generated';

import { checkInsights, failureOf } from '../../ipc';
import { useCoreStore } from '../../state/store';

export type CheckInsights = {
  // The modules whose tools the core is asking again.
  readonly asking: ReadonlySet<ModuleId>;
  // Asks the core to read the module's tools again; a press while it asks them is ignored.
  readonly check: (module: ModuleId) => void;
};

// Check again of the tools' cards, by module: nothing is read before the press. The new figures arrive with
// `insights-changed`; the core may answer without one (nothing described, a scan started meanwhile), so the asking ends
// with the answer. A refusal is the frame's toast, with the core's text. The screen holds it, not the cards, so an
// asking outlives a visit to another tab.
export const useCheckInsights = (): CheckInsights => {
  const store = useCoreStore();
  const [asking, setAsking] = useState<ReadonlySet<ModuleId>>(() => new Set());
  const askingRef = useRef<ReadonlySet<ModuleId>>(asking);

  const update = (next: ReadonlySet<ModuleId>): void => {
    askingRef.current = next;
    setAsking(next);
  };

  const check = (module: ModuleId): void => {
    if (askingRef.current.has(module)) {
      return;
    }

    update(new Set([...askingRef.current, module]));
    checkInsights(module)
      .finally(() => {
        update(new Set([...askingRef.current].filter((other) => other !== module)));
      })
      .catch((error: unknown) => {
        store.dispatch({ failure: failureOf(error), type: 'command-failed' });
      });
  };

  return { asking, check };
};
