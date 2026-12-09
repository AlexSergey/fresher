import { render, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { App } from './app';
import { mockCore, sampleStorageAnswers } from './ipc/mock';
import { createCoreStore } from './state/store';
import { DEMO_DICTIONARY, DEMO_MODULES, GRANTED, IDLE } from './test/demo-scan';

describe('App', () => {
  describe('negative cases', () => {
    it('shows no screen before the core has sent its texts', async () => {
      mockCore({
        getDictionary: () => new Promise(() => undefined),
        getModules: () => DEMO_MODULES,
        getOverview: () => IDLE,
      });

      render(<App store={createCoreStore()} />);

      expect(await screen.findByRole('navigation', { name: 'Screens' })).toBeInTheDocument();
      expect(screen.queryByRole('heading', { level: 1 })).toBeNull();
    });

    it('starts no scan when it opens: Scan waits for the press and no result shows', async () => {
      let started = 0;
      mockCore({
        getAccessStatus: () => GRANTED,
        getDictionary: () => DEMO_DICTIONARY,
        getModules: () => DEMO_MODULES,
        getOverview: () => IDLE,
        startScan: () => {
          started += 1;

          return 1;
        },
        ...sampleStorageAnswers,
      });

      render(<App store={createCoreStore()} />);

      const disk = await screen.findByRole('region', { name: 'Your disk' });
      expect(within(disk).getByRole('button', { name: 'Scan' })).toBeInTheDocument();
      expect(screen.queryByRole('button', { name: 'Scan again' })).toBeNull();
      expect(started).toBe(0);
    });
  });

  describe('positive cases', () => {
    it('opens on Clean up in the frame', async () => {
      mockCore({
        getAccessStatus: () => GRANTED,
        getDictionary: () => DEMO_DICTIONARY,
        getModules: () => DEMO_MODULES,
        getOverview: () => IDLE,
        ...sampleStorageAnswers,
      });

      render(<App store={createCoreStore()} />);

      expect(await screen.findByRole('heading', { level: 1, name: 'Clean up' })).toBeInTheDocument();
      expect(screen.getByRole('button', { current: 'page', name: 'Clean up' })).toHaveAttribute('aria-current', 'page');
    });
  });
});
