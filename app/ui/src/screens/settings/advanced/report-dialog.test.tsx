import { act, fireEvent, render, screen, within } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import type { ReportPreview } from '../../../ipc/bindings.generated';
import type { CoreAnswers } from '../../../ipc/mock';

import { mockCore, refuse, sampleAgreementAnswers, sampleStorageAnswers } from '../../../ipc/mock';
import { createNavigation } from '../../../state/navigation';
import { createCoreStore } from '../../../state/store';
import { ACCESS_DICTIONARY, DEMO_DICTIONARY, DEMO_MODULES, IDLE } from '../../../test/demo-scan';
import { BEFORE_A_SCAN } from '../../../test/diagnostics';
import { AppProviders } from '../../app-providers';
import { SettingsScreen } from '../settings-screen';

const DICTIONARY = {
  ...DEMO_DICTIONARY,
  ...ACCESS_DICTIONARY,
  'core.access.state.granted': 'Allowed',
  'core.access.state.not-asked': 'Not asked yet',
  'core.error.report-gone': 'This report is out of date. Prepare it again.',
};

const LEFT_OUT: ReportPreview = { fileName: 'fresher-report.txt', id: 1, text: '# Fresher report\nfolder: (left out)' };
const IN_HOME: ReportPreview = {
  fileName: 'fresher-report.txt',
  id: 2,
  text: '# Fresher report\nfolder: ~/Projects/app',
};

const core = (answers: Partial<CoreAnswers>): void => {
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
    getDiagnostics: () => BEFORE_A_SCAN,
    getDictionary: () => DICTIONARY,
    getModules: () => DEMO_MODULES,
    getOverview: () => IDLE,
    getSettings: () => ({ file: 'loaded', problems: [], settings: [], values: {} }),
    ...answers,
  });
};

const paths = (args: unknown): string => (args as { readonly paths: string }).paths;

const openDialog = async (): Promise<HTMLElement> => {
  const navigation = createNavigation();
  const store = createCoreStore();

  navigation.navigate({ kind: 'settings', page: { kind: 'advanced' } });
  render(
    <AppProviders navigation={navigation} store={store}>
      <SettingsScreen />
    </AppProviders>,
  );
  const opener = await screen.findByRole('button', { name: 'Save a report…' });

  opener.focus();
  fireEvent.click(opener);

  return screen.findByRole('dialog', { name: 'Your report' });
};

const saveButton = (dialog: HTMLElement): HTMLElement => within(dialog).getByRole('button', { name: 'Save…' });

