import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import type {
  AppDetail,
  AppId,
  AppsQuery,
  AppsView,
  CleanupPlanView,
  Coverage,
  Overview,
  Refusal,
  UninstallChoice,
} from '../../ipc/bindings.generated';
import type { CoreAnswers } from '../../ipc/mock';

import { mockCore, pushEvents, refuse, sampleAgreementAnswers } from '../../ipc/mock';
import { createNavigation } from '../../state/navigation';
import { type CoreStore, createCoreStore } from '../../state/store';
import { setMotion } from '../../test/animation';
import { TWIN_CARRIER_DETAIL, TWIN_OLDER_DETAIL, uninstallPlanOf, VIDEO_STUDIO_DETAIL } from '../../test/app-detail';
import {
  APPS,
  APPS_DICTIONARY,
  APPS_VIEW,
  MANAGED,
  TWIN_CARRIER,
  TWIN_OLDER,
  VIDEO_STUDIO,
} from '../../test/apps-list';
import { CLEANUP_DICTIONARY, cleanupEventsOf, DEMO_PLAN, MOVED_DETAIL, MOVED_REPORT } from '../../test/cleanup-plan';
import {
  ACCESS_DICTIONARY,
  accessStatus,
  DEMO_MODULES,
  DEMO_OVERVIEW,
  DEMO_SETTINGS,
  IDLE,
  LIMITED_COVERAGE,
} from '../../test/demo-scan';
import { FINDING_DICTIONARY } from '../../test/finding-fixtures';
import { GROWN_APP } from '../../test/growth';
import { AppProviders } from '../app-providers';
import { CleanupScreen } from '../cleanups/cleanup-screen';
import { AppsScreen } from './apps-screen';

const DICTIONARY = {
  ...FINDING_DICTIONARY,
  ...APPS_DICTIONARY,
  ...CLEANUP_DICTIONARY,
  ...ACCESS_DICTIONARY,
  'core.access.other-apps-data.missing': 'The data other apps keep for themselves was not looked at.',
  'core.access.other-apps-data.name': "Other apps' data",
  'core.error.no-scan': 'Scan first.',
};

// The last scan of the demo overview, with `coverage`.
const coveredBy = (coverage: Coverage): Overview => ({
  ...DEMO_OVERVIEW,
  lastScan: { ...(DEMO_OVERVIEW.lastScan as NonNullable<Overview['lastScan']>), coverage },
});

// A scan that entered none of the user's guarded folders: they hold no app's files.
const FOLDERS_LEFT_OUT: Coverage = {
  notEntered: (['desktop', 'documents', 'downloads'] as const).map((value) => ({
    access: 'not-asked' as const,
    capability: { kind: 'folder' as const, value },
  })),
  unreadable: [],
};

const REFUSAL = { error: { code: 'no-scan' }, text: { args: {}, key: 'core.error.no-scan' } } as unknown as Refusal;

const queryOf = (args: unknown): AppsQuery => (args as { readonly query: AppsQuery }).query;

const STALE = {
  error: { code: 'unknown-app', id: VIDEO_STUDIO.app },
  text: { args: {}, key: 'core.error.unknown-app' },
} as unknown as Refusal;

// The page of the copy asked for, among the two copies of one app.
const twinOf = (args: unknown): AppDetail =>
  [TWIN_CARRIER_DETAIL, TWIN_OLDER_DETAIL].find(
    ({ summary }) => summary.app.index === (args as { readonly app: AppId }).app.index,
  ) as AppDetail;

// The uninstall plan of the app asked for, read with `detailOf`, under the choice asked for.
const preparedOf =
  (detailOf: (args: unknown) => AppDetail) =>
  (args: unknown): CleanupPlanView =>
    uninstallPlanOf(detailOf(args), (args as { readonly choice: UninstallChoice }).choice);

const show = async (answers: Partial<CoreAnswers> = {}, overview = DEMO_OVERVIEW): Promise<CoreStore> => {
  mockCore({
    ...sampleAgreementAnswers,
    getAccessStatus: () => accessStatus([[{ kind: 'all-files' }, 'granted']]),
    getApps: () => APPS_VIEW,
    getDictionary: () => DICTIONARY,
    getModules: () => DEMO_MODULES,
    getOverview: () => overview,
    getSettings: () => DEMO_SETTINGS,
    ...answers,
  });
  const store = createCoreStore();
  render(
    <AppProviders store={store}>
      <AppsScreen />
    </AppProviders>,
  );
  await waitFor(() => {
    expect(store.getState().overview).not.toBeNull();
    expect(store.getState().dictionary).not.toBeNull();
  });

  return store;
};

