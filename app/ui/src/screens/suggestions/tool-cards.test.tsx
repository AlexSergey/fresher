import type { JSX } from 'react';

import { act, fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import type { Insight, Overview } from '../../ipc/bindings.generated';

import {
  type CoreAnswers,
  mockCore,
  pushEvents,
  refuse,
  sampleAgreementAnswers,
  sampleStorageAnswers,
} from '../../ipc/mock';
import { createNavigation, type Navigation } from '../../state/navigation';
import { type CoreStore, createCoreStore } from '../../state/store';
import { DEMO_INSIGHT, DEMO_INSIGHT_DICTIONARY, DEMO_INSIGHT_STOPPED } from '../../test/demo-insight';
import { BUSY, DEMO_DICTIONARY, DEMO_MODULES, DEMO_OVERVIEW, SCAN_STARTED } from '../../test/demo-scan';
import { AppProviders } from '../app-providers';
import { ToolCards } from './tool-cards';
import { useCheckInsights } from './use-check-insights';

// The cards with Check again held above them, as the screen does.
const Tools = (): JSX.Element => <ToolCards checks={useCheckInsights()} />;

type Rendered = { readonly navigation: Navigation; readonly store: CoreStore };

// The label of the one figure the tool answers when it is checked again.
const ON_DISK = { args: {}, key: 'demo.insight.figure.on-disk' };

const HINT = 'Ran a command yourself? Press Check again to see what it gave back.';

// What a holder keeps: drawn by another section, never as a tool.
const HOLDER: Insight = { ...DEMO_INSIGHT_STOPPED, identity: 'demo-holder', section: 'holder' };

const finish = (store: CoreStore, module: string, insights: readonly Insight[], scan = 1): void => {
  store.dispatch({
    insights: [...insights],
    leftOut: [],
    module,
    outcome: { kind: 'completed' },
    scan,
    type: 'module-finished',
  });
};

// The cards once the dictionary has arrived; the scan runs only when asked and the modules finish as given.
const renderCards = async (
  finished: readonly (readonly [string, readonly Insight[]])[],
  overview: Overview = DEMO_OVERVIEW,
  answers: Partial<CoreAnswers> = {},
): Promise<Rendered> => {
  const navigation = createNavigation();
  const store = createCoreStore();

  mockCore({
    ...sampleAgreementAnswers,
    getDictionary: () => ({ ...DEMO_DICTIONARY, ...DEMO_INSIGHT_DICTIONARY }),
    getModules: () => DEMO_MODULES,
    getOverview: () => overview,
    ...sampleStorageAnswers,
    ...answers,
  });
  render(
    <AppProviders navigation={navigation} store={store}>
      <Tools />
    </AppProviders>,
  );
  await vi.waitFor(() => {
    expect(store.getState().dictionary).not.toBeNull();
  });
  act(() => {
    store.dispatch(SCAN_STARTED);
    for (const [module, insights] of finished) {
      finish(store, module, insights);
    }
    store.dispatch({ kind: { kind: 'full' }, outcome: { kind: 'completed' }, scan: 1, type: 'scan-finished' });
  });
  await vi.waitFor(() => {
    expect(store.getState().overview).not.toBeNull();
  });

  return { navigation, store };
};

const titles = (): (null | string)[] =>
  screen.queryAllByRole('heading', { level: 3 }).map((heading) => heading.textContent);

// eslint-disable-next-line testing-library/no-node-access -- a description list has no role to query by
const figures = (): HTMLElement | null => screen.getAllByRole('term')[0]?.closest('dl') ?? null;

// `checkInsights` answered only when `answer` is called; every call is counted.
const heldAnswer = (): {
  readonly answer: () => void;
  readonly calls: unknown[];
  readonly check: CoreAnswers['checkInsights'];
} => {
  const calls: unknown[] = [];
  let answer = (): void => undefined;

  return {
    answer: (): void => {
      answer();
    },
    calls,
    check: (args): Promise<null> => {
      calls.push(args);

      return new Promise<null>((resolve) => {
        answer = (): void => {
          resolve(null);
        };
      });
    },
  };
};

describe('ToolCards', () => {
  describe('negative cases', () => {
    it('renders nothing before a scan', () => {
      mockCore({
        ...sampleAgreementAnswers,
        getDictionary: () => DEMO_DICTIONARY,
        getModules: () => DEMO_MODULES,
        ...sampleStorageAnswers,
      });

      render(
        <AppProviders store={createCoreStore()}>
          <Tools />
        </AppProviders>,
      );

      expect(screen.queryByRole('list')).toBeNull();
    });

    it('shows no holder insight as a tool', async () => {
      await renderCards([['demo', [DEMO_INSIGHT, HOLDER]]]);

      expect(titles()).toStrictEqual(['Example tool']);
    });

    it('renders nothing when only a holder was described', async () => {
      await renderCards([['demo', [HOLDER]]]);

      expect(screen.queryByRole('list')).toBeNull();
      expect(screen.queryByText(HINT)).toBeNull();
    });

    it('shows no command when no part has one', async () => {
      await renderCards([['demo', [DEMO_INSIGHT_STOPPED]]]);

      expect(screen.queryByRole('button', { name: 'Copy' })).toBeNull();
      expect(screen.queryByRole('code')).toBeNull();
    });

    it("leaves out a hidden module's insights", async () => {
      await renderCards([['demo', [DEMO_INSIGHT]]], {
        ...DEMO_OVERVIEW,
        hiddenModules: [{ by: 'module', module: 'demo' }],
      });

      expect(screen.queryByRole('list')).toBeNull();
    });

    it('does not ask before the press', async () => {
      const { calls, check } = heldAnswer();

      await renderCards([['demo', [DEMO_INSIGHT]]], DEMO_OVERVIEW, { checkInsights: check });

      expect(calls).toStrictEqual([]);
      expect(figures()).not.toHaveAttribute('aria-busy');
      expect(screen.queryByText(/^Asking/u)).toBeNull();
    });

    it('cannot be checked again while a scan runs', async () => {
      const { store } = await renderCards([['demo', [DEMO_INSIGHT]]]);

      act(() => {
        store.dispatch({ modules: ['demo'], scan: 2, type: 'scan-started' });
        finish(store, 'demo', [DEMO_INSIGHT], 2);
      });

      expect(screen.getByRole('button', { name: 'Check again' })).toBeDisabled();
    });

    it('cannot be checked again while a cleanup runs', async () => {
      const { store } = await renderCards([['demo', [DEMO_INSIGHT]]]);

      act(() => {
        store.dispatch({ cleanup: 1, method: 'trash', total: 1, type: 'cleanup-started' });
      });

      expect(store.getState().cleanup.kind).toBe('running');
      expect(screen.getByRole('button', { name: 'Check again' })).toBeDisabled();
    });

    it('stops asking and says why when the core refuses', async () => {
      const { store } = await renderCards([['demo', [DEMO_INSIGHT]]], DEMO_OVERVIEW, {
        checkInsights: refuse(BUSY),
      });
      const dispatch = vi.spyOn(store, 'dispatch');

      fireEvent.click(screen.getByRole('button', { name: 'Check again' }));

      await vi.waitFor(() => {
        expect(dispatch).toHaveBeenCalledWith(expect.objectContaining({ type: 'command-failed' }));
      });
      expect(figures()).not.toHaveAttribute('aria-busy');
      expect(screen.getByRole('button', { name: 'Check again' })).toBeEnabled();
    });
  });

  describe('positive cases', () => {
    it("shows the first command the core gives on the tool's parts, with Copy", async () => {
      await renderCards([['demo', [DEMO_INSIGHT]]]);

      expect(screen.getByText('demo-tool cache prune --all')).toBeVisible();
      expect(screen.queryByText('demo-tool image prune --all')).toBeNull();
      expect(screen.getAllByRole('button', { name: 'Copy' })).toHaveLength(1);
    });

    it('says once under the cards to check again after running a command', async () => {
      await renderCards([
        ['demo', [DEMO_INSIGHT]],
        ['other', [DEMO_INSIGHT_STOPPED]],
      ]);

      expect(screen.getAllByText(HINT)).toHaveLength(1);
    });

    it('shows one card per tool in module order', async () => {
      await renderCards([
        ['demo', [DEMO_INSIGHT]],
        ['other', [DEMO_INSIGHT_STOPPED]],
      ]);

      expect(titles()).toStrictEqual(['Example tool', 'Example tool (stopped)']);
    });

    it('asks once on press and dims until the answer', async () => {
      const { answer, calls, check } = heldAnswer();
      await renderCards([['demo', [DEMO_INSIGHT, DEMO_INSIGHT_STOPPED]]], DEMO_OVERVIEW, { checkInsights: check });
      const [first, second] = screen.getAllByRole('button', { name: 'Check again' });

      fireEvent.click(first as HTMLElement);
      fireEvent.click(second as HTMLElement);

      await vi.waitFor(() => {
        expect(calls).toStrictEqual([{ module: 'demo' }]);
      });
      expect(figures()).toHaveAttribute('aria-busy', 'true');
      expect(screen.getByText('Asking Example tool…')).toBeVisible();
      expect(screen.getByText('Asking Example tool (stopped)…')).toBeVisible();
      expect(first).toBeDisabled();

      act(() => {
        answer();
      });

      await vi.waitFor(() => {
        expect(figures()).not.toHaveAttribute('aria-busy');
      });
      expect(screen.queryByText('Asking Example tool…')).toBeNull();
      expect(calls).toHaveLength(1);
    });

    it('shows the new figures after insights changed', async () => {
      await renderCards([['demo', [DEMO_INSIGHT]]], DEMO_OVERVIEW, { checkInsights: () => null });

      fireEvent.click(screen.getByRole('button', { name: 'Check again' }));
      act(() => {
        pushEvents({
          insights: [{ ...DEMO_INSIGHT, figures: [{ label: ON_DISK, size: 1_000_000_000 }] }],
          module: 'demo',
          scan: 1,
          type: 'insights-changed',
        });
      });

      await vi.waitFor(() => {
        expect(screen.getAllByRole('term').map((term) => term.textContent)).toStrictEqual(['Takes on the disk']);
      });
      expect(screen.getByRole('definition')).toHaveTextContent('1 GB');
      await vi.waitFor(() => {
        expect(figures()).not.toHaveAttribute('aria-busy');
      });
    });

    it("Details opens the insight's screen", async () => {
      const { navigation } = await renderCards([['demo', [DEMO_INSIGHT]]]);

      fireEvent.click(screen.getByRole('button', { name: 'Details' }));

      expect(navigation.getScreen()).toStrictEqual({ identity: 'demo-tool', kind: 'insight', module: 'demo' });
    });
  });
});
