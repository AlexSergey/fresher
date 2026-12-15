import { render } from '@testing-library/react';

import type { CoreAnswers } from '../ipc/mock';

import { mockCore, sampleAgreementAnswers, sampleHistoryAnswers } from '../ipc/mock';
import { AppProviders } from '../screens/app-providers';
import { createNavigation } from '../state/navigation';
import { createCoreStore } from '../state/store';
import { DEMO_DICTIONARY, DEMO_MODULES, IDLE } from './demo-scan';
import { HISTORY_DICTIONARY } from './history';

// A screen of the History tab on the mocked core: the sample history by default, every answer replaceable. The calls
// the screen made are in `seen`, by command key, with their arguments.
export const renderHistory = (
  content: React.JSX.Element,
  answers: Partial<CoreAnswers> = {},
): { readonly seen: readonly (readonly [string, unknown])[] } => {
  const seen: (readonly [string, unknown])[] = [];
  const all: Partial<CoreAnswers> = {
    ...sampleAgreementAnswers,
    ...sampleHistoryAnswers,
    getDictionary: () => ({ ...DEMO_DICTIONARY, ...HISTORY_DICTIONARY }),
    getModules: () => DEMO_MODULES,
    getOverview: () => IDLE,
    ...answers,
  };
  mockCore(
    Object.fromEntries(
      Object.entries(all).map(([key, answer]) => [
        key,
        (args: unknown): unknown => {
          seen.push([key, args]);

          return answer(args);
        },
      ]),
    ),
  );
  render(
    <AppProviders navigation={createNavigation()} store={createCoreStore()}>
      {content}
    </AppProviders>,
  );

  return { seen };
};
