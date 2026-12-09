import { act, render, screen, within } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import type { Event, Insight } from '../../ipc/bindings.generated';

import { mockCore, sampleAgreementAnswers, sampleStorageAnswers } from '../../ipc/mock';
import { createCoreStore } from '../../state/store';
import {
  PHOTOS_INSIGHT,
  SUGGESTIONS_DICTIONARY,
  SUGGESTIONS_MODULES,
  SUGGESTIONS_OVERVIEW,
  SUGGESTIONS_SCAN,
} from '../../test/suggestions-scan';
import { AppProviders } from '../app-providers';
import { HolderTiles } from './holder-tiles';

// The suggestions scan with the user-data module's insights replaced by `insights`.
const scanWith = (insights: readonly Insight[]): readonly Event[] =>
  SUGGESTIONS_SCAN.map((event) =>
    event.type === 'module-finished' && event.module === 'user-data' ? { ...event, insights: [...insights] } : event,
  );

// The tiles once the dictionary has arrived and the scan's events were streamed.
const renderTiles = async (events: readonly Event[] = SUGGESTIONS_SCAN): Promise<void> => {
  const store = createCoreStore();

  mockCore({
    ...sampleAgreementAnswers,
    getDictionary: () => SUGGESTIONS_DICTIONARY,
    getModules: () => SUGGESTIONS_MODULES,
    getOverview: () => SUGGESTIONS_OVERVIEW,
    ...sampleStorageAnswers,
  });
  render(
    <AppProviders store={store}>
      <HolderTiles />
    </AppProviders>,
  );
  await vi.waitFor(() => {
    expect(store.getState().dictionary).not.toBeNull();
  });
  act(() => {
    for (const event of events) {
      store.dispatch(event);
    }
  });
};

const tiles = (): readonly HTMLElement[] => screen.queryAllByRole('listitem');

describe('HolderTiles', () => {
  describe('negative cases', () => {
    it('does not draw a holder without a place', async () => {
      const { place, ...placeless } = PHOTOS_INSIGHT;
      expect(place).toBeDefined();
      await renderTiles(scanWith([placeless]));

      expect(screen.queryByRole('listitem', { name: 'Photos library' })).toBeNull();
      expect(tiles()).toHaveLength(1);
    });

    it('has nothing to tick and no button', async () => {
      await renderTiles();

      expect(tiles()).toHaveLength(2);
      expect(screen.queryByRole('checkbox')).toBeNull();
      expect(screen.queryByRole('button')).toBeNull();
    });

    it("draws no tool: what a tool keeps is another section's", async () => {
      await renderTiles(scanWith([{ ...PHOTOS_INSIGHT, section: 'tool' }]));

      expect(screen.queryByRole('listitem', { name: 'Photos library' })).toBeNull();
    });
  });

  describe('positive cases', () => {
    it('says where a holder is freed, under its title, summary and size', async () => {
      await renderTiles();

      const photos = screen.getByRole('listitem', { name: 'Photos library' });
      expect(photos).toHaveTextContent('Your photos and videos.');
      expect(photos).toHaveTextContent('42 GB');
      expect(photos).toHaveTextContent('Where: Photos › Settings › iCloud › Optimize Mac Storage');
    });

    it("shows the system's holders with the modules', after them", async () => {
      await renderTiles();

      expect(tiles().map((tile) => within(tile).getByRole('heading', { level: 3 }).textContent)).toStrictEqual([
        'Photos library',
        'Swap in use',
      ]);
      const swap = screen.getByRole('listitem', { name: 'Swap in use' });
      expect(swap).toHaveTextContent('4 GB');
      expect(swap).toHaveTextContent('Where: Restart your Mac');
    });
  });
});
