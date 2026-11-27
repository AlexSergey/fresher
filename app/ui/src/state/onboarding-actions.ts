import type { Navigation } from './navigation';
import type { CoreStore } from './store';

import { answerOnboarding, failureOf, openAccessSettings } from '../ipc';

// A settings file the core does not use refuses the answer: the app goes on without a toast (Settings tells of the
// file) and the next start asks again.
const ignored = (): void => undefined;

// Skip for now and Continue: the screen goes, Scan shows with Scan ready (never started), and the answer is kept.
export const answerFirstRun = (store: CoreStore, navigation: Navigation): void => {
  store.dispatch({ type: 'onboarding-answered' });
  navigation.navigate({ kind: 'scan' });
  answerOnboarding().catch(ignored);
};

// Open System Settings on the first-run screen: the answer is kept before the pane opens, since macOS may quit and
// reopen Fresher once the user turns the permission on; the screen stays, waiting for the user.
export const openFirstRunSettings = (store: CoreStore): void => {
  answerOnboarding()
    .catch(ignored)
    .then(() => {
      store.dispatch({ type: 'full-disk-settings-opened' });

      return openAccessSettings({ kind: 'all-files' });
    })
    .catch((error: unknown) => {
      store.dispatch({ failure: failureOf(error), type: 'command-failed' });
    });
};
