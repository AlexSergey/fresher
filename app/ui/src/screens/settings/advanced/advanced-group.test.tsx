import { fireEvent, render, screen, within } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import type { Diagnostics, RecentProblem } from '../../../ipc/bindings.generated';
import type { CoreAnswers } from '../../../ipc/mock';

import { mockCore, refuse, sampleAgreementAnswers, sampleStorageAnswers } from '../../../ipc/mock';
import { createNavigation } from '../../../state/navigation';
import { createCoreStore } from '../../../state/store';
import { ACCESS_DICTIONARY, DEMO_DICTIONARY, DEMO_MODULES, IDLE } from '../../../test/demo-scan';
import { BEFORE_A_SCAN, SCANNED, WITH_PROBLEMS } from '../../../test/diagnostics';
import { AppProviders } from '../../app-providers';
import { SettingsScreen } from '../settings-screen';

const DICTIONARY = {
  ...DEMO_DICTIONARY,
  ...ACCESS_DICTIONARY,
  'core.access.state.granted': 'Allowed',
  'core.access.state.not-asked': 'Not asked yet',
  'core.error.storage': 'Your settings could not be saved.',
  'core.problem.module-failed': 'The Demo module could not finish.',
  'core.problem.scan-stopped': 'A scan stopped before it finished.',
};

const core = (diagnostics: () => Diagnostics | Promise<Diagnostics>, answers: Partial<CoreAnswers> = {}): void => {
  mockCore({
    ...sampleAgreementAnswers,
    ...sampleStorageAnswers,
    appInfo: () => ({
      build: { kind: 'release' },
      flags: { high: 'offered', largest: 'shown' },
      home: '/Users/someone',
      now: 1_735_689_600,
      version: '1.2.3',
    }),
    getDiagnostics: diagnostics,
    getDictionary: () => DICTIONARY,
    getModules: () => DEMO_MODULES,
    getOverview: () => IDLE,
    getSettings: () => ({ file: 'loaded', problems: [], settings: [], values: {} }),
    ...answers,
  });
};

const renderPage = async (): Promise<ReturnType<typeof createNavigation>> => {
  const navigation = createNavigation();
  const store = createCoreStore();

  navigation.navigate({ kind: 'settings', page: { kind: 'advanced' } });
  render(
    <AppProviders navigation={navigation} store={store}>
      <SettingsScreen />
    </AppProviders>,
  );
  await vi.waitFor(() => {
    expect(store.getState().dictionary).not.toBeNull();
  });

  return navigation;
};

const group = (name: string): Promise<HTMLElement> => screen.findByRole('region', { name });

