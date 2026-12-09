import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import type { Coverage, Event, Overview } from '../../ipc/bindings.generated';

import { setCoreDictionary } from '../../i18n';
import { mockCore, sampleAgreementAnswers, sampleStorageAnswers } from '../../ipc/mock';
import { createNavigation } from '../../state/navigation';
import { createCoreStore } from '../../state/store';
import { ACCESS_DICTIONARY, allFiles, FULL_COVERAGE, LIMITED_COVERAGE } from '../../test/demo-scan';
import {
  STEP_COUNT,
  SUGGESTIONS_DICTIONARY,
  SUGGESTIONS_MODULES,
  SUGGESTIONS_OVERVIEW,
  SUGGESTIONS_SCAN,
} from '../../test/suggestions-scan';
import { AppProviders } from '../app-providers';
import { StepTile, StepTiles } from './step-tiles';

// The scan's events with `coverage` as the scan's coverage.
const scanWith = (coverage: Coverage): readonly Event[] =>
  SUGGESTIONS_SCAN.map((event) => (event.type === 'scan-coverage' ? { ...event, coverage } : event));

// The tiles once the core has answered and the Suggestions scan has finished with `coverage`.
const renderTiles = async (
  coverage: Coverage = FULL_COVERAGE,
  overview: Overview = SUGGESTIONS_OVERVIEW,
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
    for (const event of scanWith(coverage)) {
      store.dispatch(event);
    }
    store.dispatch({ overview, type: 'overview-loaded' });
  });
};

const tiles = (): HTMLElement[] =>
  screen
    .queryAllByRole('listitem')
    .filter((item) => item.hasAttribute('aria-label') || item.hasAttribute('aria-labelledby'));

describe('StepTiles', () => {
  describe('negative cases', () => {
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
      // After the counts' tiles, in the core's order.
      expect(tiles().map((tile) => tile.getAttribute('aria-label') ?? tile.textContent)).toStrictEqual([
        expect.stringContaining('Quit Slack to free 620 MB'),
        'Let Fresher look in Desktop',
        'Turn on Full Disk Access',
      ]);
    });
  });
});