const GREW = 'Its data grew by 940 MB since Dec 24, 2024';

beforeEach(async () => {
  await setMotion('off');
});

afterEach(async () => {
  vi.restoreAllMocks();
  await setMotion(null);
});

describe('AppsScreen', () => {
  describe('negative cases', () => {
    it('shows the refusal text when the core refuses', async () => {
      await show({ getApps: refuse(REFUSAL) });

      expect(await screen.findByText('Scan first.')).toBeInTheDocument();
      expect(screen.queryByRole('list', { name: 'Apps, largest first' })).not.toBeInTheDocument();
    });

    it('shows the empty sentence when the filter keeps nothing', async () => {
      await show({ getApps: () => ({ apps: [], notice: null }) });

      expect(await screen.findByText('No app fits this filter.')).toBeInTheDocument();
    });

    it("shows nothing offered for a not-offered app's row", async () => {
      await show({ getApps: () => ({ apps: [MANAGED], notice: null }) });

      expect(await screen.findByText(/Homebrew installed this app/u)).toBeInTheDocument();
    });

    it('shows the measuring line alone while the core answers and tells nothing', async () => {
      await show({ getApps: () => new Promise<AppsView>(() => undefined) });

      expect(await screen.findByText('Measuring your apps…')).toBeInTheDocument();
      expect(screen.queryByRole('progressbar')).toBeNull();
    });

    it('a measure that told every bundle shows the line alone until the list comes', async () => {
      await show({ getApps: () => new Promise<AppsView>(() => undefined) });
      await screen.findByText('Measuring your apps…');

      act(() => {
        pushEvents({ done: 12, total: 12, type: 'apps-measuring' });
      });

      expect(screen.getByText('Measuring your apps…')).toBeInTheDocument();
      expect(screen.queryByRole('progressbar')).toBeNull();
    });

    it('a scan running shows its card, not the measuring line', async () => {
      await show({ getApps: () => new Promise<AppsView>(() => undefined) });
      await screen.findByText('Measuring your apps…');

      act(() => {
        pushEvents({ modules: [], scan: 2, type: 'scan-started' });
      });

      expect(await screen.findByRole('region', { name: 'Scanning' })).toBeInTheDocument();
      expect(screen.queryByText(/^Measuring your apps/u)).toBeNull();
    });

    it('the folders of your files left out of the scan show no notice on Apps', async () => {
      await show({}, coveredBy(FOLDERS_LEFT_OUT));
      await screen.findByRole('list', { name: 'Apps, largest first' });

      expect(screen.queryByText('Some folders were not scanned')).toBeNull();
      expect(screen.queryByText('Desktop folder')).toBeNull();
      expect(screen.queryByText('Your Desktop was not looked at.')).toBeNull();
    });

    it('a permission granted since the scan shows no notice', async () => {
      await show({}, coveredBy(LIMITED_COVERAGE));
      await screen.findByRole('list', { name: 'Apps, largest first' });

      expect(screen.queryByText('Full Disk Access')).toBeNull();
    });

    it('asks to scan first before any scan and does not ask the core', async () => {
      const getApps = vi.fn();
      await show({ getApps }, IDLE);

      expect(await screen.findByText('Scan first to see your apps.')).toBeInTheDocument();
      expect(getApps).not.toHaveBeenCalled();
    });

    it('before any scan shows its Scan button and no Scan again', async () => {
      await show({}, IDLE);

      expect(await screen.findByRole('button', { name: 'Scan' })).toBeInTheDocument();
      expect(screen.queryByRole('button', { name: 'Scan again' })).toBeNull();
    });

    it('a refused detail opens no dialog and shows the refusal', async () => {
      const prepareUninstall = vi.fn();
      await show({ getApp: refuse(STALE), getApps: () => ({ apps: [VIDEO_STUDIO], notice: null }), prepareUninstall });

      fireEvent.click(await screen.findByRole('button', { name: 'Uninstall Video Studio…' }));

      expect(await screen.findByText('This app is no longer listed. Open Apps again.')).toBeInTheDocument();
      expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
      expect(prepareUninstall).not.toHaveBeenCalled();
    });

    it('while a scan runs shows neither Scan again nor Stop', async () => {
      await show();
      await screen.findByRole('button', { name: 'Scan again' });

      act(() => {
        pushEvents({ modules: [], scan: 2, type: 'scan-started' });
      });

      expect(await screen.findByRole('region', { name: 'Scanning' })).toBeInTheDocument();
      expect(screen.queryByRole('button', { name: 'Scan again' })).toBeNull();
      expect(screen.queryByRole('button', { name: 'Stop' })).toBeNull();
    });
  });

  describe('positive cases', () => {
    it("Uninstall on a row opens the dialog with the app's choices", async () => {
      const prepareUninstall = vi.fn(preparedOf(() => VIDEO_STUDIO_DETAIL));
      await show({
        getApp: () => VIDEO_STUDIO_DETAIL,
        getApps: () => ({ apps: [VIDEO_STUDIO], notice: null }),
        prepareUninstall,
      });

      fireEvent.click(await screen.findByRole('button', { name: 'Uninstall Video Studio…' }));

      const dialog = await screen.findByRole('dialog', { name: 'Choose what goes, then confirm' });
      expect(within(dialog).getByRole('radio', { name: /keep its settings and data/u })).toBeChecked();
      expect(within(dialog).getByRole('radio', { name: /everything it left/u })).not.toBeChecked();
      expect(prepareUninstall).toHaveBeenLastCalledWith({ app: VIDEO_STUDIO.app, choice: 'keep-data' });
      expect(await within(dialog).findByText('Video Studio')).toBeVisible();
    });

    it("the older copy's dialog offers only Remove this copy", async () => {
      const getApp = vi.fn(twinOf);
      const prepareUninstall = vi.fn(preparedOf(twinOf));
      await show({ getApp, getApps: () => ({ apps: [TWIN_CARRIER, TWIN_OLDER], notice: null }), prepareUninstall });
      const [, older] = await screen.findAllByRole('button', { name: 'Uninstall Editor…' });

      fireEvent.click(older as HTMLElement);

      const dialog = await screen.findByRole('dialog');
      expect(getApp).toHaveBeenCalledWith({ app: TWIN_OLDER.app });
      expect(within(dialog).getByRole('heading', { name: 'Remove this copy' })).toBeVisible();
      expect(within(dialog).queryByRole('radio')).not.toBeInTheDocument();
      expect(prepareUninstall).toHaveBeenLastCalledWith({ app: TWIN_OLDER.app, choice: 'keep-data' });
    });

    it('after a scan Scan again starts a scan', async () => {
      const startScan = vi.fn(() => 2);
      await show({ startScan });

      fireEvent.click(await screen.findByRole('button', { name: 'Scan again' }));

      await waitFor(() => {
        expect(startScan).toHaveBeenCalledOnce();
      });
    });

    it("lists the apps in the core's order", async () => {
      await show();
      const list = await screen.findByRole('list', { name: 'Apps, largest first' });

      const rows = within(list).getAllByRole('listitem');

      expect(rows).toHaveLength(APPS.length);
      rows.forEach((row, index) => {
        expect(row.textContent).toMatch(new RegExp(`^${(APPS[index] as (typeof APPS)[number]).name}`, 'u'));
      });
    });

    it("asks again with the filter's value", async () => {
      const getApps = vi.fn((args: unknown) => ({
        ...APPS_VIEW,
        apps: queryOf(args).unused === null ? APPS_VIEW.apps : [],
        notice: null,
      }));
      await show({ getApps });
      await screen.findByRole('list', { name: 'Apps, largest first' });

      fireEvent.click(screen.getByRole('radio', { name: 'A year' }));

      await waitFor(() => {
        expect(getApps).toHaveBeenLastCalledWith({ query: { unused: 'a-year' } });
      });
    });

    it('asks again when a scan ends', async () => {
      const getApps = vi.fn(() => APPS_VIEW);
      await show({ getApps });
      await screen.findByRole('list', { name: 'Apps, largest first' });

      act(() => {
        pushEvents({ modules: [], scan: 2, type: 'scan-started' });
      });
      act(() => {
        pushEvents({ kind: { kind: 'full' }, outcome: { kind: 'completed' }, scan: 2, type: 'scan-finished' });
      });

      await waitFor(() => {
        expect(getApps).toHaveBeenCalledTimes(2);
      });
    });

    it('asks again when a cleanup ended that removed no finding: what its apps grew by is told no more', async () => {
      let apps = [GROWN_APP];
      const store = await show({ getApps: () => ({ apps, notice: null }) });
      const events = cleanupEventsOf(DEMO_PLAN, MOVED_REPORT);
      expect(await screen.findByText(GREW)).toBeVisible();

      act(() => {
        store.dispatch({ origin: 'selection', type: 'cleanup-preparing' });
        store.dispatch({ plan: DEMO_PLAN, type: 'cleanup-prepared' });
        store.dispatch({ method: 'trash', type: 'cleanup-confirming' });
        store.dispatch({ cleanup: 1, type: 'cleanup-confirmed' });
        pushEvents(events.started, ...events.items);
      });
      apps = [VIDEO_STUDIO];
      act(() => {
        pushEvents(events.finished);
      });

      await waitFor(() => {
        expect(screen.queryByText(GREW)).not.toBeInTheDocument();
      });
      expect(screen.getByText('Video Studio')).toBeVisible();
    });

    it('opened after a put back, asks the core again', async () => {
      let apps = [GROWN_APP];
      const store = createCoreStore();
      const navigation = createNavigation();
      const screenOf = (content: React.JSX.Element): React.JSX.Element => (
        <AppProviders navigation={navigation} store={store}>
          {content}
        </AppProviders>
      );
      mockCore({
        ...sampleAgreementAnswers,
        getAccessStatus: () => accessStatus([[{ kind: 'all-files' }, 'granted']]),
        getApps: () => ({ apps, notice: null }),
        getCleanup: () => MOVED_DETAIL,
        getDictionary: () => DICTIONARY,
        getModules: () => DEMO_MODULES,
        getOverview: () => DEMO_OVERVIEW,
        getSettings: () => DEMO_SETTINGS,
        putBack: () => {
          apps = [VIDEO_STUDIO];

          return { items: [] };
        },
      });
      const { rerender } = render(screenOf(<AppsScreen />));
      expect(await screen.findByText(GREW)).toBeVisible();

      rerender(screenOf(<CleanupScreen cleanup={3} />));
      fireEvent.click(await screen.findByRole('button', { name: 'Put back all still in the Trash' }));
      await waitFor(() => {
        expect(apps).toStrictEqual([VIDEO_STUDIO]);
      });
      rerender(screenOf(<AppsScreen />));

      expect(await screen.findByText('Video Studio')).toBeVisible();
      expect(screen.queryByText(GREW)).not.toBeInTheDocument();
    });

    it('shows how many apps of how many are measured, with its bar', async () => {
      await show({ getApps: () => new Promise<AppsView>(() => undefined) });
      await screen.findByText('Measuring your apps…');

      act(() => {
        pushEvents({ done: 3, total: 12, type: 'apps-measuring' });
      });

      expect(screen.getByText('Measuring your apps · 3 of 12')).toBeInTheDocument();
      expect(screen.getByRole('progressbar', { name: 'Measuring your apps · 3 of 12' })).toHaveAttribute(
        'aria-valuenow',
        '25',
      );
    });

    it("a scan without other apps' data says so in one notice, and nothing of the folders", async () => {
      await show(
        { getAccessStatus: () => accessStatus([[{ kind: 'other-apps-data' }, 'not-asked']]) },
        coveredBy({
          notEntered: [
            ...FOLDERS_LEFT_OUT.notEntered,
            { access: 'not-asked', capability: { kind: 'other-apps-data' } },
          ],
          unreadable: [],
        }),
      );
      await screen.findByRole('list', { name: 'Apps, largest first' });

      expect(screen.getByText("Other apps' data")).toBeInTheDocument();
      expect(screen.getByText('The data other apps keep for themselves was not looked at.')).toBeInTheDocument();
      expect(screen.queryByText('Your Desktop was not looked at.')).toBeNull();
      expect(screen.queryByText('Some folders were not scanned')).toBeNull();
    });

    it('a scan without Full Disk Access says so in one notice', async () => {
      await show(
        { getAccessStatus: () => accessStatus([[{ kind: 'all-files' }, 'denied']]) },
        coveredBy(LIMITED_COVERAGE),
      );
      await screen.findByRole('list', { name: 'Apps, largest first' });

      expect(screen.getByText('Full Disk Access')).toBeInTheDocument();
      expect(
        screen.getByText('Some folders could not be read because Fresher does not have Full Disk Access.'),
      ).toBeInTheDocument();
      expect(screen.queryByRole('button', { name: 'Open System Settings' })).toBeNull();
    });

    it("shows the core's notice", async () => {
      await show({ getApps: () => ({ ...APPS_VIEW, notice: { args: {}, key: 'core.apps.other-names' } }) });

      expect(await screen.findByText('Files an app keeps under another name are not listed.')).toBeInTheDocument();
    });
  });
});
