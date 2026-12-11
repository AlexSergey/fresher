import { fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

import type { Refusal } from '../../ipc/bindings.generated';

import { mockCore, refuse, sampleStorageAnswers } from '../../ipc/mock';
import { createNavigation } from '../../state/navigation';
import { type CoreStore, createCoreStore } from '../../state/store';
import { DEMO_DICTIONARY, IDLE } from '../../test/demo-scan';
import { AppProviders } from '../app-providers';
import { OwnDataGroup } from './own-data-group';

const DICTIONARY = { ...DEMO_DICTIONARY, 'core.error.busy': 'Fresher is busy. Try again in a moment.' };

const BUSY = {
  error: { code: 'busy', running: 'scan' },
  text: { args: {}, key: 'core.error.busy' },
} as unknown as Refusal;

const BEFORE = { budget: 50_000_000, total: 2_000_000 };

const renderGroup = async (
  answers: Parameters<typeof mockCore>[0],
  options: { readonly readOnly?: boolean } = {},
): Promise<CoreStore> => {
  mockCore({ ...sampleStorageAnswers, getDictionary: () => DICTIONARY, getOwnData: () => BEFORE, ...answers });
  const store = createCoreStore();

  render(
    <AppProviders navigation={createNavigation()} store={store}>
      <OwnDataGroup headingId="own" readOnly={options.readOnly ?? false} />
    </AppProviders>,
  );
  await vi.waitFor(() => {
    expect(store.getState().dictionary).not.toBeNull();
  });
  await screen.findByText(/take 2 MB of the 50 MB/u);

  return store;
};

const clearButton = (): HTMLElement => screen.getByRole('button', { name: 'Clear' });

describe('OwnDataGroup, Clear the scan cache', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  describe('negative cases', () => {
    it('is disabled while a scan runs', async () => {
      const view = await renderGroup({});

      view.dispatch({ overview: { ...IDLE, status: { scan: 1, state: 'scanning' } }, type: 'overview-loaded' });

      await vi.waitFor(() => {
        expect(clearButton()).toBeDisabled();
      });
    });

    it('is disabled while a cleanup runs', async () => {
      const view = await renderGroup({});

      view.dispatch({ overview: { ...IDLE, status: { cleanup: 3, state: 'cleaning' } }, type: 'overview-loaded' });

      await vi.waitFor(() => {
        expect(clearButton()).toBeDisabled();
      });
    });

    it('no longer says the cache is empty once a scan starts after the clear', async () => {
      const view = await renderGroup({ clearScanCache: () => ({ budget: 50_000_000, total: 1_000_000 }) });
      fireEvent.click(clearButton());
      await screen.findByText('The scan cache is empty.');

      view.dispatch({ overview: { ...IDLE, status: { scan: 2, state: 'scanning' } }, type: 'overview-loaded' });

      await vi.waitFor(() => {
        expect(screen.queryByText('The scan cache is empty.')).not.toBeInTheDocument();
      });
    });

    it('a refused call reports the failure and keeps the size', async () => {
      const view = await renderGroup({ clearScanCache: refuse(BUSY) });

      fireEvent.click(clearButton());

      await vi.waitFor(() => {
        expect(view.getState().failure).toStrictEqual({ kind: 'refused', refusal: BUSY });
      });
      expect(screen.getByText(/take 2 MB of the 50 MB/u)).toBeInTheDocument();
      expect(screen.queryByText('The scan cache is empty.')).toBeNull();
      expect(clearButton()).toBeEnabled();
    });
  });

  describe('positive cases', () => {
    it('is not disabled by read-only settings', async () => {
      await renderGroup({}, { readOnly: true });

      expect(clearButton()).toBeEnabled();
    });

    it('Clear calls the core, shows its size and says the cache is empty', async () => {
      const clearScanCache = vi.fn(() => ({ budget: 50_000_000, total: 1_000_000 }));
      await renderGroup({ clearScanCache });

      fireEvent.click(clearButton());

      expect(await screen.findByText('The scan cache is empty.')).toBeInTheDocument();
      expect(clearScanCache).toHaveBeenCalledOnce();
      expect(screen.getByText(/take 1 MB of the 50 MB/u)).toBeInTheDocument();
    });
  });
});