describe('the report dialog', () => {
  describe('negative cases', () => {
    it('disables Save until the preview arrived', async () => {
      core({ prepareReport: () => new Promise(() => undefined) });
      const dialog = await openDialog();

      expect(saveButton(dialog)).toBeDisabled();
      expect(within(dialog).getByText('Preparing the report…')).toBeInTheDocument();
    });

    it('shows only the last answer when the switch is turned while a preview is coming', async () => {
      const waiting: ((preview: ReportPreview) => void)[] = [];
      core({
        prepareReport: () =>
          new Promise((resolve): void => {
            waiting.push(resolve);
          }),
        saveReport: () => 'saved',
      });
      const dialog = await openDialog();

      fireEvent.click(within(dialog).getByRole('switch'));
      await vi.waitFor(() => {
        expect(waiting).toHaveLength(2);
      });
      await act(async () => {
        waiting[1]?.(IN_HOME);
        await Promise.resolve();
      });
      await act(async () => {
        waiting[0]?.(LEFT_OUT);
        await Promise.resolve();
      });

      expect(within(dialog).getByText(/folder: ~\/Projects\/app/u)).toBeInTheDocument();
      expect(within(dialog).queryByText(/\(left out\)/u)).toBeNull();
    });

    it('shows no text of the previous opening when it is opened again', async () => {
      let call = 0;
      core({ prepareReport: () => (++call === 1 ? LEFT_OUT : new Promise(() => undefined)) });
      const dialog = await openDialog();

      await within(dialog).findByText(/folder: \(left out\)/u);
      fireEvent.click(within(dialog).getByRole('button', { name: 'Cancel' }));
      await vi.waitFor(() => {
        expect(screen.queryByRole('dialog', { name: 'Your report' })).toBeNull();
      });
      fireEvent.click(screen.getByRole('button', { name: 'Save a report…' }));

      const again = await screen.findByRole('dialog', { name: 'Your report' });

      expect(within(again).queryByText(/folder:/u)).toBeNull();
      expect(saveButton(again)).toBeDisabled();
    });

    it('keeps the dialog open and shows no toast when the save was cancelled', async () => {
      core({ prepareReport: () => LEFT_OUT, saveReport: () => 'cancelled' });
      const dialog = await openDialog();

      await vi.waitFor(() => {
        expect(saveButton(dialog)).toBeEnabled();
      });
      fireEvent.click(saveButton(dialog));

      await vi.waitFor(() => {
        expect(saveButton(dialog)).toBeEnabled();
      });
      expect(screen.getByRole('dialog', { name: 'Your report' })).toBeInTheDocument();
      expect(screen.queryByText('Report saved.')).toBeNull();
    });

    it('shows the core text of a refusal, asks again and drops the line when the new report lands', async () => {
      let release: (preview: ReportPreview) => void = () => undefined;
      let call = 0;
      core({
        prepareReport: () =>
          ++call === 1
            ? LEFT_OUT
            : new Promise((resolve): void => {
                release = resolve;
              }),
        saveReport: refuse({ error: { code: 'report-gone' }, text: { args: {}, key: 'core.error.report-gone' } }),
      });
      const dialog = await openDialog();

      await vi.waitFor(() => {
        expect(saveButton(dialog)).toBeEnabled();
      });
      fireEvent.click(saveButton(dialog));

      expect(await within(dialog).findByText('This report is out of date. Prepare it again.')).toBeInTheDocument();
      await vi.waitFor(() => {
        expect(call).toBe(2);
      });
      await act(async () => {
        release(IN_HOME);
        await Promise.resolve();
      });

      expect(within(dialog).queryByText('This report is out of date. Prepare it again.')).toBeNull();
      expect(within(dialog).getByText(/folder: ~\/Projects\/app/u)).toBeInTheDocument();
    });
  });

  describe('positive cases', () => {
    it('shows the whole text of the report, with paths left out at first', async () => {
      const prepare = vi.fn((args: unknown) => (paths(args) === 'left-out' ? LEFT_OUT : IN_HOME));
      core({ prepareReport: prepare });
      const dialog = await openDialog();

      expect(await within(dialog).findByText(/folder: \(left out\)/u)).toBeInTheDocument();
      expect(within(dialog).getByText(/# Fresher report/u).textContent).toBe(LEFT_OUT.text);
      expect(within(dialog).getByRole('switch', { name: 'Include paths in your home folder' })).toHaveAttribute(
        'aria-checked',
        'false',
      );
      expect(prepare).toHaveBeenCalledWith(expect.objectContaining({ paths: 'left-out' }));
    });

    it('asks for the report with paths when the switch is turned on', async () => {
      const prepare = vi.fn((args: unknown) => (paths(args) === 'left-out' ? LEFT_OUT : IN_HOME));
      core({ prepareReport: prepare });
      const dialog = await openDialog();

      fireEvent.click(within(dialog).getByRole('switch'));

      expect(await within(dialog).findByText(/folder: ~\/Projects\/app/u)).toBeInTheDocument();
      expect(paths(prepare.mock.calls.at(-1)?.[0])).toBe('in-home');
    });

    it('saves the id of the text on screen, then closes with a toast', async () => {
      const save = vi.fn(() => 'saved');
      core({ prepareReport: (args) => (paths(args) === 'left-out' ? LEFT_OUT : IN_HOME), saveReport: save });
      const dialog = await openDialog();

      fireEvent.click(within(dialog).getByRole('switch'));
      await within(dialog).findByText(/folder: ~\/Projects\/app/u);
      fireEvent.click(saveButton(dialog));

      expect(await screen.findByText('Report saved.')).toBeInTheDocument();
      expect(save).toHaveBeenCalledWith(expect.objectContaining({ id: 2 }));
      await vi.waitFor(() => {
        expect(screen.queryByRole('dialog', { name: 'Your report' })).toBeNull();
      });
    });

    it('gives the focus back to the button that opened it', async () => {
      core({ prepareReport: () => LEFT_OUT });
      const dialog = await openDialog();

      fireEvent.click(within(dialog).getByRole('button', { name: 'Cancel' }));

      await vi.waitFor(() => {
        expect(screen.queryByRole('dialog', { name: 'Your report' })).toBeNull();
      });
      expect(screen.getByRole('button', { name: 'Save a report…' })).toHaveFocus();
    });
  });
});
