import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import type { Coverage, Event, LeftOutCount, Overview } from '../../ipc/bindings.generated';

import { setCoreDictionary } from '../../i18n';
import { mockCore, sampleAgreementAnswers, sampleStorageAnswers } from '../../ipc/mock';
import { createNavigation } from '../../state/navigation';
import { createCoreStore } from '../../state/store';
import { ACCESS_DICTIONARY, allFiles, FULL_COVERAGE, LIMITED_COVERAGE } from '../../test/demo-scan';
import {
  quitStep,
  STEP_COUNT,
  SUGGESTIONS_DICTIONARY,
  SUGGESTIONS_MODULES,
  SUGGESTIONS_OVERVIEW,
  SUGGESTIONS_SCAN,
} from '../../test/suggestions-scan';
import { AppProviders } from '../app-providers';
import { StepTile, StepTiles } from './step-tiles';

const MB = 1_000_000;

// The scan's events with `coverage` as the scan's coverage and, when given, `counts` as what the app caches left out.
const scanWith = (coverage: Coverage, counts?: readonly LeftOutCount[]): readonly Event[] =>
  SUGGESTIONS_SCAN.map((event) => {
    if (event.type === 'scan-coverage') {
      return { ...event, coverage };
    }

    return event.type === 'module-finished' && event.module === 'app-caches' && counts !== undefined
      ? { ...event, leftOut: [...counts] }
      : event;
  });

// Open apps with caches of these sizes, in MB.
const quitSteps = (...sizes: readonly number[]): readonly LeftOutCount[] =>
  sizes.map((megabytes) => quitStep(`App ${String(megabytes)}`, `app-${String(megabytes)}`, megabytes * MB));

// The tiles once the core has answered and the Suggestions scan has finished with `coverage`.
const renderTiles = async (
  coverage: Coverage = FULL_COVERAGE,
  overview: Overview = SUGGESTIONS_OVERVIEW,
  counts?: readonly LeftOutCount[],
): Promise<void> => {
  mockCore({
    ...sampleAgreementAnswers,
    ...sampleStorageAnswers,
    getAccessStatus: () => allFiles('denied'),
    getDictionary: () => ({ ...SUGGESTIONS_DICTIONARY, ...ACCESS_DICTIONARY }),
    getModules: () => SUGGESTIONS_MODULES,
    getOverview: () => overview,
  });
  const store = createCoreStore();

  render(
    <AppProviders navigation={createNavigation()} store={store}>
      <StepTiles />
    </AppProviders>,
  );
  await waitFor(() => {
    expect(store.getState().dictionary).not.toBeNull();
    expect(store.getState().overview).not.toBeNull();
  });
  act(() => {
    for (const event of scanWith(coverage, counts)) {
      store.dispatch(event);
    }
    store.dispatch({ overview, type: 'overview-loaded' });
  });
};

const tiles = (): HTMLElement[] =>
  screen
    .queryAllByRole('listitem')
    .filter((item) => item.hasAttribute('aria-label') || item.hasAttribute('aria-labelledby'));

const titles = (): readonly string[] =>
  screen.queryAllByRole('heading', { level: 3 }).map((heading) => heading.textContent);

// Whether the element a toggle controls is in the page.
const controlsSomething = (toggle: HTMLElement): boolean =>
  // eslint-disable-next-line testing-library/no-node-access -- the folded part is hidden, with no role to query by
  document.getElementById(toggle.getAttribute('aria-controls') ?? '') !== null;

const foldToggle = (name: RegExp | string): HTMLElement => screen.getByRole('button', { name });

