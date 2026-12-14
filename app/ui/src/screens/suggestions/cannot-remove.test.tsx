import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import type { Event, FindingsQuery, Overview } from '../../ipc/bindings.generated';

import { mockCore, sampleAgreementAnswers, sampleStorageAnswers } from '../../ipc/mock';
import { createNavigation } from '../../state/navigation';
import { createCoreStore } from '../../state/store';
import { FINDING_DICTIONARY } from '../../test/finding-fixtures';
import { pageOf } from '../../test/page-of';
import {
  LOCKED_FINDING,
  SUGGESTIONS_DICTIONARY,
  SUGGESTIONS_FINDINGS,
  SUGGESTIONS_MODULES,
  SUGGESTIONS_OVERVIEW,
  SUGGESTIONS_SCAN,
} from '../../test/suggestions-scan';
import { AppProviders } from '../app-providers';
import { CannotRemove } from './cannot-remove';

type Answers = {
  readonly events?: readonly Event[];
  readonly overview?: Overview;
  readonly revealFinding?: (args: unknown) => null;
};

// The card once the Suggestions scan has finished and the core has listed the findings it cannot remove.
const scanned = async ({
  events = SUGGESTIONS_SCAN,
  overview = SUGGESTIONS_OVERVIEW,
  revealFinding = (): null => null,
}: Answers = {}): Promise<void> => {
  mockCore({
    ...sampleAgreementAnswers,
    ...sampleStorageAnswers,
    getDictionary: () => ({ ...FINDING_DICTIONARY, ...SUGGESTIONS_DICTIONARY }),
    getFindings: (args) => pageOf(SUGGESTIONS_FINDINGS, (args as { readonly query: FindingsQuery }).query),
    getModules: () => SUGGESTIONS_MODULES,
    getOverview: () => overview,
    revealFinding,
  });
  const store = createCoreStore();

  render(
    <AppProviders navigation={createNavigation()} store={store}>
      <CannotRemove />
    </AppProviders>,
  );
  await waitFor(() => {
    expect(store.getState().dictionary).not.toBeNull();
    expect(store.getState().overview).not.toBeNull();
  });
  act(() => {
    for (const event of events) {
      store.dispatch(event);
    }
    // The core's counts once the scan is over: its start forgot the last ones.
    store.dispatch({ overview, type: 'overview-loaded' });
  });
};

// The scan without the modules' left-out counts: only the core's findings remain.
const WITHOUT_LEFT_OUT: readonly Event[] = SUGGESTIONS_SCAN.map((event) =>
  event.type === 'module-finished' ? { ...event, leftOut: [] } : event,
);

const row = (name: RegExp): HTMLElement => screen.getByRole('button', { name });

describe('CannotRemove', () => {
  describe('negative cases', () => {
    it('shows nothing when nothing needs an administrator or is locked', async () => {
      await scanned({ events: WITHOUT_LEFT_OUT, overview: { ...SUGGESTIONS_OVERVIEW, unremovable: [] } });

      expect(screen.queryByRole('list')).toBeNull();
    });

    it('has nothing to tick, and its items stay folded until a row is pressed', async () => {
      await scanned();

      expect(screen.queryByRole('checkbox')).toBeNull();
      expect(row(/^Needs an administrator/u)).toHaveAttribute('aria-expanded', 'false');
      expect(screen.queryByRole('list', { name: 'The items Fresher cannot remove' })).toBeNull();
    });

    it("lists no row for a hidden module's left-out items", async () => {
      await scanned({ overview: { ...SUGGESTIONS_OVERVIEW, hiddenModules: [{ by: 'module', module: 'temp' }] } });

      expect(row(/^Locked/u)).toBeInTheDocument();
      expect(screen.queryByRole('button', { name: /^Needs an administrator/u })).toBeNull();
    });

    it('draws no reason whose items take nothing, as the core counts none', async () => {
      const nothing = { allocated: 0, completeness: 'complete', logical: 0, reclaimable: 0 } as const;
      await scanned({
        overview: {
          ...SUGGESTIONS_OVERVIEW,
          unremovable: [{ count: 1, removability: 'locked', sizes: nothing }],
        },
      });

      expect(row(/^Needs an administrator/u)).toBeInTheDocument();
      expect(screen.queryByRole('button', { name: /^Locked/u })).toBeNull();
    });
  });

  describe('positive cases', () => {
    it('draws a reason whose size is not known in full, though it is zero so far', async () => {
      const unread = { allocated: 0, completeness: 'partial', logical: 0, reclaimable: 0 } as const;
      await scanned({
        overview: { ...SUGGESTIONS_OVERVIEW, unremovable: [{ count: 1, removability: 'locked', sizes: unread }] },
      });

      expect(row(/^Locked/u)).toBeInTheDocument();
    });

    it('shows a row per reason: its name, what to do, its size and how many items', async () => {
      await scanned();

      const admin = row(/^Needs an administrator/u);
      expect(admin).toHaveTextContent('never asks for an administrator');
      expect(admin).toHaveTextContent('35 MB');
      expect(admin).toHaveTextContent('3 items');
      const locked = row(/^Locked/u);
      expect(locked).toHaveTextContent('untick Locked');
      expect(locked).toHaveTextContent('120 MB');
      expect(locked).toHaveTextContent('1 item');
    });

    it('Show in Finder of an item the app cannot remove asks the core by its id', async () => {
      const revealed: unknown[] = [];
      await scanned({
        revealFinding: (args) => {
          revealed.push(args);

          return null;
        },
      });

      fireEvent.click(row(/^Locked/u));
      const items = screen.getByRole('list', { name: 'The items Fresher cannot remove' });
      await within(items).findByText('locked-export');
      fireEvent.click(within(items).getByRole('button', { name: 'Show in Finder' }));

      await waitFor(() => {
        expect(revealed).toStrictEqual([{ finding: LOCKED_FINDING.id }]);
      });
    });
  });
});
