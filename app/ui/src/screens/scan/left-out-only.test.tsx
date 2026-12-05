import { act, fireEvent, render, screen, within } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import type { Finding, FindingsQuery, LeftOutCount, Overview } from '../../ipc/bindings.generated';

import { mockCore, sampleAgreementAnswers, sampleStorageAnswers } from '../../ipc/mock';
import { createNavigation, type Navigation } from '../../state/navigation';
import { type CoreStore, createCoreStore } from '../../state/store';
import {
  DEMO_DICTIONARY,
  DEMO_FINDINGS,
  DEMO_LEFT_OUT,
  DEMO_MODULES,
  DEMO_OVERVIEW,
  SCAN_STARTED,
} from '../../test/demo-scan';
import { keptCount } from '../../test/left-out';
import { pageOf } from '../../test/page-of';
import { AppProviders } from '../app-providers';
import { LeftOutOnly } from './left-out-only';

const DOWNLOADS_LEFT_OUT: LeftOutCount = { ...DEMO_LEFT_OUT, category: 'demo.downloads' };

// The same downloads kept for good: a quiet line of their own.
const DOWNLOADS_KEPT: LeftOutCount = keptCount('demo.downloads', 'demo.left-out.open', 1, DEMO_LEFT_OUT.sizes);

// The same downloads left out by the module because they belong to another user.
const DOWNLOADS_ADMIN: LeftOutCount = { ...DOWNLOADS_LEFT_OUT, kind: 'needs-administrator' };

// The editor cache, a finding the app cannot remove: it needs an administrator.
const ADMIN_CACHE: Finding = { ...(DEMO_FINDINGS[0] as Finding), removability: 'needs-administrator' };

// The demo scan with only the caches counted: the downloads were all left out.
const CACHES_ONLY: Overview = { ...DEMO_OVERVIEW, totals: DEMO_OVERVIEW.totals.slice(0, 1) };

type Rendered = { readonly navigation: Navigation; readonly store: CoreStore };

// The section, once the dictionary has arrived and the demo scan finished leaving `leftOut` out.
const renderSection = async (
  leftOut: readonly LeftOutCount[],
  overview: Overview = CACHES_ONLY,
  answers: { readonly findings?: readonly Finding[]; readonly revealFinding?: (args: unknown) => null } = {},
): Promise<Rendered> => {
  const navigation = createNavigation();
  const store = createCoreStore();
  const section = (): React.JSX.Element => (
    <AppProviders navigation={navigation} store={store}>
      <LeftOutOnly />
    </AppProviders>
  );

  mockCore({
    ...sampleAgreementAnswers,
    getDictionary: () => DEMO_DICTIONARY,
    getFindings: (args) => pageOf(answers.findings ?? [], (args as { readonly query: FindingsQuery }).query),
    getModules: () => DEMO_MODULES,
    getOverview: () => overview,
    ...(answers.revealFinding === undefined ? {} : { revealFinding: answers.revealFinding }),
    ...sampleStorageAnswers,
  });
  const { rerender } = render(section());
  await vi.waitFor(() => {
    expect(store.getState().dictionary).not.toBeNull();
  });
  act(() => {
    store.dispatch(SCAN_STARTED);
    store.dispatch({
      insights: [],
      leftOut: [...leftOut],
      module: 'demo',
      outcome: { kind: 'completed' },
      scan: 1,
      type: 'module-finished',
    });
    store.dispatch({ kind: { kind: 'full' }, outcome: { kind: 'completed' }, scan: 1, type: 'scan-finished' });
    store.dispatch({ overview, type: 'overview-loaded' });
  });
  rerender(section());

  return { navigation, store };
};

const section = (): HTMLElement | null => screen.queryByRole('region', { name: 'Found, but left out' });

const block = (): HTMLElement | null => screen.queryByRole('region', { name: 'Fresher cannot remove these' });

// The overview of a scan with the editor cache the app cannot remove.
const WITH_ADMIN: Overview = {
  ...CACHES_ONLY,
  unremovable: [{ count: 1, removability: 'needs-administrator', sizes: ADMIN_CACHE.sizes }],
};

