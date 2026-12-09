import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import type { FindingsQuery, Overview } from '../../ipc/bindings.generated';

import { mockCore, sampleAgreementAnswers, sampleStorageAnswers } from '../../ipc/mock';
import { createNavigation } from '../../state/navigation';
import { type CoreStore, createCoreStore } from '../../state/store';
import { type WallClock } from '../../state/wall-clock';
import { setMotion } from '../../test/animation';
import { IDLE } from '../../test/demo-scan';
import { pageOf } from '../../test/page-of';
import {
  NOTHING_SUGGESTED_OVERVIEW,
  SUGGESTIONS_DICTIONARY,
  SUGGESTIONS_FINDINGS,
  SUGGESTIONS_MODULES,
  SUGGESTIONS_OVERVIEW,
  SUGGESTIONS_SCAN,
} from '../../test/suggestions-scan';
import { fakeViewport } from '../../test/viewport';
import { AppProviders } from '../app-providers';
import { SuggestionsScreen } from './suggestions-screen';

// The time of day of the tests: two minutes after the scan finished; its timers never run.
const FIXED_CLOCK: WallClock = {
  epochMs: () => ((SUGGESTIONS_OVERVIEW.lastScan?.finished ?? 0) + 120) * 1000,
  now: () => 0,
  setTimeout: () => () => undefined,
};

// The screen once the core has answered its dictionary, its modules and `overview`.
const openScreen = async (overview: Overview): Promise<CoreStore> => {
  mockCore({
    ...sampleAgreementAnswers,
    ...sampleStorageAnswers,
    getDictionary: () => SUGGESTIONS_DICTIONARY,
    getFindings: (args) => pageOf(SUGGESTIONS_FINDINGS, (args as { readonly query: FindingsQuery }).query),
    getModules: () => SUGGESTIONS_MODULES,
    getOverview: () => overview,
  });
  const store = createCoreStore();

  render(
    <AppProviders navigation={createNavigation()} store={store} wallClock={FIXED_CLOCK}>
      <SuggestionsScreen />
    </AppProviders>,
  );
  await waitFor(() => {
    expect(store.getState().overview).not.toBeNull();
  });

  return store;
};

beforeEach(async () => {
  await setMotion('off');
  fakeViewport(440);
});

afterEach(async () => {
  vi.unstubAllGlobals();
  await setMotion(null);
});

describe('SuggestionsScreen', () => {
  describe('negative cases', () => {
    it('shows the calm card when nothing is suggested', async () => {
      await openScreen(NOTHING_SUGGESTED_OVERVIEW);

      expect(await screen.findByText('Nothing else to do')).toBeInTheDocument();
      expect(screen.getByText('Everything Fresher found is under Clean up.')).toBeInTheDocument();
      expect(screen.queryByRole('region', { name: 'Suggestions by section' })).not.toBeInTheDocument();
      expect(screen.queryByText('What you can do')).not.toBeInTheDocument();
      expect(screen.queryByRole('heading', { level: 2 })).not.toBeInTheDocument();
    });

    it('shows the scan hint and Scan before a scan, and no section', async () => {
      await openScreen(IDLE);

      expect(await screen.findByText('Not scanned yet')).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'Scan' })).toBeInTheDocument();
      expect(screen.queryByRole('button', { name: 'Scan again' })).not.toBeInTheDocument();
      expect(screen.queryByText('Nothing else to do')).not.toBeInTheDocument();
      expect(screen.queryByRole('heading', { level: 2 })).not.toBeInTheDocument();
    });
  });

  describe('positive cases', () => {
    it('tells when the scan finished, with Scan again', async () => {
      await openScreen(SUGGESTIONS_OVERVIEW);

      expect(await screen.findByText('From the scan 2 minutes ago')).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'Scan again' })).toBeInTheDocument();
    });

    it('shows the summary, What you can do and the sections in the core order', async () => {
      await openScreen(SUGGESTIONS_OVERVIEW);

      expect(await screen.findByRole('region', { name: 'Suggestions by section' })).toBeInTheDocument();
      expect(screen.getByText('What you can do')).toBeInTheDocument();
      expect(screen.getAllByRole('heading', { level: 2 }).map((heading) => heading.textContent)).toStrictEqual([
        'Needs a step from you',
        'Your tools',
        'Held back for now',
        'Only you can remove',
        'Your data and the system',
      ]);
    });

    it('a ticked held-back row brings up the selection bar with Review and Deselect all', async () => {
      const store = await openScreen(SUGGESTIONS_OVERVIEW);
      act(() => {
        for (const event of SUGGESTIONS_SCAN) {
          store.dispatch(event);
        }
      });

      expect(screen.queryByRole('region', { name: 'Selection' })).not.toBeInTheDocument();

      fireEvent.click(await screen.findByRole('checkbox', { name: 'Select held-build-cache' }));
      const bar = await screen.findByRole('region', { name: 'Selection' });

      expect(bar).toHaveTextContent('1 item to review');
      expect(within(bar).getByRole('button', { name: 'Review' })).toBeInTheDocument();
      fireEvent.click(within(bar).getByRole('button', { name: 'Deselect all' }));

      expect(store.getState().selection.findings.size).toBe(0);
    });

    it('draws only the sections the core counted', async () => {
      await openScreen({
        ...SUGGESTIONS_OVERVIEW,
        suggestions: SUGGESTIONS_OVERVIEW.suggestions.filter(({ section }) => section !== 'tool'),
      });

      await screen.findByRole('region', { name: 'Held back for now' });

      expect(screen.queryByRole('region', { name: 'Your tools' })).not.toBeInTheDocument();
    });
  });
});