describe('the Advanced page', () => {
  describe('negative cases', () => {
    it('says there is no scan yet and draws no tiles before one', async () => {
      core(() => BEFORE_A_SCAN);
      await renderPage();

      const last = await group('The last scan');

      expect(within(last).getByText('No scan yet in this session.')).toBeInTheDocument();
      expect(within(last).queryByRole('list')).toBeNull();
    });

    it('says there are no problems when none happened', async () => {
      core(() => BEFORE_A_SCAN);
      await renderPage();

      const problems = await group('Recent problems');

      expect(within(problems).getByText('No problems in this session.')).toBeInTheDocument();
      expect(within(problems).queryByText(/not shown/u)).toBeNull();
    });

    it('shows the error state, not a blank page, when the core refuses', async () => {
      core(refuse({ error: { code: 'internal' }, text: { args: {}, key: 'core.error.storage' } }));
      await renderPage();

      expect(await screen.findByText('This page could not be read')).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'Try again' })).toBeInTheDocument();
    });

    it('disables the switch while its call runs', async () => {
      let finish: () => void = () => undefined;
      core(() => BEFORE_A_SCAN, {
        recordSessionLog: () =>
          new Promise((resolve): void => {
            finish = (): void => {
              resolve({ dropped: 0, lines: 0, recording: true });
            };
          }),
      });
      await renderPage();

      const toggle = await screen.findByRole('switch', { name: 'Record a log file for this session' });

      fireEvent.click(toggle);

      await vi.waitFor(() => {
        expect(toggle).toBeDisabled();
      });
      finish();
      await vi.waitFor(() => {
        expect(toggle).toBeEnabled();
      });
    });

    it('never shows the path a scan fallback may carry', async () => {
      core(() => ({
        ...WITH_PROBLEMS,
        lastScan: {
          ...SCANNED,
          stats: {
            ...SCANNED.stats,
            fallback: { 'check-failed': { difference: 'not-read', folder: '/Users/x/a', folders: 1 } },
          },
        },
      }));
      await renderPage();

      const last = await group('The last scan');

      expect(within(last).getByText('A check of the saved scan failed')).toBeInTheDocument();
      expect(last.textContent).not.toContain('/Users');
    });
  });

  describe('positive cases', () => {
    it('renders the phase timings as tiles with seconds', async () => {
      core(() => WITH_PROBLEMS);
      await renderPage();

      const tiles = within(await screen.findByRole('list', { name: 'Time per phase' })).getAllByRole('listitem');

      expect(tiles.map((tile) => tile.textContent)).toEqual([
        'Permissions0.1 s',
        'Walk9.4 s',
        'Modules1.5 s',
        'Commit0.4 s',
        'In all11.5 s',
      ]);
      expect(screen.getByRole('img', { name: /The walk's share of the scan/u })).toBeInTheDocument();
    });

    it('shows the counts and the fallback as a phrase', async () => {
      core(() => WITH_PROBLEMS);
      await renderPage();

      const last = await group('The last scan');

      expect(within(last).getByText('1,204,332')).toBeInTheDocument();
      expect(within(last).getByText('Completed')).toBeInTheDocument();
      expect(within(last).getByText("The disk's change log had a gap")).toBeInTheDocument();
    });

    it('shows a problem with its text and its code', async () => {
      core(() => WITH_PROBLEMS);
      await renderPage();

      const problems = await group('Recent problems');

      expect(within(problems).getByText('The Demo module could not finish.')).toBeInTheDocument();
      expect(within(problems).getByText('module-failed (demo)')).toBeInTheDocument();
      expect(within(problems).getByText('scan-stopped')).toBeInTheDocument();
      expect(within(problems).getByText('2 older problems are not shown')).toBeInTheDocument();
    });

    it('shows two problems of the same code in the same second as two lines', async () => {
      const stopped: RecentProblem = {
        at: 1_735_689_300,
        kind: { kind: 'scan-stopped' },
        text: { args: {}, key: 'core.problem.scan-stopped' },
      };
      const errors = vi.spyOn(console, 'error').mockImplementation(() => undefined);
      core(() => ({ ...WITH_PROBLEMS, problems: { dropped: 0, problems: [stopped, stopped] } }));
      await renderPage();

      const problems = await group('Recent problems');

      expect(within(problems).getAllByText('scan-stopped')).toHaveLength(2);
      expect(errors).not.toHaveBeenCalled();
      errors.mockRestore();
    });

    it('shows the version, the chip and the unexpected exit', async () => {
      core(() => WITH_PROBLEMS);
      await renderPage();

      const mac = await group('Fresher and this Mac');

      expect(await within(mac).findByText('Version 1.2.3 · Release build')).toBeInTheDocument();
      expect(within(mac).getByText('15.2')).toBeInTheDocument();
      expect(within(mac).getByText('Apple silicon')).toBeInTheDocument();
      expect(within(mac).getByText('The last session ended unexpectedly.')).toBeInTheDocument();
    });

    it('lists each capability with its state and links to Permissions', async () => {
      core(() => BEFORE_A_SCAN);
      await renderPage();

      const access = await group('Permissions');

      expect(within(access).getByText('Full Disk Access')).toBeInTheDocument();
      expect(within(access).getByText('Not asked yet')).toBeInTheDocument();

      fireEvent.click(within(access).getByRole('button', { name: 'Open Permissions' }));

      expect(await screen.findByRole('heading', { level: 1, name: 'Permissions' })).toBeInTheDocument();
    });

    it('the switch records the log and shows the new count', async () => {
      const asked: unknown[] = [];
      let answer: Diagnostics = BEFORE_A_SCAN;
      core(() => answer, {
        recordSessionLog: (args) => {
          asked.push(args);
          answer = { ...BEFORE_A_SCAN, log: { dropped: 0, lines: 7, recording: true } };

          return answer.log;
        },
      });
      await renderPage();

      fireEvent.click(await screen.findByRole('switch', { name: 'Record a log file for this session' }));

      expect(await screen.findByText('7 lines so far')).toBeInTheDocument();
      expect(asked).toEqual([{ on: true }]);
      expect(screen.getByRole('switch', { name: 'Record a log file for this session' })).toBeChecked();
    });

    it('the sidebar opens the page after Updates', async () => {
      core(() => BEFORE_A_SCAN);
      const navigation = createNavigation();
      const store = createCoreStore();

      navigation.navigate({ kind: 'settings' });
      render(
        <AppProviders navigation={navigation} store={store}>
          <SettingsScreen />
        </AppProviders>,
      );

      const sections = await screen.findByRole('navigation', { name: 'Settings sections' });
      const names = within(sections)
        .getAllByRole('button')
        .map((button) => button.textContent);

      expect(names.indexOf('Advanced')).toBe(names.indexOf('Updates') + 1);

      fireEvent.click(within(sections).getByRole('button', { name: 'Advanced' }));

      expect(await screen.findByRole('heading', { level: 1, name: 'Advanced' })).toBeInTheDocument();
      expect(await screen.findByText(/Nothing here leaves your Mac/u)).toBeInTheDocument();
    });
  });
});
