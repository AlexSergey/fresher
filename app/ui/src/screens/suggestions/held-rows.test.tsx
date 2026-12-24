import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import type {
  Event,
  Finding,
  FindingsPage,
  FindingsQuery,
  LeftOutCount,
  Overview,
  SettingsView,
  SuggestionSection,
} from '../../ipc/bindings.generated';

import { mockCore, sampleAgreementAnswers, sampleStorageAnswers } from '../../ipc/mock';
import { createNavigation } from '../../state/navigation';
import { isNothingSelected } from '../../state/selection';
import { summarizeBrought } from '../../state/selection-summary';
import { type CoreStore, createCoreStore } from '../../state/store';
import { FINDING_DICTIONARY } from '../../test/finding-fixtures';
import { pageOf } from '../../test/page-of';
import {
  HELD_FINDING,
  heldFinding,
  recentOf,
  SUGGESTIONS_DICTIONARY,
  SUGGESTIONS_FINDINGS,
  SUGGESTIONS_MODULES,
  SUGGESTIONS_OVERVIEW,
  SUGGESTIONS_SCAN,
} from '../../test/suggestions-scan';
import { AppProviders } from '../app-providers';
import { HeldRows } from './held-rows';

const MB = 1_000_000;

type Answers = {
  // What the temporary files left out, when not the scan's own.
  readonly counts?: readonly LeftOutCount[];
  readonly getFindings?: (query: FindingsQuery) => FindingsPage | Promise<FindingsPage>;
  readonly getSettings?: () => Promise<SettingsView>;
  readonly overview?: Overview;
  readonly revealFinding?: (args: unknown) => null;
};

const eventsWith = (counts: readonly LeftOutCount[] | undefined): readonly Event[] =>
  SUGGESTIONS_SCAN.map((event) =>
    event.type === 'module-finished' && event.module === 'temp' && counts !== undefined
      ? { ...event, leftOut: [...counts] }
      : event,
  );

// The section's card once the Suggestions scan has finished and the core has listed its held-back findings.
const scanned = async ({
  counts,
  getFindings = (query): FindingsPage => pageOf(SUGGESTIONS_FINDINGS, query),
  getSettings = (): Promise<SettingsView> => new Promise(() => undefined),
  overview = SUGGESTIONS_OVERVIEW,
  revealFinding = (): null => null,
}: Answers = {}): Promise<CoreStore> => {
  mockCore({
    ...sampleAgreementAnswers,
    ...sampleStorageAnswers,
    getDictionary: () => ({ ...FINDING_DICTIONARY, ...SUGGESTIONS_DICTIONARY }),
    getFindings: (args) => getFindings((args as { readonly query: FindingsQuery }).query),
    getModules: () => SUGGESTIONS_MODULES,
    getOverview: () => overview,
    getSettings,
    revealFinding,
  });
  const store = createCoreStore();

  render(
    <AppProviders navigation={createNavigation()} store={store}>
      <HeldRows />
    </AppProviders>,
  );
  await waitFor(() => {
    expect(store.getState().dictionary).not.toBeNull();
    expect(store.getState().overview).not.toBeNull();
  });
  act(() => {
    for (const event of eventsWith(counts)) {
      store.dispatch(event);
    }
    // The core's counts once the scan is over: its start forgot the last ones.
    store.dispatch({ overview, type: 'overview-loaded' });
  });

  return store;
};

// The left-out lines' list: the `Recent` counts.
const LEFT_OUT = 'Left out of this list';

const heldRow = async (): Promise<HTMLElement> => screen.findByRole('listitem', { name: 'held-build-cache' });

// The fold's toggle, folded or not.
const FOLD = /^Show (?:\d|less)/u;

// Held-back findings of these sizes in MB, each named by its size.
const heldOf = (...sizes: readonly number[]): readonly Finding[] =>
  sizes.map((megabytes, index) => heldFinding(910 + index, `item-${String(megabytes)}`, megabytes * MB));

// Five sizes that fill the places in view, and the names of their rows.
const FIVE = [900, 800, 700, 600, 500] as const;
const FIVE_ROWS = FIVE.map((megabytes) => `item-${String(megabytes)}`);

