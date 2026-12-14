import { act, renderHook, waitFor } from '@testing-library/react';
import { type JSX, type ReactNode, StrictMode } from 'react';
import { describe, expect, it } from 'vitest';

import type { LeftOutCount, Overview, SettingsView } from '../../ipc/bindings.generated';

import { mockCore, sampleAgreementAnswers, sampleStorageAnswers } from '../../ipc/mock';
import { createNavigation } from '../../state/navigation';
import { type CoreStore, createCoreStore } from '../../state/store';
import { STEP_COUNT, SUGGESTIONS_OVERVIEW, SUGGESTIONS_SCAN } from '../../test/suggestions-scan';
import { AppProviders } from '../app-providers';
import { useShownLeftOut } from './use-shown-left-out';

const IGNORING: Overview = {
  ...SUGGESTIONS_OVERVIEW,
  ignored: { ...SUGGESTIONS_OVERVIEW.ignored, categories: 1 },
};

const settingsIgnoring = (...categories: string[]): SettingsView => ({
  file: 'loaded',
  problems: [],
  settings: [],
  values: { 'core.ignore.categories': { kind: 'ids', value: categories } },
});

type Counted = {
  // Every answer the hook gave, in order, as the categories of its counts; `null` while it does not know them.
  readonly answers: readonly (null | readonly string[])[];
  readonly asked: () => number;
  readonly latest: () => null | readonly string[];
  readonly store: CoreStore;
};

const categoriesOf = (counts: null | readonly LeftOutCount[]): null | readonly string[] =>
  counts === null ? null : [...new Set(counts.map(({ category }) => category))];

// The hook after the Suggestions scan, over a store that never loaded the settings.
const counted = async (
  overview: Overview,
  getSettings: () => Promise<SettingsView> | SettingsView,
): Promise<Counted> => {
  let asked = 0;
  mockCore({
    ...sampleAgreementAnswers,
    ...sampleStorageAnswers,
    getDictionary: () => ({}),
    getOverview: () => overview,
    getSettings: () => {
      asked += 1;

      return getSettings();
    },
  });
  const store = createCoreStore();
  const wrapper = ({ children }: { readonly children: ReactNode }): JSX.Element => (
    <StrictMode>
      <AppProviders navigation={createNavigation()} store={store}>
        {children}
      </AppProviders>
    </StrictMode>
  );
  const answers: (null | readonly string[])[] = [];
  act(() => {
    for (const event of SUGGESTIONS_SCAN) {
      store.dispatch(event);
    }
    store.dispatch({ overview, type: 'overview-loaded' });
  });
  const asksBefore = asked;
  const { result } = renderHook(
    () => {
      const counts = useShownLeftOut();
      answers.push(categoriesOf(counts));

      return counts;
    },
    { wrapper },
  );
  await waitFor(() => {
    expect(store.getState().dictionary).not.toBeNull();
  });

  return { answers, asked: () => asked - asksBefore, latest: () => categoriesOf(result.current), store };
};

describe('useShownLeftOut', () => {
  describe('negative cases', () => {
    it('never gives the counts of an ignored category, though no screen loaded the settings', async () => {
      const { answers, latest } = await counted(IGNORING, () => settingsIgnoring(STEP_COUNT.category));

      await waitFor(() => {
        expect(latest()).not.toBeNull();
      });

      expect(latest()).toContain('temp.old-files');
      expect(answers.filter((one) => one?.includes(STEP_COUNT.category))).toStrictEqual([]);
    });

    it('gives nothing while it does not know which categories are ignored', async () => {
      const { latest, store } = await counted(IGNORING, () => new Promise<SettingsView>(() => undefined));

      expect(store.getState().settings).toBeNull();
      expect(latest()).toBeNull();
    });
  });

  describe('positive cases', () => {
    it('gives every count at once when no category is ignored', async () => {
      const { answers } = await counted(SUGGESTIONS_OVERVIEW, () => new Promise<SettingsView>(() => undefined));

      expect(answers.filter((one) => !(one?.includes(STEP_COUNT.category) ?? false))).toStrictEqual([]);
    });

    it('asks for the settings once', async () => {
      const { asked, latest } = await counted(IGNORING, () => settingsIgnoring('logs.app-logs'));

      await waitFor(() => {
        expect(latest()).toContain(STEP_COUNT.category);
      });

      expect(asked()).toBe(1);
    });
  });
});
