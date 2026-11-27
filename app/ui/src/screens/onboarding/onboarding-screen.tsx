import { type JSX, useEffect, useRef, useState } from 'react';

import type { FirstRunState } from '../../product/first-run-card/first-run-card';

import { AmbientLight } from '../../design/effects/ambient-light/ambient-light';
import { useAnnounce } from '../../design/feedback/announcer/announcer';
import { failureOf, probeSystemAccess, relaunch } from '../../ipc';
import { FirstRunCard, notYetText } from '../../product/first-run-card/first-run-card';
import { accessOf } from '../../state/access';
import { useNavigation } from '../../state/navigation';
import { answerFirstRun, openFirstRunSettings } from '../../state/onboarding-actions';
import { useCore, useCoreStore } from '../../state/store';
import { focusHeading, useKeepFocus } from '../keep-focus';
import { useAccessStatus } from '../permission/use-access';
import styles from './onboarding-screen.module.css';

// The first-run screen: the window's whole content while the core says it is due. It shows the access the store holds
// (the focus re-check may turn it on) and moves on only on the user's press; it never starts a scan.
export const OnboardingScreen = (): JSX.Element => {
  const store = useCoreStore();
  const navigation = useNavigation();
  const status = useAccessStatus();
  const opened = useCore((state) => state.fullDiskSettingsOpened);
  // How many times Check again answered that the permission is still off, or failed.
  const [checks, setChecks] = useState(0);
  const ref = useRef<HTMLElement>(null);
  const announce = useAnnounce();

  useEffect(() => {
    focusHeading(ref.current);
  }, []);

  useKeepFocus(ref, true);

  const failed = (error: unknown): void => {
    store.dispatch({ failure: failureOf(error), type: 'command-failed' });
  };
  const answer = (): void => {
    answerFirstRun(store, navigation);
  };
  const state: FirstRunState =
    accessOf(status, { kind: 'all-files' }) === 'granted'
      ? 'on'
      : !opened
        ? 'asking'
        : checks > 0
          ? 'not-yet'
          : 'waiting';

  // Every Check again that leaves the permission off says so through the live region the app always holds.
  useEffect(() => {
    if (state === 'not-yet') {
      announce(notYetText());
    }
  }, [announce, checks, state]);

  return (
    <main className={styles.screen} ref={ref}>
      <AmbientLight />
      <div className={styles.content}>
        <FirstRunCard
          onCheckAgain={() => {
            // The answer is the core's status: the store takes it, whether the probe's `access-changed` event comes
            // before it, after it or not at all. Only an answer that leaves the permission off counts as a check.
            probeSystemAccess().then(
              (answered) => {
                store.dispatch({ status: answered, type: 'access-checked' });
                if (accessOf(answered, { kind: 'all-files' }) !== 'granted') {
                  setChecks((count) => count + 1);
                }
              },
              (error: unknown) => {
                failed(error);
                setChecks((count) => count + 1);
              },
            );
          }}
          onContinue={answer}
          onOpenSettings={() => {
            openFirstRunSettings(store);
          }}
          onReopen={() => {
            // The promise never settles: the app restarts.
            relaunch().catch(failed);
          }}
          onSkip={answer}
          state={state}
        />
      </div>
    </main>
  );
};
