import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import type { PreviousExit } from '../ipc/bindings.generated';

import { mockCore } from '../ipc/mock';
import { createCoreStore } from '../state/store';
import { DEMO_DICTIONARY } from '../test/demo-scan';
import { AppProviders } from './app-providers';
import { UnexpectedExitNotice } from './unexpected-exit-notice';

const TITLE = 'Fresher quit unexpectedly last time.';

const core = (exit: PreviousExit, extra: Record<string, () => unknown> = {}): ReturnType<typeof vi.fn> => {
  const ask = vi.fn(() => exit);

  mockCore({
    getDictionary: () => DEMO_DICTIONARY,
    getPreviousExit: ask,
    prepareReport: () => ({ fileName: 'fresher-report.txt', id: 1, text: '# Fresher report' }),
    ...extra,
  });

  return ask;
};

const show = async (): Promise<void> => {
  const store = createCoreStore();

  render(
    <AppProviders store={store}>
      <UnexpectedExitNotice />
    </AppProviders>,
  );
  await vi.waitFor(() => {
    expect(store.getState().dictionary).not.toBeNull();
  });
};

describe('UnexpectedExitNotice', () => {
  describe('negative cases', () => {
    it.each<PreviousExit>([{ kind: 'first' }, { kind: 'clean' }])('shows nothing for %j', async (exit) => {
      const ask = core(exit);
      await show();

      await vi.waitFor(() => {
        expect(ask).toHaveBeenCalledTimes(1);
      });
      expect(screen.queryByText(TITLE)).toBeNull();
    });

    it('shows nothing when the core cannot answer', async () => {
      mockCore({ getDictionary: () => DEMO_DICTIONARY });
      await show();

      expect(screen.queryByText(TITLE)).toBeNull();
    });
  });

  describe('positive cases', () => {
    it('shows the sentence after an unexpected exit, asked once', async () => {
      const ask = core({ kind: 'unexpected', recordedLog: false });
      await show();

      expect(await screen.findByText(TITLE)).toBeInTheDocument();
      expect(screen.getByText('If something went wrong, you can save a report and send it to us.')).toBeInTheDocument();
      expect(ask).toHaveBeenCalledTimes(1);
    });

    it('opens the report dialog from Save a report', async () => {
      core({ kind: 'unexpected', recordedLog: true });
      await show();

      fireEvent.click(await screen.findByRole('button', { name: 'Save a report…' }));

      expect(await screen.findByRole('dialog', { name: 'Your report' })).toBeInTheDocument();
    });

    it('hides for good when dismissed', async () => {
      core({ kind: 'unexpected', recordedLog: false });
      await show();

      fireEvent.click(await screen.findByRole('button', { name: 'Dismiss' }));

      expect(screen.queryByText(TITLE)).toBeNull();
    });
  });
});