// The overview whose core counts `notable` large lines held back.
const withNotable = (notable: number): Overview => ({
  ...SUGGESTIONS_OVERVIEW,
  suggestions: SUGGESTIONS_OVERVIEW.suggestions.map((total) =>
    total.section === 'held-back' ? { ...total, notable } : total,
  ),
});

// The card over these findings and recent counts only, some of them folded.
const listed = async (findings: readonly Finding[], counts: readonly LeftOutCount[] = []): Promise<CoreStore> => {
  const store = await scanned({ counts, getFindings: (query) => pageOf(findings, query) });
  await screen.findAllByRole('button', { name: FOLD });

  return store;
};

// The names of the rows in view, in the page's order.
const rowNames = (): readonly string[] =>
  screen
    .queryAllByRole<HTMLInputElement>('checkbox')
    .map(({ labels }) => (labels?.[0]?.textContent ?? '').replace('Select ', ''));

const rowBox = (name: string): HTMLElement => screen.getByRole('checkbox', { name: `Select ${name}` });

const foldToggle = (name: RegExp | string = FOLD): HTMLElement => screen.getByRole('button', { name });

// Whether the element a toggle controls is in the page.
const controlsSomething = (toggle: HTMLElement): boolean =>
  // eslint-disable-next-line testing-library/no-node-access -- the folded part is hidden, with no role to query by
  document.getElementById(toggle.getAttribute('aria-controls') ?? '') !== null;

// The overview with one more byte in the total of `section`.
const grown = (section: SuggestionSection): Overview => ({
  ...SUGGESTIONS_OVERVIEW,
  suggestions: SUGGESTIONS_OVERVIEW.suggestions.map((total) =>
    total.section === section ? { ...total, sizes: { ...total.sizes, allocated: total.sizes.allocated + 1 } } : total,
  ),
});

// `get_findings` whose answers wait for the test: each call's `answer` resolves it.
const waiting = (): {
  readonly answers: ((findings: readonly Finding[]) => Promise<void>)[];
  readonly getFindings: (query: FindingsQuery) => Promise<FindingsPage>;
} => {
  const answers: ((findings: readonly Finding[]) => Promise<void>)[] = [];

  return {
    answers,
    getFindings: (query) =>
      new Promise<FindingsPage>((resolve) => {
        answers.push(async (findings) => {
          await act(async () => {
            resolve(pageOf(findings, query));
            await Promise.resolve();
          });
        });
      }),
  };
};

const NOTE = /^A ticked line goes to Review/u;

