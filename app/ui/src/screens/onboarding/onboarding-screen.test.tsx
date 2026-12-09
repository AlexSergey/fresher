import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import type { CoreAnswers } from '../../ipc/mock';

import { mockCore, pushEvents, sampleAgreementAnswers, sampleStorageAnswers } from '../../ipc/mock';
import { createNavigation, type Navigation } from '../../state/navigation';
import { type CoreStore, createCoreStore } from '../../state/store';
import { setMotion } from '../../test/animation';
import { DEMO_DICTIONARY, DEMO_MODULES, DENIED, GRANTED, IDLE } from '../../test/demo-scan';
import { AppFrame } from '../app-frame';
import { AppProviders } from '../app-providers';
import { OnboardingScreen } from './onboarding-screen';

const ASKING = 'Give Fresher Full Disk Access';
const WAITING = 'Turn on Fresher in the list';
const ON = 'Full Disk Access is on';
const NOT_YET = 'Not on yet. If you turned it on, Fresher sees it after it reopens.';

// A first run without Full Disk Access; every command the screen may send is a spy.
const core = (answers: Partial<CoreAnswers> = {}): Partial<CoreAnswers> => {
  const all: Partial<CoreAnswers> = {
    ...sampleAgreementAnswers,
    answerOnboarding: vi.fn(() => null),
    appInfo: () => ({
      build: { kind: 'release' },
      flags: { high: 'offered', largest: 'shown' },
      home: '/Users/someone',
      version: '0.2.0',
    }),
    getAccessStatus: () => DENIED,
    getDictionary: () => DEMO_DICTIONARY,
    getModules: () => DEMO_MODULES,
    getOnboarding: () => ({ due: true }),
    getOverview: () => IDLE,
    openAccessSettings: vi.fn(() => null),
    probeSystemAccess: vi.fn(() => DENIED),
    refreshAccess: vi.fn(() => DENIED),
    relaunch: vi.fn(() => new Promise(() => undefined)),
    startScan: vi.fn(() => 1),
    ...sampleStorageAnswers,
    ...answers,
  };
  mockCore(all);

  return all;
};

type Rendered = { readonly navigation: Navigation; readonly store: CoreStore };

// The screen alone, once its heading shows.
const renderScreen = async (): Promise<Rendered> => {
  const store = createCoreStore();
  const navigation = createNavigation();

  render(
    <AppProviders navigation={navigation} store={store}>
      <OnboardingScreen />
    </AppProviders>,
  );
  await screen.findByRole('heading', { level: 1, name: ASKING });
  await waitFor(() => {
    expect(store.getState().access).not.toBeNull();
  });

  return { navigation, store };
};

const press = (name: string): void => {
  fireEvent.click(screen.getByRole('button', { name }));
};

// Every answer of the mock core and what it led to.
const settle = async (): Promise<void> => {
  await act(async () => {
    await new Promise((resolve) => {
      setTimeout(resolve, 0);
    });
  });
};

beforeEach(async () => {
  await setMotion('off');
});

afterEach(async () => {
  await setMotion(null);
});