describe('StepTiles', () => {
  describe('negative cases', () => {
    it('shows no toggle when nothing is folded', async () => {
      await renderTiles(FULL_COVERAGE, SUGGESTIONS_OVERVIEW, quitSteps(500, 400, 300, 200, 100));

      expect(titles()).toHaveLength(5);
      expect(screen.queryByRole('button', { name: /^Show/u })).toBeNull();
      expect(screen.queryByText(/^Nothing here takes/u)).toBeNull();
    });

    it('draws no step that takes nothing, and counts none', async () => {
      await renderTiles(FULL_COVERAGE, SUGGESTIONS_OVERVIEW, quitSteps(500, 0));

      expect(titles()).toStrictEqual(['Quit App 500 to free 500 MB']);
      expect(screen.queryByText(/not listed/u)).toBeNull();
    });

    it('lists no small step, but says how many there are', async () => {
      await renderTiles(FULL_COVERAGE, SUGGESTIONS_OVERVIEW, quitSteps(500, 20, 10));

      expect(titles()).toStrictEqual(['Quit App 500 to free 500 MB']);
      expect(screen.queryByRole('button', { name: /^Show/u })).toBeNull();
      expect(screen.getByText('2 smaller than 100 MB are not listed.')).toBeInTheDocument();
      expect(screen.queryByText(/^Nothing here takes/u)).toBeNull();
    });

    it('says that nothing is large when every step is small', async () => {
      await renderTiles(FULL_COVERAGE, SUGGESTIONS_OVERVIEW, quitSteps(40, 20));

      expect(titles()).toStrictEqual([]);
      expect(screen.getByText('Nothing here takes 100 MB or more.')).toBeInTheDocument();
      expect(screen.getByText(/2 smaller than 100 MB are not listed\./u)).toBeInTheDocument();
    });

    it('takes the threshold the core used', async () => {
      await renderTiles(FULL_COVERAGE, { ...SUGGESTIONS_OVERVIEW, suggestionsMinSize: 500 * MB }, quitSteps(400, 300));

      expect(screen.getByText('Nothing here takes 500 MB or more.')).toBeInTheDocument();
      expect(screen.getByText(/2 smaller than 500 MB are not listed\./u)).toBeInTheDocument();
    });

    it('shows no kept or recent count', async () => {
      await renderTiles();

      expect(await screen.findByRole('heading', { level: 3, name: 'Quit Slack to free 620 MB' })).toBeInTheDocument();
      // Xcode's count kept for good and the temporary items changed lately are not steps.
      expect(tiles()).toHaveLength(1);
      expect(screen.queryByText(/item-1/u)).toBeNull();
      expect(screen.queryByRole('heading', { level: 3, name: /Device Support|Temporary/u })).toBeNull();
    });

    it('a step count without its step is titled by its reason, never by another text', () => {
      setCoreDictionary(SUGGESTIONS_DICTIONARY);
      const { step, ...withoutStep } = STEP_COUNT;

      expect(step).toBeDefined();

      render(
        <ul>
          <StepTile count={withoutStep} home={null} icon="cache" />
        </ul>,
      );

      const reason = 'This app, or a part of it, is open and may be using its cache. Quit it and scan again.';

      expect(screen.getByRole('heading', { level: 3, name: reason })).toBeInTheDocument();
      expect(screen.getAllByText(reason)).toHaveLength(1);
      expect(screen.queryByText(/App caches|Quit Slack/u)).toBeNull();
    });

    it('shows no step for a hidden module', async () => {
      await renderTiles(FULL_COVERAGE, {
        ...SUGGESTIONS_OVERVIEW,
        hiddenModules: [{ by: 'module', module: 'app-caches' }],
      });

      expect(screen.queryByRole('heading', { level: 3 })).toBeNull();
      expect(screen.queryByRole('list')).toBeNull();
    });

    it('a step tile has no Show in Finder and nothing to tick', async () => {
      await renderTiles();

      const tile = await screen.findByRole('listitem', { name: 'Quit Slack to free 620 MB' });

      expect(within(tile).queryByRole('button', { name: 'Show in Finder' })).toBeNull();
      expect(within(tile).queryByRole('checkbox')).toBeNull();
    });
  });

  describe('positive cases', () => {
    it('titles the tile with the step', async () => {
      await renderTiles();

      const tile = await screen.findByRole('listitem', { name: 'Quit Slack to free 620 MB' });

      expect(
        within(tile).getByText(
          'This app, or a part of it, is open and may be using its cache. Quit it and scan again.',
        ),
      ).toBeInTheDocument();
      // The size big at the foot; the folded item's own size is hidden.
      expect(within(tile).getAllByText('620 MB', { ignore: '[hidden] *' })).not.toHaveLength(0);
    });

    it('the items fold open under the count', async () => {
      await renderTiles();

      const tile = await screen.findByRole('listitem', { name: 'Quit Slack to free 620 MB' });
      const toggle = within(tile).getByRole('button', { name: /^1 item/u });

      expect(toggle).toHaveAttribute('aria-expanded', 'false');
      expect(within(tile).queryByRole('list', { name: 'The items left out' })).toBeNull();

      fireEvent.click(toggle);

      expect(toggle).toHaveAttribute('aria-expanded', 'true');
      expect(within(tile).getByRole('list', { name: 'The items left out' })).toHaveTextContent('Slack');
    });

    it('a coverage entry is a step tile', async () => {
      await renderTiles(LIMITED_COVERAGE);

      const desktop = await screen.findByRole('listitem', { name: 'Let Fresher look in Desktop' });
      const fullDisk = screen.getByRole('listitem', { name: 'Turn on Full Disk Access' });

      // Each titled with its step, not with what the app cannot see.
      expect(within(desktop).getByText('Let Fresher look in Desktop')).toBeInTheDocument();
      expect(within(fullDisk).getByText('Turn on Full Disk Access')).toBeInTheDocument();
      expect(within(fullDisk).queryByText('Fresher cannot see every folder')).toBeNull();

      expect(within(desktop).getByRole('button', { name: 'Let Fresher look there' })).toBeInTheDocument();
      expect(within(fullDisk).getByRole('button', { name: 'Open System Settings' })).toBeInTheDocument();
      // Before the counts' tiles, in the core's order.
      expect(tiles().map((tile) => tile.getAttribute('aria-label') ?? tile.textContent)).toStrictEqual([
        'Let Fresher look in Desktop',
        'Turn on Full Disk Access',
        expect.stringContaining('Quit Slack to free 620 MB'),
      ]);
    });

    it('a coverage step is never folded and takes no place of the five', async () => {
      await renderTiles(LIMITED_COVERAGE, SUGGESTIONS_OVERVIEW, quitSteps(600, 500, 400, 300, 200, 150));

      await screen.findByRole('listitem', { name: 'Let Fresher look in Desktop' });

      expect(tiles()).toHaveLength(7);
      expect(tiles()[0]).toHaveAttribute('aria-label', 'Let Fresher look in Desktop');
      expect(foldToggle('Show 1 more · 150 MB')).toBeInTheDocument();
    });

    it('a coverage step in view leaves out that nothing is large', async () => {
      await renderTiles(LIMITED_COVERAGE, SUGGESTIONS_OVERVIEW, quitSteps(40));

      await screen.findByRole('listitem', { name: 'Let Fresher look in Desktop' });

      expect(screen.queryByText(/^Nothing here takes/u)).toBeNull();
      expect(screen.getByText('1 smaller than 100 MB is not listed.')).toBeInTheDocument();
    });

    it('shows the five largest, the rest behind the toggle that unfolds and folds them', async () => {
      await renderTiles(FULL_COVERAGE, SUGGESTIONS_OVERVIEW, quitSteps(120, 150, 600, 500, 400, 300, 200));

      const inView = [600, 500, 400, 300, 200].map(
        (megabytes) => `Quit App ${String(megabytes)} to free ${String(megabytes)} MB`,
      );

      expect(titles()).toStrictEqual(inView);

      const toggle = foldToggle('Show 2 more · 270 MB');
      expect(toggle).toHaveAttribute('aria-expanded', 'false');
      expect(controlsSomething(toggle)).toBe(true);

      fireEvent.click(toggle);

      expect(titles()).toStrictEqual([...inView, 'Quit App 150 to free 150 MB', 'Quit App 120 to free 120 MB']);
      expect(toggle).toHaveAttribute('aria-expanded', 'true');
      expect(toggle).toHaveAccessibleName('Show less');

      fireEvent.click(toggle);

      expect(titles()).toStrictEqual(inView);
    });

    it('folding the focused tile moves the focus to the toggle', async () => {
      await renderTiles(FULL_COVERAGE, SUGGESTIONS_OVERVIEW, quitSteps(600, 500, 400, 300, 200, 150));
      const toggle = foldToggle('Show 1 more · 150 MB');
      fireEvent.click(toggle);

      within(screen.getByRole('listitem', { name: 'Quit App 150 to free 150 MB' }))
        .getByRole('button', { name: /^1 item/u })
        .focus();
      fireEvent.click(toggle);

      expect(toggle).toHaveFocus();
    });
  });
});