describe('HeldRows', () => {
  describe('negative cases', () => {
    it('shows no toggle when nothing is folded', async () => {
      await scanned();
      await heldRow();

      expect(screen.queryByRole('button', { name: FOLD })).toBeNull();
      expect(screen.queryByText(/^Nothing here takes/u)).toBeNull();
    });

    it('draws nothing of the fold while the findings are on their way', async () => {
      let answer = (): void => undefined;
      await scanned({
        counts: [recentOf('temp.old-files', 130 * MB)],
        getFindings: (query) =>
          new Promise<FindingsPage>((resolve) => {
            answer = (): void => {
              resolve(pageOf(heldOf(...FIVE, 120), query));
            };
          }),
      });

      expect(screen.queryByRole('button')).toBeNull();
      expect(screen.queryByText(/^Nothing here takes/u)).toBeNull();

      act(() => {
        answer();
      });

      expect(await screen.findByRole('button', { name: 'Show 2 more · 250 MB' })).toBeInTheDocument();
      expect(rowNames()).toStrictEqual(FIVE_ROWS);
    });

    it('shows every large count and no fold when the core could not list the findings', async () => {
      await scanned({
        counts: [recentOf('temp.old-files', 130 * MB), recentOf('logs.app-logs', 30 * MB), recentOf('temp.empty', 0)],
        getFindings: () => {
          throw new Error('not today');
        },
      });

      expect(await screen.findByRole('button', { name: /^2 items left out \(130 MB\)/u })).toBeInTheDocument();
      expect(within(screen.getByRole('list', { name: LEFT_OUT })).getAllByRole('button')).toHaveLength(1);
      expect(screen.queryByRole('button', { name: FOLD })).toBeNull();
      expect(screen.queryByText(/^Nothing here takes/u)).toBeNull();
    });

    it('says nothing of the fold until the ignored categories are known, then leaves them out', async () => {
      let answer = (): void => undefined;
      await scanned({
        counts: [recentOf('temp.old-files', 500 * MB), recentOf('logs.app-logs', 30 * MB)],
        getFindings: (query) => pageOf(heldOf(40), query),
        getSettings: () =>
          new Promise<SettingsView>((resolve) => {
            answer = (): void => {
              resolve({
                file: 'loaded',
                problems: [],
                settings: [],
                values: { 'core.ignore.categories': { kind: 'ids', value: ['logs.app-logs'] } },
              });
            };
          }),
        overview: { ...SUGGESTIONS_OVERVIEW, ignored: { ...SUGGESTIONS_OVERVIEW.ignored, categories: 1 } },
      });
      await act(async () => {
        await Promise.resolve();
      });

      expect(screen.queryByRole('button')).toBeNull();
      expect(screen.queryByText(/^Nothing here takes/u)).toBeNull();

      act(() => {
        answer();
      });

      expect(await screen.findByText('1 smaller than 100 MB is not listed.')).toBeInTheDocument();
      expect(screen.getByRole('button', { name: /\(500 MB\)/u })).toBeInTheDocument();
      expect(screen.queryByText(/30 MB/u)).toBeNull();
    });

    it('a recent count that takes nothing is neither drawn nor counted', async () => {
      await listed(heldOf(...FIVE, 120), [recentOf('temp.empty', 0)]);

      fireEvent.click(foldToggle('Show 1 more · 120 MB'));

      expect(rowNames()).toStrictEqual([...FIVE_ROWS, 'item-120']);
      expect(screen.queryByText(/not listed/u)).toBeNull();
      expect(screen.queryByRole('list', { name: LEFT_OUT })).toBeNull();
    });

    it('lists no small line, but says how many there are, the ones the page does not list too', async () => {
      await scanned({
        counts: [recentOf('temp.old-files', 30 * MB)],
        getFindings: (query) => ({ ...pageOf(heldOf(300, 40, 20), query), total: 12 }),
        overview: withNotable(1),
      });

      expect(await screen.findByText('12 smaller than 100 MB are not listed.')).toBeInTheDocument();
      expect(rowNames()).toStrictEqual(['item-300']);
      expect(screen.queryByRole('list', { name: LEFT_OUT })).toBeNull();
      expect(screen.queryByRole('button', { name: FOLD })).toBeNull();
      expect(screen.queryByText(/^Nothing here takes/u)).toBeNull();
    });

    it('says that nothing is large when every line is small, without the note on ticked lines', async () => {
      await scanned({
        counts: [recentOf('temp.old-files', 30 * MB)],
        getFindings: (query) => pageOf(heldOf(40, 20), query),
        overview: withNotable(0),
      });

      expect(await screen.findByText('Nothing here takes 100 MB or more.')).toBeInTheDocument();
      expect(screen.getByText(/3 smaller than 100 MB are not listed\./u)).toBeInTheDocument();
      expect(rowNames()).toStrictEqual([]);
      expect(screen.queryByText(NOTE)).toBeNull();
    });

    it("nothing is ticked before the user's click", async () => {
      const store = await scanned();

      const box = within(await heldRow()).getByRole('checkbox', { name: 'Select held-build-cache' });

      expect(box).not.toBeChecked();
      expect(isNothingSelected(store.getState().selection)).toBe(true);
    });

    it('a recent count has no checkbox', async () => {
      await scanned();
      await heldRow();

      const lines = screen.getByRole('list', { name: LEFT_OUT });

      expect(within(lines).getByRole('button', { name: /4,712 items left out/u })).toBeInTheDocument();
      expect(within(lines).queryByRole('checkbox')).toBeNull();
      expect(screen.getAllByRole('checkbox')).toHaveLength(1);
      expect(screen.queryByRole('checkbox', { name: /all/iu })).toBeNull();
    });

    it('lists neither an offered nor a locked finding', async () => {
      await scanned();
      await heldRow();

      expect(screen.queryByText('locked-export')).toBeNull();
      expect(screen.getAllByRole('listitem', { name: /./u })).toHaveLength(1);
    });

    it('drops the rows of the earlier scan when a new one starts, and a late answer about it', async () => {
      const { answers, getFindings } = waiting();
      const store = await scanned({ counts: [], getFindings });
      await waitFor(() => {
        expect(answers).toHaveLength(1);
      });
      await answers[0]?.(heldOf(300, 20));
      expect(rowNames()).toStrictEqual(['item-300']);

      act(() => {
        store.dispatch({ overview: grown('held-back'), type: 'overview-loaded' });
      });
      expect(answers).toHaveLength(2);

      act(() => {
        store.dispatch({ modules: ['temp'], scan: 2, type: 'scan-started' });
      });

      expect(rowNames()).toStrictEqual([]);

      await answers[1]?.(heldOf(300, 20));

      expect(rowNames()).toStrictEqual([]);
    });

    it('asks again when the new scan is over, though its sums are the same', async () => {
      const { answers, getFindings } = waiting();
      const store = await scanned({ counts: [], getFindings });
      await waitFor(() => {
        expect(answers).toHaveLength(1);
      });
      const { lastScan } = SUGGESTIONS_OVERVIEW;
      expect(lastScan).not.toBeNull();

      act(() => {
        store.dispatch({ modules: ['temp'], scan: 2, type: 'scan-started' });
      });
      await answers.at(-1)?.([]);
      const asked = answers.length;
      act(() => {
        store.dispatch({ kind: { kind: 'full' }, outcome: { kind: 'completed' }, scan: 2, type: 'scan-finished' });
        store.dispatch({
          overview: { ...SUGGESTIONS_OVERVIEW, lastScan: lastScan === null ? null : { ...lastScan, scan: 2 } },
          type: 'overview-loaded',
        });
      });

      expect(answers).toHaveLength(asked + 1);
      await answers.at(-1)?.(heldOf(200));
      expect(rowNames()).toStrictEqual(['item-200']);
    });

    it('draws no ticked finding that is not held back, nor one the core does not count', async () => {
      const store = await listed(heldOf(...FIVE, 120));

      act(() => {
        store.dispatch({ finding: heldFinding(990, 'gone', 10 * MB), type: 'toggle-finding' });
        const { hold, ...offered } = heldFinding(991, 'offered', 10 * MB);
        expect(hold).toBe('recent');
        store.dispatch({ finding: offered, type: 'toggle-finding' });
      });

      expect(rowNames()).toStrictEqual(FIVE_ROWS);
      expect(foldToggle()).toHaveAccessibleName('Show 1 more · 120 MB');
    });
  });

  describe('positive cases', () => {
    it('stays unfolded, with its rows and the focus, when only another section changes', async () => {
      const getFindings = vi.fn((query: FindingsQuery) => pageOf(heldOf(...FIVE, 130, 120), query));
      const store = await scanned({ counts: [], getFindings });
      fireEvent.click(await screen.findByRole('button', { name: FOLD }));
      rowBox('item-120').focus();
      const asked = getFindings.mock.calls.length;

      act(() => {
        store.dispatch({ overview: grown('tool'), type: 'overview-loaded' });
      });

      expect(foldToggle()).toHaveAccessibleName('Show less');
      expect(rowNames()).toStrictEqual([...FIVE_ROWS, 'item-130', 'item-120']);
      expect(rowBox('item-120')).toHaveFocus();
      expect(getFindings).toHaveBeenCalledTimes(asked);
    });

    it('keeps the last rows until the new ones come when its own total changes', async () => {
      const { answers, getFindings } = waiting();
      const store = await scanned({ counts: [], getFindings });
      await waitFor(() => {
        expect(answers).toHaveLength(1);
      });
      await answers[0]?.(heldOf(...FIVE, 130, 120));
      fireEvent.click(foldToggle());
      rowBox('item-130').focus();

      act(() => {
        store.dispatch({ overview: grown('held-back'), type: 'overview-loaded' });
      });

      expect(answers).toHaveLength(2);
      expect(rowNames()).toStrictEqual([...FIVE_ROWS, 'item-130', 'item-120']);

      await answers[1]?.(heldOf(...FIVE, 130));

      expect(rowNames()).toStrictEqual([...FIVE_ROWS, 'item-130']);
      expect(foldToggle()).toHaveAccessibleName('Show less');
      expect(rowBox('item-130')).toHaveFocus();
    });

    it('ticking one of the five largest changes nothing else in view', async () => {
      await listed(heldOf(600, 500, 400, 300, 200, 150));
      const inView = rowNames();

      fireEvent.click(rowBox('item-400'));

      expect(rowNames()).toStrictEqual(inView);
      expect(foldToggle()).toHaveAccessibleName('Show 1 more · 150 MB');

      fireEvent.click(rowBox('item-400'));

      expect(rowNames()).toStrictEqual(inView);
    });

    it('a ticked finding the page does not list is in view, and not in the number of the rest', async () => {
      const store = await scanned({
        counts: [],
        getFindings: (query) => ({ ...pageOf(heldOf(...FIVE, 140), query), total: 16 }),
        overview: withNotable(16),
      });
      expect(await screen.findByRole('button', { name: 'Show 11 more · at least 140 MB' })).toBeInTheDocument();

      act(() => {
        store.dispatch({ finding: heldFinding(990, 'far-down', 110 * MB), type: 'toggle-finding' });
      });

      expect(rowNames()).toStrictEqual([...FIVE_ROWS, 'far-down']);
      expect(rowBox('far-down')).toBeChecked();
      fireEvent.click(foldToggle('Show 10 more · at least 140 MB'));
      expect(screen.getByText('And 9 more items')).toBeInTheDocument();
    });

    it('the toggle names the folded part it controls', async () => {
      await listed(heldOf(...FIVE, 120));

      expect(foldToggle()).toHaveAttribute('aria-expanded', 'false');
      expect(controlsSomething(foldToggle())).toBe(true);
    });

    it('findings and recent counts share the five places, rows first in each part', async () => {
      await listed(heldOf(600, 400, 200, 120), [
        recentOf('temp.old-files', 500 * MB),
        recentOf('logs.app', 300 * MB),
        recentOf('logs.system', 110 * MB),
      ]);

      expect(rowNames()).toStrictEqual(['item-600', 'item-400', 'item-200']);
      const lines = within(screen.getByRole('list', { name: LEFT_OUT }));
      expect(lines.getAllByRole('button').map((line) => line.textContent)).toStrictEqual([
        expect.stringContaining('(500 MB)'),
        expect.stringContaining('(300 MB)'),
      ]);

      const toggle = foldToggle('Show 2 more · 230 MB');
      fireEvent.click(toggle);

      expect(rowNames()).toStrictEqual(['item-600', 'item-400', 'item-200', 'item-120']);
      expect(screen.getByRole('button', { name: /\(110 MB\)/u })).toBeInTheDocument();
      expect(toggle).toHaveAccessibleName('Show less');
    });

    it('a small row the user ticked stays listed, and off the list once unticked', async () => {
      const store = await scanned({ counts: [], getFindings: (query) => pageOf(heldOf(300, 20), query) });
      expect(await screen.findByText('1 smaller than 100 MB is not listed.')).toBeInTheDocument();
      const [, small] = heldOf(300, 20);

      act(() => {
        store.dispatch({ finding: small as Finding, type: 'toggle-finding' });
      });

      expect(rowNames()).toStrictEqual(['item-300', 'item-20']);
      expect(screen.queryByText(/not listed/u)).toBeNull();
      rowBox('item-20').focus();

      fireEvent.click(rowBox('item-20'));

      expect(rowNames()).toStrictEqual(['item-300']);
      expect(rowBox('item-300')).toHaveFocus();
      expect(screen.getByText('1 smaller than 100 MB is not listed.')).toBeInTheDocument();
    });

    it('a ticked folded row stays where it is until the fold closes, then in view beside five others', async () => {
      await listed(heldOf(...FIVE, 130, 120));
      const toggle = foldToggle('Show 2 more · 250 MB');
      fireEvent.click(toggle);
      rowBox('item-120').focus();
      fireEvent.click(rowBox('item-120'));

      expect(rowNames().at(-1)).toBe('item-120');
      expect(rowBox('item-120')).toHaveFocus();

      fireEvent.click(toggle);

      expect(rowNames()).toStrictEqual([...FIVE_ROWS, 'item-120']);
      expect(rowBox('item-120')).toBeChecked();
      expect(toggle).toHaveAccessibleName('Show 1 more · 130 MB');
    });

    it('a row past the five unticked goes back to its place in the fold, and the focus to the toggle', async () => {
      await listed(heldOf(...FIVE, 130, 120));
      fireEvent.click(foldToggle());
      fireEvent.click(rowBox('item-130'));
      fireEvent.click(foldToggle());
      rowBox('item-130').focus();

      fireEvent.click(rowBox('item-130'));

      expect(rowNames()).toStrictEqual(FIVE_ROWS);
      expect(foldToggle('Show 2 more · 250 MB')).toHaveFocus();

      fireEvent.click(foldToggle());

      expect(rowNames()).toStrictEqual([...FIVE_ROWS, 'item-130', 'item-120']);
    });

    it('unticking by the pointer, with the focus elsewhere, does not move the focus', async () => {
      await listed(heldOf(...FIVE, 130, 120));
      fireEvent.click(foldToggle());
      fireEvent.click(rowBox('item-130'));
      fireEvent.click(foldToggle());

      fireEvent.click(rowBox('item-130'));

      expect(rowNames()).toStrictEqual(FIVE_ROWS);
      expect(document.body).toHaveFocus();
    });

    it('keeps the focus on a row when folding leaves nothing to unfold', async () => {
      await listed(heldOf(...FIVE, 130));
      fireEvent.click(foldToggle());
      fireEvent.click(rowBox('item-130'));
      foldToggle().focus();

      fireEvent.click(foldToggle());

      expect(screen.queryByRole('button', { name: FOLD })).toBeNull();
      expect(rowBox('item-130')).toHaveFocus();
    });

    it('counts the findings the page does not list, marks the size, and says so in the unfolded part', async () => {
      const findings = heldOf(...FIVE, 140, 130);
      await scanned({
        counts: [],
        getFindings: (query) => ({ ...pageOf(findings, query), total: 35 }),
        overview: withNotable(35),
      });

      const toggle = await screen.findByRole('button', { name: 'Show 30 more · at least 270 MB' });
      expect(screen.queryByText('And 28 more items')).toBeNull();

      fireEvent.click(toggle);

      expect(screen.getByText('And 28 more items')).toBeInTheDocument();
    });

    it('ticking a row adds it to the selection at high', async () => {
      const store = await scanned();
      const row = await heldRow();

      expect(within(row).getByText('High')).toBeInTheDocument();

      fireEvent.click(within(row).getByRole('checkbox', { name: 'Select held-build-cache' }));

      const { selection } = store.getState();

      expect([...selection.findings.keys()]).toStrictEqual([HELD_FINDING.id]);
      expect(summarizeBrought(selection, SUGGESTIONS_OVERVIEW.totals)).toMatchObject({
        count: 1,
        highest: 'high',
        sizes: { allocated: HELD_FINDING.sizes.allocated },
      });
      expect(within(row).getByRole('checkbox', { name: 'Select held-build-cache' })).toBeChecked();
    });

    it('a second click takes the row back out of the selection', async () => {
      const store = await scanned();
      const box = within(await heldRow()).getByRole('checkbox', { name: 'Select held-build-cache' });

      fireEvent.click(box);
      fireEvent.click(box);

      expect(isNothingSelected(store.getState().selection)).toBe(true);
    });

    it('shows the path from ~, the reason and Show in Finder', async () => {
      const reveal = vi.fn(() => null);
      await scanned({ revealFinding: reveal });
      const row = await heldRow();

      expect(within(row).getByRole('checkbox')).toHaveAccessibleDescription(
        'Changed or read recently; an app may still be using it. Your Mac clears these on its own when it can.',
      );
      fireEvent.click(within(row).getByRole('button', { name: 'Show in Finder' }));

      await waitFor(() => {
        expect(reveal).toHaveBeenCalledWith(expect.objectContaining({ finding: HELD_FINDING.id }));
      });
    });

    it('says what a ticked line goes through', async () => {
      await scanned();
      await heldRow();

      expect(
        screen.getByText(
          'A ticked line goes to Review like any other and passes the same checks before anything is removed.',
        ),
      ).toBeInTheDocument();
    });
  });
});