describe('LeftOutOnly', () => {
  describe('negative cases', () => {
    it('shows nothing before a scan', () => {
      mockCore({
        ...sampleAgreementAnswers,
        getDictionary: () => DEMO_DICTIONARY,
        getModules: () => DEMO_MODULES,
        ...sampleStorageAnswers,
      });

      render(
        <AppProviders store={createCoreStore()}>
          <LeftOutOnly />
        </AppProviders>,
      );

      expect(section()).toBeNull();
    });

    it('shows nothing when nothing was left out', async () => {
      await renderSection([]);

      expect(section()).toBeNull();
    });

    it("shows nothing for a hidden module's left-outs", async () => {
      await renderSection([DOWNLOADS_LEFT_OUT], {
        ...CACHES_ONLY,
        hiddenModules: [{ by: 'module', module: 'demo' }],
        totals: [],
      });

      expect(section()).toBeNull();
    });
    it('shows no block of what the app cannot remove when nothing needs an administrator', async () => {
      await renderSection([DOWNLOADS_LEFT_OUT]);

      expect(block()).toBeNull();
    });

    it("lists a module's line that needs an administrator in the block, not in its category's tile", async () => {
      await renderSection([DOWNLOADS_ADMIN]);

      expect(block()).toHaveTextContent('1 item (157.3 MB):');
      expect(screen.queryByRole('listitem', { name: 'Example downloads' })).toBeNull();
    });

    it('shows no item held back before its toggle is pressed', async () => {
      await renderSection([DOWNLOADS_LEFT_OUT]);

      const toggle = within(section() as HTMLElement).getByRole('button', { name: /^1 item left out/u });
      expect(toggle).toHaveAttribute('aria-expanded', 'false');
      expect(within(section() as HTMLElement).queryByRole('list', { name: 'The items left out' })).toBeNull();
    });

    it('shows no left-out section while a scan runs', async () => {
      const { store } = await renderSection([DOWNLOADS_LEFT_OUT]);

      act(() => {
        store.dispatch({ modules: ['demo'], scan: 2, type: 'scan-started' });
        store.dispatch({
          insights: [],
          leftOut: [DOWNLOADS_LEFT_OUT],
          module: 'demo',
          outcome: { kind: 'completed' },
          scan: 2,
          type: 'module-finished',
        });
      });

      expect(store.getState().modules).toHaveLength(1);
      expect(section()).toBeNull();
    });
  });

  describe('positive cases', () => {
    it("lists first, in its own tile, what needs an administrator: the findings and the modules' items summed", async () => {
      await renderSection([DOWNLOADS_ADMIN, DOWNLOADS_LEFT_OUT], WITH_ADMIN, { findings: [ADMIN_CACHE] });

      // eslint-disable-next-line testing-library/no-node-access -- the block's place in the section is the point
      expect(section()?.querySelector('section')).toBe(block());
      const line = within(block() as HTMLElement).getByRole('button', { name: /^2 items/u });
      expect(line).toHaveTextContent('never asks for an administrator');
      fireEvent.click(line);
      const items = within(block() as HTMLElement).getByRole('list', { name: 'The items Fresher cannot remove' });
      await within(items).findByText('Example: editor-cache');
      expect(within(items).getByText('Example: com.example.notes')).toBeVisible();
    });

    it('Show in Finder of an item the app cannot remove asks the core by its id', async () => {
      const revealed: unknown[] = [];
      await renderSection([], WITH_ADMIN, {
        findings: [ADMIN_CACHE],
        revealFinding: (args) => {
          revealed.push(args);

          return null;
        },
      });

      fireEvent.click(within(block() as HTMLElement).getByRole('button', { name: /^1 item/u }));
      fireEvent.click(await within(block() as HTMLElement).findByRole('button', { name: 'Show in Finder' }));

      await vi.waitFor(() => {
        expect(revealed).toStrictEqual([{ finding: ADMIN_CACHE.id }]);
      });
    });

    it('lists every category with left-outs, a category with a card too, with its left-out lines', async () => {
      await renderSection([DEMO_LEFT_OUT, DOWNLOADS_LEFT_OUT]);

      const rows = within(section() as HTMLElement).getAllByRole('listitem', { name: /^Example/u });
      expect(rows).toHaveLength(2);
      expect(rows[0]).toHaveTextContent('1 item left out (157.3 MB): The app that made it is open.');
      expect(rows[1]).toHaveAccessibleName('Example downloads');
      expect(rows[1]).toHaveTextContent('1 item left out (157.3 MB): The app that made it is open.');
      expect(
        screen.getByText('· The scan found these, but Fresher does not offer them. Each line says why.'),
      ).toBeVisible();
    });

    it('lists what is kept for good as a quiet line of its category', async () => {
      await renderSection([DOWNLOADS_KEPT]);

      const row = within(section() as HTMLElement).getByRole('listitem', { name: 'Example downloads' });
      expect(row).toHaveTextContent(/kept/u);
    });

    it('lists each item held back for now by its name, its path and its size', async () => {
      await renderSection([DOWNLOADS_LEFT_OUT]);
      fireEvent.click(within(section() as HTMLElement).getByRole('button', { name: /^1 item left out/u }));

      const items = within(section() as HTMLElement).getByRole('list', { name: 'The items left out' });
      const item = within(items).getByRole('listitem');
      expect(item).toHaveTextContent('Example: com.example.notes');
      expect(item).toHaveTextContent('/demo/Library/Caches/com.example.notes');
      expect(item).toHaveTextContent('157.3 MB');
    });

    it("Details opens the category's details", async () => {
      const { navigation } = await renderSection([DOWNLOADS_LEFT_OUT]);

      fireEvent.click(within(section() as HTMLElement).getByRole('button', { name: 'Details' }));

      expect(navigation.getScreen()).toStrictEqual({ category: 'demo.downloads', kind: 'category' });
    });
  });
});
