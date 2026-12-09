import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import type { FindingsQuery } from '../../ipc/bindings.generated';

import { mockCore, sampleAgreementAnswers, sampleStorageAnswers } from '../../ipc/mock';
import { createNavigation } from '../../state/navigation';
import { isNothingSelected } from '../../state/selection';
import { summarizeBrought } from '../../state/selection-summary';
import { type CoreStore, createCoreStore } from '../../state/store';
import { FINDING_DICTIONARY } from '../../test/finding-fixtures';
import { pageOf } from '../../test/page-of';
import {
  HELD_FINDING,
  SUGGESTIONS_DICTIONARY,
  SUGGESTIONS_FINDINGS,
  SUGGESTIONS_MODULES,
  SUGGESTIONS_OVERVIEW,
  SUGGESTIONS_SCAN,
} from '../../test/suggestions-scan';
import { AppProviders } from '../app-providers';
import { HeldRows } from './held-rows';

// The section's card once the Suggestions scan has finished and the core has listed its held-back findings.
const scanned = async (revealFinding: (args: unknown) => null = () => null): Promise<CoreStore> => {
  mockCore({
    ...sampleAgreementAnswers,
    ...sampleStorageAnswers,
    getDictionary: () => ({ ...FINDING_DICTIONARY, ...SUGGESTIONS_DICTIONARY }),
    getFindings: (args) => pageOf(SUGGESTIONS_FINDINGS, (args as { readonly query: FindingsQuery }).query),
    getModules: () => SUGGESTIONS_MODULES,
    getOverview: () => SUGGESTIONS_OVERVIEW,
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
    for (const event of SUGGESTIONS_SCAN) {
      store.dispatch(event);
    }
  });

  return store;
};

// The left-out lines' list: the `Recent` counts.
const LEFT_OUT = 'Left out of this list';

const heldRow = async (): Promise<HTMLElement> => screen.findByRole('listitem', { name: 'held-build-cache' });

describe('HeldRows', () => {
  describe('negative cases', () => {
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
  });

  describe('positive cases', () => {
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
      await scanned(reveal);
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
