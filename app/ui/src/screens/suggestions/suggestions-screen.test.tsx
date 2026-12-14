import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import type { Event, FindingsQuery, Overview, SuggestionSection } from '../../ipc/bindings.generated';

import { type CoreAnswers, mockCore, sampleAgreementAnswers, sampleStorageAnswers } from '../../ipc/mock';
import { createNavigation } from '../../state/navigation';
import { type CoreStore, createCoreStore } from '../../state/store';
import { type WallClock } from '../../state/wall-clock';
import { setMotion } from '../../test/animation';
import { IDLE } from '../../test/demo-scan';
import { pageOf } from '../../test/page-of';
import {
  NOTHING_SUGGESTED_OVERVIEW,
  SMALL_TOTAL,
  SMALL_TOTALS,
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
const openScreen = async (
  overview: Overview,
  fromInsight?: string,
  answers: Partial<CoreAnswers> = {},
): Promise<CoreStore> => {
  mockCore({
    ...sampleAgreementAnswers,
    ...sampleStorageAnswers,
    getDictionary: () => SUGGESTIONS_DICTIONARY,
    getFindings: (args) => pageOf(SUGGESTIONS_FINDINGS, (args as { readonly query: FindingsQuery }).query),
    getModules: () => SUGGESTIONS_MODULES,
    getOverview: () => overview,
    ...answers,
  });
  const store = createCoreStore();

  render(
    <AppProviders navigation={createNavigation()} store={store} wallClock={FIXED_CLOCK}>
      <SuggestionsScreen fromInsight={fromInsight} />
    </AppProviders>,
  );
  await waitFor(() => {
    expect(store.getState().overview).not.toBeNull();
  });

  return store;
};

const tabNames = (): readonly string[] => screen.getAllByRole('tab').map((tab) => tab.textContent);
const sectionTitles = (): readonly string[] =>
  screen.getAllByRole('heading', { level: 2 }).map((heading) => heading.textContent);
const tab = (name: RegExp | string): HTMLElement => screen.getByRole('tab', { name });

// The overview with only the sections `keep` names.
const withSections = (...keep: readonly SuggestionSection[]): Overview => ({
  ...SUGGESTIONS_OVERVIEW,
  suggestions: SUGGESTIONS_OVERVIEW.suggestions.filter(({ section }) => keep.includes(section)),
});

const NEXT_STARTED: Event = { modules: ['docker'], scan: 2, type: 'scan-started' };
const NEXT_FINISHED: Event = {
  kind: { kind: 'full' },
  outcome: { kind: 'completed' },
  scan: 2,
  type: 'scan-finished',
};

// `overview` as the core answers it while the second scan runs, and once it is the last one.
const duringNext = (overview: Overview): Overview => ({ ...overview, status: { scan: 2, state: 'scanning' } });
const afterNext = (overview: Overview): Overview => ({
  ...overview,
  lastScan: overview.lastScan === null ? null : { ...overview.lastScan, scan: 2 },
});

const load = (store: CoreStore, overview: Overview): void => {
  act(() => {
    store.dispatch({ overview, type: 'overview-loaded' });
  });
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

    it('draws no tabs for one section alone', async () => {
      await openScreen(withSections('tool'));

      expect(await screen.findByRole('region', { name: 'Your tools' })).toBeInTheDocument();
      expect(screen.queryByRole('tablist')).not.toBeInTheDocument();
      expect(screen.queryByRole('tabpanel')).not.toBeInTheDocument();
    });

    it('draws a tab only for a section the core counted', async () => {
      await openScreen({
        ...SUGGESTIONS_OVERVIEW,
        suggestions: SUGGESTIONS_OVERVIEW.suggestions.map((total) =>
          total.section === 'tool' ? { ...total, lines: 0, notable: 0 } : total,
        ),
      });

      await screen.findByRole('tablist', { name: 'What you can do' });

      expect(tabNames()).toStrictEqual(['Needs a step · 1', 'Held back · 2', 'Only you · 2', 'Your data · 2']);
    });

    it('shows no count on the tab of a section with only small things', async () => {
      await openScreen({ ...SUGGESTIONS_OVERVIEW, suggestions: [...SMALL_TOTALS], suggestionsTotal: SMALL_TOTAL });

      expect(await screen.findByText('Only small things')).toBeInTheDocument();
      expect(tabNames()).toStrictEqual(['Needs a step', 'Held back']);
    });

    it('falls back to the first tab when the open one’s section is gone', async () => {
      const store = await openScreen(SUGGESTIONS_OVERVIEW);
      fireEvent.click(await screen.findByRole('tab', { name: 'Your data · 2' }));
      expect(sectionTitles()).toStrictEqual(['Your data and the system']);

      act(() => {
        store.dispatch({ overview: withSections('step', 'tool'), type: 'overview-loaded' });
      });

      expect(tab('Needs a step · 1')).toHaveAttribute('aria-selected', 'true');
      expect(sectionTitles()).toStrictEqual(['Needs a step from you']);
    });

    it('shows nothing of the last scan once a new one starts', async () => {
      const store = await openScreen(SUGGESTIONS_OVERVIEW);
      await screen.findByRole('tablist', { name: 'What you can do' });

      act(() => {
        store.dispatch(NEXT_STARTED);
      });

      expect(screen.queryByRole('region', { name: 'Suggestions by section' })).not.toBeInTheDocument();
      expect(screen.queryByRole('tablist')).not.toBeInTheDocument();
      expect(screen.queryByRole('heading', { level: 2 })).not.toBeInTheDocument();
      expect(screen.queryByText('Nothing else to do')).not.toBeInTheDocument();
    });

    it('does not say Nothing else to do after a scan until the overview of that scan arrives', async () => {
      const store = await openScreen(NOTHING_SUGGESTED_OVERVIEW);
      expect(await screen.findByText('Nothing else to do')).toBeInTheDocument();

      act(() => {
        store.dispatch(NEXT_STARTED);
        store.dispatch(NEXT_FINISHED);
      });

      expect(screen.getByRole('button', { name: 'Scan again' })).toBeInTheDocument();
      expect(screen.queryByText('Nothing else to do')).not.toBeInTheDocument();

      load(store, afterNext(NOTHING_SUGGESTED_OVERVIEW));

      expect(screen.getByText('Nothing else to do')).toBeInTheDocument();
    });

    it('does not move to an earlier section that appears later', async () => {
      const store = await openScreen(withSections('tool', 'holder'));
      expect(await screen.findByRole('tab', { name: 'Your tools · 1' })).toHaveAttribute('aria-selected', 'true');

      load(store, SUGGESTIONS_OVERVIEW);

      expect(tab('Needs a step · 1')).toHaveAttribute('aria-selected', 'false');
      expect(sectionTitles()).toStrictEqual(['Your tools']);

      load(store, withSections('step', 'holder'));

      expect(sectionTitles()).toStrictEqual(['Needs a step from you']);
    });

    it('keeps the section shown first in a scan when others come before it, though another was open before', async () => {
      const store = await openScreen(SUGGESTIONS_OVERVIEW);
      expect(await screen.findByRole('tab', { name: 'Needs a step · 1' })).toHaveAttribute('aria-selected', 'true');

      act(() => {
        store.dispatch(NEXT_STARTED);
      });
      load(store, duringNext(withSections('held-back')));
      expect(sectionTitles()).toStrictEqual(['Held back for now']);
      load(store, duringNext(withSections('step', 'held-back')));
      expect(sectionTitles()).toStrictEqual(['Held back for now']);
      act(() => {
        store.dispatch(NEXT_FINISHED);
      });
      load(store, afterNext(SUGGESTIONS_OVERVIEW));

      expect(tab('Held back · 2')).toHaveAttribute('aria-selected', 'true');
      expect(sectionTitles()).toStrictEqual(['Held back for now']);
    });

    it('opens the first tab when it comes back from a tool no longer there', async () => {
      await openScreen(withSections('step', 'holder'), 'docker/orbstack');

      expect(await screen.findByRole('tab', { name: 'Needs a step · 1' })).toHaveAttribute('aria-selected', 'true');
    });
  });

  describe('positive cases', () => {
    it('tells when the scan finished, with Scan again', async () => {
      await openScreen(SUGGESTIONS_OVERVIEW);

      expect(await screen.findByText('From the scan 2 minutes ago')).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'Scan again' })).toBeInTheDocument();
    });

    it('shows the summary, What you can do and a tab per section in the core order, with its count', async () => {
      await openScreen({
        ...SUGGESTIONS_OVERVIEW,
        suggestions: SUGGESTIONS_OVERVIEW.suggestions.map((total) =>
          total.section === 'step' ? { ...total, lines: 140, notable: 128 } : total,
        ),
      });

      expect(await screen.findByRole('region', { name: 'Suggestions by section' })).toBeInTheDocument();
      expect(screen.getByText('What you can do')).toBeInTheDocument();
      expect(screen.getByRole('tablist', { name: 'What you can do' })).toBeInTheDocument();
      expect(tabNames()).toStrictEqual([
        'Needs a step · 128',
        'Your tools · 1',
        'Held back · 2',
        'Only you · 2',
        'Your data · 2',
      ]);
    });

    it('opens the first tab, with only its section in the page', async () => {
      await openScreen(SUGGESTIONS_OVERVIEW);

      expect(await screen.findByRole('tab', { name: 'Needs a step · 1' })).toHaveAttribute('aria-selected', 'true');
      expect(sectionTitles()).toStrictEqual(['Needs a step from you']);
      expect(
        within(screen.getByRole('tabpanel')).getByRole('region', { name: 'Needs a step from you' }),
      ).toBeInTheDocument();
    });

    it('moves between the tabs with the arrows', async () => {
      await openScreen(SUGGESTIONS_OVERVIEW);

      fireEvent.keyDown(await screen.findByRole('tab', { name: 'Needs a step · 1' }), { key: 'ArrowRight' });

      expect(tab('Your tools · 1')).toHaveFocus();
      expect(sectionTitles()).toStrictEqual(['Your tools']);

      fireEvent.keyDown(tab('Your tools · 1'), { key: 'End' });

      expect(tab('Your data · 2')).toHaveFocus();
      expect(sectionTitles()).toStrictEqual(['Your data and the system']);
    });

    it('opens the tab the user picked again when a new scan finds its section', async () => {
      const store = await openScreen(SUGGESTIONS_OVERVIEW);
      fireEvent.click(await screen.findByRole('tab', { name: 'Your data · 2' }));

      act(() => {
        store.dispatch(NEXT_STARTED);
      });
      load(store, duringNext(withSections('step', 'tool')));
      expect(sectionTitles()).toStrictEqual(['Needs a step from you']);
      load(store, duringNext(SUGGESTIONS_OVERVIEW));

      expect(tab('Your data · 2')).toHaveAttribute('aria-selected', 'true');
      expect(sectionTitles()).toStrictEqual(['Your data and the system']);
    });

    it('a press on a legend row opens its tab and focuses it, the open one too', async () => {
      await openScreen(SUGGESTIONS_OVERVIEW);
      const row = await screen.findByRole('button', { name: 'Held back 1.2 GB' });

      fireEvent.click(row);

      expect(tab('Held back · 2')).toHaveAttribute('aria-selected', 'true');
      expect(tab('Held back · 2')).toHaveFocus();
      expect(sectionTitles()).toStrictEqual(['Held back for now']);

      row.focus();
      fireEvent.click(row);

      expect(tab('Held back · 2')).toHaveFocus();
    });

    it('still asks a tool after a visit to another tab, until the core answers', async () => {
      const calls: unknown[] = [];
      let answer = (): void => undefined;
      const store = await openScreen(SUGGESTIONS_OVERVIEW, 'docker/orbstack', {
        checkInsights: (args): Promise<null> => {
          calls.push(args);

          return new Promise<null>((resolve) => {
            answer = (): void => {
              resolve(null);
            };
          });
        },
      });
      act(() => {
        for (const event of SUGGESTIONS_SCAN) {
          store.dispatch(event);
        }
        store.dispatch({ overview: SUGGESTIONS_OVERVIEW, type: 'overview-loaded' });
      });
      fireEvent.click(await screen.findByRole('button', { name: 'Check again' }));
      await waitFor(() => {
        expect(calls).toStrictEqual([{ module: 'docker' }]);
      });

      fireEvent.click(tab('Only you · 2'));
      expect(screen.queryByRole('button', { name: 'Check again' })).not.toBeInTheDocument();
      fireEvent.click(tab('Your tools · 1'));

      expect(screen.getByText('Asking OrbStack…')).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'Check again' })).toBeDisabled();

      act(() => {
        answer();
      });

      await waitFor(() => {
        expect(screen.getByRole('button', { name: 'Check again' })).toBeEnabled();
      });
      expect(screen.queryByText('Asking OrbStack…')).not.toBeInTheDocument();
      expect(calls).toHaveLength(1);
    });

    it('comes back from a tool to Your tools', async () => {
      await openScreen(SUGGESTIONS_OVERVIEW, 'docker/orbstack');

      expect(await screen.findByRole('tab', { name: 'Your tools · 1' })).toHaveAttribute('aria-selected', 'true');
      expect(sectionTitles()).toStrictEqual(['Your tools']);
    });

    it('a ticked held-back row brings up the selection bar with Review and Deselect all', async () => {
      const store = await openScreen(SUGGESTIONS_OVERVIEW);
      act(() => {
        for (const event of SUGGESTIONS_SCAN) {
          store.dispatch(event);
        }
        store.dispatch({ overview: SUGGESTIONS_OVERVIEW, type: 'overview-loaded' });
      });

      expect(screen.queryByRole('region', { name: 'Selection' })).not.toBeInTheDocument();

      fireEvent.click(tab('Held back · 2'));
      fireEvent.click(await screen.findByRole('checkbox', { name: 'Select held-build-cache' }));
      const bar = await screen.findByRole('region', { name: 'Selection' });

      expect(bar).toHaveTextContent('1 item to review');
      expect(within(bar).getByRole('button', { name: 'Review' })).toBeInTheDocument();
      fireEvent.click(within(bar).getByRole('button', { name: 'Deselect all' }));

      expect(store.getState().selection.findings.size).toBe(0);
    });
  });
});
