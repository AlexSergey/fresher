import { useCallback, useEffect } from 'react';

import type { AppId, ChoiceView, CleanupPlanView, Refusal, UninstallChoice } from '../../ipc/bindings.generated';
import type { CleanupState } from '../../state/cleanup';

import { confirm as confirmPlan, discard, prepareUninstallPlan } from '../../state/cleanup-actions';
import { useNavigation } from '../../state/navigation';
import { useCore, useCoreStore } from '../../state/store';

export type Uninstall = {
  // Cancel: the core forgets the plan.
  readonly cancel: () => void;
  // Asks for the plan of the other choice; the list waits for it.
  readonly choose: (choice: UninstallChoice) => void;
  // Sends `plan` back, only while it is the plan the store shows, then goes to Review.
  readonly confirm: (plan: CleanupPlanView, highRiskUnderstood: boolean) => void;
  // The dialog while an uninstall of this app is asked for or shown; `null` otherwise.
  readonly dialog: null | UninstallDialogState;
  // The core refused the uninstall of this app, with its text.
  readonly refused: null | Refusal;
  // Opens the dialog: asks for the plan of `keep-data`, or of the only choice.
  readonly start: (choices: readonly ChoiceView[]) => void;
};

// The uninstall dialog of one app over the store: the choice asked for and its plan once the core answers it.
type UninstallDialogState = {
  readonly chosen: UninstallChoice;
  // `null` while the plan of `chosen` is read.
  readonly plan: CleanupPlanView | null;
};

// Whether `cleanup` is an uninstall of `app` being asked for or shown.
const isOwn = (cleanup: CleanupState, app: AppId): boolean =>
  (cleanup.kind === 'preparing' || cleanup.kind === 'confirming' || cleanup.kind === 'refused') &&
  cleanup.origin === 'uninstall' &&
  cleanup.app?.state === app.state &&
  cleanup.app.index === app.index;

const dialogOf = (cleanup: CleanupState): null | UninstallDialogState => {
  if (cleanup.kind === 'preparing' && cleanup.choice !== null) {
    return { chosen: cleanup.choice, plan: null };
  }

  return cleanup.kind === 'confirming' && cleanup.choice !== null
    ? { chosen: cleanup.choice, plan: cleanup.plan }
    : null;
};

// The uninstall of `app`: what its dialog shows and what its buttons do. Leaving the screen forgets an uninstall
// still being asked for or confirmed, so a late plan opens nowhere.
export const useUninstall = (app: AppId): Uninstall => {
  const store = useCoreStore();
  const { navigate } = useNavigation();
  const cleanup = useCore((state) => state.cleanup);
  const { index, state } = app;
  const own = isOwn(cleanup, app);

  useEffect(
    () => (): void => {
      const { cleanup: left } = store.getState();

      if ((left.kind === 'preparing' || left.kind === 'confirming') && isOwn(left, { index, state })) {
        discard(store);
      }
    },
    [index, state, store],
  );

  const start = useCallback(
    (choices: readonly ChoiceView[]): void => {
      const first = choices.find(({ choice }) => choice === 'keep-data') ?? choices[0];

      if (first !== undefined) {
        prepareUninstallPlan(store, { index, state }, first.choice);
      }
    },
    [index, state, store],
  );

  const choose = useCallback(
    (choice: UninstallChoice): void => {
      prepareUninstallPlan(store, { index, state }, choice);
    },
    [index, state, store],
  );

  const confirm = useCallback(
    (plan: CleanupPlanView, highRiskUnderstood: boolean): void => {
      const { cleanup: shown } = store.getState();

      if (shown.kind !== 'confirming' || !isOwn(shown, { index, state }) || shown.plan.plan !== plan.plan) {
        return;
      }
      confirmPlan(store, 'trash', highRiskUnderstood);
      navigate({ kind: 'review' });
    },
    [index, navigate, state, store],
  );

  const cancel = useCallback((): void => {
    discard(store);
  }, [store]);

  return {
    cancel,
    choose,
    confirm,
    dialog: own ? dialogOf(cleanup) : null,
    refused: own && cleanup.kind === 'refused' ? cleanup.refusal : null,
    start,
  };
};
