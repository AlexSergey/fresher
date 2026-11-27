import { describe, expect, it, vi } from 'vitest';

import type { Refusal } from '../ipc/bindings.generated';

import { mockCore, refuse } from '../ipc/mock';
import { createNavigation, type Navigation } from './navigation';
import { answerFirstRun, openFirstRunSettings } from './onboarding-actions';
import { type CoreStore, createCoreStore } from './store';

const READ_ONLY: Refusal = {
  error: { code: 'settings-read-only' },
  text: { args: {}, key: 'core.error.settings-read-only' },
};

const settle = (): Promise<void> =>
  new Promise((resolve) => {
    setTimeout(resolve, 0);
  });

// A store whose first-run screen shows, and a navigation away from Scan.
const shown = (): { readonly navigation: Navigation; readonly store: CoreStore } => {
  const store = createCoreStore();
  const navigation = createNavigation();
  store.dispatch({ type: 'onboarding-loaded', view: { due: true } });
  navigation.navigate({ kind: 'settings' });

  return { navigation, store };
};

describe('the first-run actions', () => {
  describe('negative cases', () => {
    it('answering starts no scan', async () => {
      const startScan = vi.fn(() => 1);
      mockCore({ answerOnboarding: () => null, openAccessSettings: () => null, startScan });
      const { navigation, store } = shown();

      answerFirstRun(store, navigation);
      openFirstRunSettings(store);
      await settle();

      expect(startScan).not.toHaveBeenCalled();
      expect(store.getState().status).toStrictEqual({ state: 'idle' });
    });

    it('a refused answer shows no toast and still lands on Scan', async () => {
      const openAccessSettings = vi.fn(() => null);
      mockCore({ answerOnboarding: refuse(READ_ONLY), openAccessSettings });
      const { navigation, store } = shown();

      answerFirstRun(store, navigation);
      await settle();

      expect(store.getState().failure).toBeNull();
      expect(store.getState().onboarding).toBe('hidden');
      expect(navigation.getScreen()).toStrictEqual({ kind: 'scan' });

      openFirstRunSettings(store);
      await settle();

      expect(store.getState().failure).toBeNull();
      expect(openAccessSettings).toHaveBeenCalledOnce();
    });
  });

  describe('positive cases', () => {
    it('Skip lands on Scan', async () => {
      const answerOnboarding = vi.fn(() => null);
      mockCore({ answerOnboarding });
      const { navigation, store } = shown();

      answerFirstRun(store, navigation);
      await settle();

      expect(store.getState().onboarding).toBe('hidden');
      expect(navigation.getScreen()).toStrictEqual({ kind: 'scan' });
      expect(answerOnboarding).toHaveBeenCalledOnce();
    });

    it('Open System Settings marks the settings opened, opens the all-files pane and answers once', async () => {
      const calls: string[] = [];
      const answerOnboarding = vi.fn(() => {
        calls.push('answer');

        return null;
      });
      const openAccessSettings = vi.fn(() => {
        calls.push('open');

        return null;
      });
      mockCore({ answerOnboarding, openAccessSettings });
      const { store } = shown();

      openFirstRunSettings(store);
      await settle();

      expect(store.getState().fullDiskSettingsOpened).toBe(true);
      expect(store.getState().onboarding).toBe('shown');
      expect(openAccessSettings).toHaveBeenCalledWith({ capability: { kind: 'all-files' } });
      expect(answerOnboarding).toHaveBeenCalledOnce();
      expect(calls).toStrictEqual(['answer', 'open']);
    });
  });
});