describe('OnboardingScreen', () => {
  describe('negative cases', () => {
    it('the screen probes nothing on mount', async () => {
      const answers = core();

      await renderScreen();
      await settle();

      expect(answers.probeSystemAccess).not.toHaveBeenCalled();
      expect(answers.refreshAccess).not.toHaveBeenCalled();
      expect(answers.answerOnboarding).not.toHaveBeenCalled();
    });

    it('Skip starts no scan', async () => {
      const answers = core();
      const { navigation, store } = await renderScreen();

      press('Skip for now');
      await settle();

      expect(answers.startScan).not.toHaveBeenCalled();
      expect(answers.answerOnboarding).toHaveBeenCalledOnce();
      expect(store.getState().status).toStrictEqual({ state: 'idle' });
      expect(store.getState().onboarding).toBe('hidden');
      expect(navigation.getScreen()).toStrictEqual({ kind: 'scan' });
    });

    it('a granted status after Check again needs Continue to leave', async () => {
      const answers = core({
        probeSystemAccess: vi.fn(() => {
          pushEvents({ status: GRANTED, type: 'access-changed' });

          return GRANTED;
        }),
      });
      const { store } = await renderScreen();
      press('Open System Settings');
      await settle();
      vi.mocked(answers.answerOnboarding)?.mockClear();

      press('Check again');
      await screen.findByRole('heading', { level: 1, name: ON });
      await settle();

      expect(store.getState().onboarding).toBe('shown');
      expect(answers.answerOnboarding).not.toHaveBeenCalled();
      expect(answers.startScan).not.toHaveBeenCalled();
    });

    it('Check again granted before its event comes announces nothing', async () => {
      core({
        probeSystemAccess: vi.fn(() => {
          setTimeout(() => {
            pushEvents({ status: GRANTED, type: 'access-changed' });
          }, 0);

          return GRANTED;
        }),
      });
      await renderScreen();
      press('Open System Settings');
      await screen.findByRole('heading', { level: 1, name: WAITING });

      press('Check again');
      await screen.findByRole('heading', { level: 1, name: ON });
      await settle();

      expect(screen.getByRole('status')).toBeEmptyDOMElement();
      expect(screen.queryByText(NOT_YET)).toBeNull();
    });

    it('Check again granted without its event still shows On and announces nothing', async () => {
      core({ probeSystemAccess: vi.fn(() => GRANTED) });
      await renderScreen();
      press('Open System Settings');
      await screen.findByRole('heading', { level: 1, name: WAITING });

      press('Check again');

      expect(await screen.findByRole('heading', { level: 1, name: ON })).toBeInTheDocument();
      await settle();
      expect(screen.getByRole('status')).toBeEmptyDOMElement();
      expect(screen.queryByText(NOT_YET)).toBeNull();
    });

    it('Waiting speaks nothing through the live region', async () => {
      core();
      await renderScreen();

      press('Open System Settings');
      await screen.findByRole('heading', { level: 1, name: WAITING });
      await settle();

      expect(screen.getByRole('status')).toBeEmptyDOMElement();
    });
  });

  describe('positive cases', () => {
    it('Open System Settings shows Waiting', async () => {
      const answers = core();
      await renderScreen();

      press('Open System Settings');

      expect(await screen.findByRole('heading', { level: 1, name: WAITING })).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'Check again' })).toBeInTheDocument();
      expect(screen.queryByRole('button', { name: 'Reopen Fresher' })).toBeNull();
      expect(answers.answerOnboarding).toHaveBeenCalledOnce();
      expect(answers.openAccessSettings).toHaveBeenCalledWith({ capability: { kind: 'all-files' } });
    });

    it('Check again denied shows Not yet with Reopen Fresher', async () => {
      const answers = core();
      await renderScreen();
      press('Open System Settings');
      await screen.findByRole('heading', { level: 1, name: WAITING });

      press('Check again');

      expect(
        await screen.findByText('Not on yet. If you turned it on, Fresher sees it after it reopens.'),
      ).toBeInTheDocument();
      expect(screen.getByRole('heading', { level: 1, name: WAITING })).toBeInTheDocument();
      expect(answers.probeSystemAccess).toHaveBeenCalledOnce();
      expect(answers.refreshAccess).not.toHaveBeenCalled();

      press('Reopen Fresher');

      expect(answers.relaunch).toHaveBeenCalledOnce();
    });

    it('each Check again that finds it off speaks Not on yet through the live region', async () => {
      core();
      await renderScreen();
      press('Open System Settings');
      await screen.findByRole('heading', { level: 1, name: WAITING });

      press('Check again');

      await waitFor(() => {
        expect(screen.getByRole('status')).toHaveTextContent(NOT_YET);
      });
      const first = screen.getByRole('status').textContent;

      press('Check again');

      await waitFor(() => {
        expect(screen.getByRole('status').textContent).not.toBe(first);
      });
      expect(screen.getByRole('status')).toHaveTextContent(NOT_YET);
    });

    it('Check again granted shows On', async () => {
      core({
        probeSystemAccess: vi.fn(() => {
          pushEvents({ status: GRANTED, type: 'access-changed' });

          return GRANTED;
        }),
      });
      await renderScreen();
      press('Open System Settings');
      await screen.findByRole('heading', { level: 1, name: WAITING });

      press('Check again');

      expect(await screen.findByRole('heading', { level: 1, name: ON })).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'Continue' })).toBeInTheDocument();
    });

    it('an access-changed to granted shows On', async () => {
      core();
      await renderScreen();

      act(() => {
        pushEvents({ status: GRANTED, type: 'access-changed' });
      });

      expect(screen.getByRole('heading', { level: 1, name: ON })).toBeInTheDocument();
      expect(screen.queryByRole('button', { name: 'Skip for now' })).toBeNull();
    });

    it('Continue lands on Clean up with Scan ready', async () => {
      const answers = core();
      const store = createCoreStore();
      render(
        <AppProviders store={store}>
          <AppFrame />
        </AppProviders>,
      );
      await screen.findByRole('heading', { level: 1, name: ASKING });
      act(() => {
        pushEvents({ status: GRANTED, type: 'access-changed' });
      });

      press('Continue');

      expect(await screen.findByRole('heading', { level: 1, name: 'Clean up' })).toBeInTheDocument();
      expect(screen.getByRole('navigation', { name: 'Screens' })).toBeInTheDocument();
      await settle();
      expect(answers.answerOnboarding).toHaveBeenCalledOnce();
      expect(answers.startScan).not.toHaveBeenCalled();
      expect(store.getState().status).toStrictEqual({ state: 'idle' });
    });

    it('the heading has the focus', async () => {
      core();

      await renderScreen();

      expect(screen.getByRole('heading', { level: 1, name: ASKING })).toHaveFocus();
    });
  });
});
