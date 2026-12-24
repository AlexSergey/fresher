import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import type { Access, Coverage, ModuleInfo, Overview, Sizes, TrashView } from '../../ipc/bindings.generated';
import type { CoreAnswers } from '../../ipc/mock';

import { mockCore, pushEvents, refuse, sampleAgreementAnswers } from '../../ipc/mock';
import { createNavigation, type Navigation } from '../../state/navigation';
import { type CoreStore, createCoreStore } from '../../state/store';
import { type WallClock } from '../../state/wall-clock';
import { setMotion } from '../../test/animation';
import { cardNames, cardOf } from '../../test/cards';
import {
  ACCESS_DICTIONARY,
  allFiles,
  BUSY,
  DEMO_DICTIONARY,
  DEMO_MODULES,
  DEMO_OVERVIEW,
  DEMO_SCAN,
  FIRST_BATCH,
  FULL_COVERAGE,
  IDLE,
  LIMITED_COVERAGE,
  SCAN_STARTED,
  UNEXPLAINED_COVERAGE,
} from '../../test/demo-scan';
import { createFakeClock } from '../../test/fake-clock';
import { GROWN_OVERVIEW, GROWTH } from '../../test/growth';
import { sandboxBuild } from '../../test/sandbox-build';
import { noStats } from '../../test/scan-stats';
import {
  DEMO_MAP_COMPLETE,
  DEMO_MAP_NO_SCAN,
  DEMO_MAP_SCANNING,
  DEMO_MEANING,
  STORAGE_DICTIONARY,
} from '../../test/storage-map';
import { fakeViewport } from '../../test/viewport';
import { AppProviders } from '../app-providers';
import { ScanScreen } from './scan-screen';

const DICTIONARY = {
  ...ACCESS_DICTIONARY,
  ...DEMO_DICTIONARY,
  ...STORAGE_DICTIONARY,
  'demo.error.failed': 'The demo folder vanished.',
};

const ended = (outcome: 'partial' | 'stopped', coverage: Coverage): Overview => ({
  ...DEMO_OVERVIEW,
  lastScan: {
    coverage,
    finished: 1_735_689_600,
    kind: { kind: 'full' },
    outcome: { kind: outcome },
    scan: 1,
    settingsChanged: false,
    stats: noStats,
  },
});

const FAILED: Overview = {
  ...IDLE,
  lastScan: {
    coverage: FULL_COVERAGE,
    finished: 1_735_689_600,
    kind: { kind: 'full' },
    outcome: { kind: 'failed', reason: { args: {}, key: 'demo.error.failed' } },
    scan: 1,
    settingsChanged: false,
    stats: noStats,
  },
};

// The overview during scan 1, with only the downloads counted so far.
const SCANNING: Overview = {
  found: { allocated: 750_000_000, completeness: 'complete', logical: 750_000_000, reclaimable: 750_000_000 },
  growth: null,
  hiddenModules: [],
  ignored: { categories: 0, groups: 0, modules: 0, paths: 0 },
  lastScan: null,
  status: { scan: 1, state: 'scanning' },
  suggestions: [],
  suggestionsMinSize: 100_000_000,
  suggestionsTotal: {
    lines: 0,
    notable: 0,
    sizes: { allocated: 0, completeness: 'complete', logical: 0, reclaimable: 0 },
  },
  totals: DEMO_OVERVIEW.totals.filter(({ category }) => category === 'demo.downloads'),
  unremovable: [],
};

// The demo modules with the downloads needing a folder: `unavailable` when it is required, `limited` when it only
// sees more.
const downloadsWithout = (kind: 'limited' | 'unavailable'): readonly ModuleInfo[] =>
  DEMO_MODULES.map((module) => ({
    ...module,
    categories: module.categories.map((category) =>
      category.descriptor.id === 'demo.downloads'
        ? { ...category, availability: { kind, missing: [{ kind: 'folder', value: 'desktop' }] } }
        : category,
    ),
  }));

// The demo scan with only the caches counted: the downloads found nothing.
const CACHES_ONLY: Overview = {
  ...DEMO_OVERVIEW,
  totals: DEMO_OVERVIEW.totals.filter(({ category }) => category === 'demo.caches'),
};

const core = (answers: Partial<CoreAnswers> = {}, access: Access = 'granted'): void => {
  mockCore({
    ...sampleAgreementAnswers,
    getAccessStatus: () => allFiles(access),
    getDictionary: () => DICTIONARY,
    getModules: () => DEMO_MODULES,
    getOverview: () => IDLE,
    getStorageMap: () => DEMO_MAP_NO_SCAN,
    getStorageMeaning: () => DEMO_MEANING,
    ...answers,
  });
};

const GB = 1_000_000_000;

const SOME: Sizes = { allocated: GB, completeness: 'complete', logical: GB, reclaimable: 0 };

// The demo overview with three suggestions in two sections, as the core counts them.
const SUGGESTED: Overview = {
  ...DEMO_OVERVIEW,
  suggestions: [
    { lines: 1, notable: 1, section: 'step', sizes: SOME },
    { lines: 2, notable: 2, section: 'tool', sizes: { ...SOME, allocated: 3 * GB } },
  ],
  suggestionsTotal: { lines: 7, notable: 3, sizes: { ...SOME, allocated: 4 * GB } },
};

// The demo overview with a High category beside the Safe and Low ones.
const WITH_HIGH: Overview = {
  ...DEMO_OVERVIEW,
  totals: [
    ...DEMO_OVERVIEW.totals,
    {
      category: 'demo.projects',
      count: 1,
      highestDanger: 'high',
      sizes: { allocated: 2 * GB, completeness: 'complete', logical: 2 * GB, reclaimable: 2 * GB },
    },
  ],
};

const HIGH_DICTIONARY = {
  ...DICTIONARY,
  'core.danger.high.meaning': 'May hold the only copy of your data',
  'core.danger.high.name': 'High',
  'core.danger.high.zone': 'Only if you are sure',
  'demo.projects.name': 'Example projects',
};

// The overview with a High zone, and that zone.
const renderWithHigh = async (): Promise<{ readonly high: HTMLElement; readonly store: CoreStore }> => {
  core({ getDictionary: () => HIGH_DICTIONARY, getOverview: () => WITH_HIGH });
  const { store } = await renderOverview();

  return { high: await screen.findByRole('region', { name: 'Only if you are sure' }), store };
};

// The categories brought to Review: none of them goes until it is ticked there.
const broughtCategories = (store: CoreStore): readonly string[] => [...store.getState().selection.toCheck];

const TRASH: TrashView = {
  trashes: [
    {
      fromCleanups: { allocated: GB, completeness: 'complete', logical: GB, reclaimable: GB },
      goneBy: null,
      index: 0,
      volume: 'Macintosh HD',
      waiting: { allocated: 3 * GB, completeness: 'complete', logical: 3 * GB, reclaimable: 3 * GB },
    },
  ],
};

// The time of day of the tests: two minutes after the demo scan finished; its timers never run.
const FIXED_CLOCK: WallClock = {
  epochMs: () => ((DEMO_OVERVIEW.lastScan?.finished ?? 0) + 120) * 1000,
  now: () => 0,
  setTimeout: () => () => undefined,
};

type Rendered = { readonly navigation: Navigation; readonly store: CoreStore; readonly unmount: () => void };

// The overview, once the core has answered its dictionary, its modules and its overview.
const renderOverview = async (
  navigation: Navigation = createNavigation(),
  wallClock: WallClock = FIXED_CLOCK,
): Promise<Rendered> => {
  const store = createCoreStore();

  const { unmount } = render(
    <AppProviders navigation={navigation} store={store} wallClock={wallClock}>
      <ScanScreen />
    </AppProviders>,
  );
  await waitFor(() => {
    expect(store.getState().overview).not.toBeNull();
    expect(store.getState().dictionary).not.toBeNull();
  });

  return { navigation, store, unmount };
};

beforeEach(async () => {
  await setMotion('off');
  fakeViewport(440);
});

afterEach(async () => {
  vi.unstubAllGlobals();
  await setMotion(null);
});

describe('ScanScreen', () => {
  describe('negative cases', () => {
    it('shows no growth while a scan runs', async () => {
      core({ getOverview: () => ({ ...SCANNING, growth: GROWTH }) });

      await renderOverview();

      expect(await screen.findByRole('button', { name: 'Stop' })).toBeInTheDocument();
      expect(screen.queryByText(/grew/iu)).toBeNull();
    });

    it('shows no tile when nothing is suggested', async () => {
      core({ getOverview: () => DEMO_OVERVIEW });

      await renderOverview();

      await screen.findByRole('region', { name: 'Safe to remove' });
      expect(screen.queryByText('Not for Fresher to tick')).toBeNull();
      expect(screen.queryByRole('region', { name: /suggestion/u })).toBeNull();
    });

    it('shows no tile while scanning', async () => {
      core({
        getOverview: () => ({
          ...SCANNING,
          suggestions: SUGGESTED.suggestions,
          suggestionsTotal: SUGGESTED.suggestionsTotal,
        }),
      });

      await renderOverview();

      expect(await screen.findByRole('button', { name: 'Stop' })).toBeInTheDocument();
      expect(screen.queryByText('Not for Fresher to tick')).toBeNull();
      expect(screen.queryByRole('button', { name: 'Open Suggestions' })).toBeNull();
    });

    it('draws no bar when every suggestion is unsized', async () => {
      const unsized: Sizes = { ...SOME, allocated: 0, logical: 0 };
      core({
        getOverview: () => ({
          ...DEMO_OVERVIEW,
          suggestions: [{ lines: 2, notable: 2, section: 'step', sizes: unsized }],
          suggestionsTotal: { lines: 2, notable: 2, sizes: unsized },
        }),
      });

      await renderOverview();

      const tile = await screen.findByRole('region', { name: '2 suggestions' });
      expect(within(tile).queryByRole('img', { name: /Suggestions by section/u })).toBeNull();
      expect(within(tile).getByRole('button', { name: 'Open Suggestions' })).toBeInTheDocument();
    });

    it('tells there are only small things when no suggestion is worth a look, with no bar', async () => {
      const nothing: Sizes = { ...SOME, allocated: 0, logical: 0, reclaimable: 0 };
      core({
        getOverview: () => ({
          ...SUGGESTED,
          suggestions: SUGGESTED.suggestions.map((total) => ({ ...total, notable: 0, sizes: nothing })),
          suggestionsTotal: { ...SUGGESTED.suggestionsTotal, notable: 0, sizes: nothing },
        }),
      });

      await renderOverview();

      const tile = await screen.findByRole('region', { name: 'Only small things' });
      expect(within(tile).queryByRole('img', { name: /Suggestions by section/u })).toBeNull();
      expect(within(tile).getByRole('button', { name: 'Open Suggestions' })).toBeInTheDocument();
    });

    it('a partial scan with the tile has one open suggestions', async () => {
      const limited: Overview = {
        ...SUGGESTED,
        lastScan: { ...DEMO_OVERVIEW.lastScan, coverage: LIMITED_COVERAGE } as NonNullable<Overview['lastScan']>,
      };
      core({ getOverview: () => limited }, 'denied');

      await renderOverview();

      // The partial line keeps its sentence; the tile's button is the only way there.
      expect(
        await screen.findByText('Some folders were not scanned. Suggestions says how to open them.'),
      ).toBeInTheDocument();
      expect(screen.getAllByRole('button', { name: 'Open Suggestions' })).toHaveLength(1);
      expect(
        within(screen.getByRole('region', { name: '3 suggestions' })).getByRole('button', { name: 'Open Suggestions' }),
      ).toBeInTheDocument();
    });

    it('shows no Trash line when the core cannot tell what waits there', async () => {
      core({ getOverview: () => DEMO_OVERVIEW });

      await renderOverview();

      await screen.findByRole('list', { name: 'Safe to remove' });
      expect(screen.queryByRole('region', { name: 'The Trash' })).toBeNull();
    });

    it('shows no Trash line during a scan', async () => {
      core({ getOverview: () => SCANNING, getTrash: () => TRASH });

      await renderOverview();

      expect(screen.queryByRole('region', { name: 'The Trash' })).toBeNull();
    });

    it('says nothing of ignored things or a rescan when there are none', async () => {
      core({ getOverview: () => DEMO_OVERVIEW });
      await renderOverview();

      expect(screen.queryByText(/you ignored/u)).toBeNull();
      expect(screen.queryByText('Scan again to apply it')).toBeNull();
    });

    it('before a scan there are no cards and no zero sizes', async () => {
      core();

      await renderOverview();

      expect(screen.getByRole('heading', { level: 1, name: 'Clean up' })).toBeInTheDocument();
      expect(screen.getAllByRole('button', { name: /Scan/ })).toHaveLength(1);
      expect(screen.getByText(/It changes nothing on your disk\./)).toBeInTheDocument();
      expect(screen.queryByRole('region', { name: 'Safe to remove' })).toBeNull();
      expect(screen.queryByText(/\b0 B\b/)).toBeNull();
    });

    it('before a scan the disk card names the volume and its centre holds Scan', async () => {
      core();

      await renderOverview();

      const disk = await screen.findByRole('region', { name: 'Your disk' });
      expect(within(disk).getByText('Macintosh HD')).toBeInTheDocument();
      expect(within(disk).getByRole('button', { name: 'Scan' })).toBeInTheDocument();
      expect(within(disk).getByText('Not scanned yet')).toBeInTheDocument();
      expect(screen.queryByRole('radiogroup', { name: 'Show the space' })).toBeNull();
      expect(screen.queryByRole('list', { name: 'Places' })).toBeNull();
    });

    it('before a scan there is no separator and no group', async () => {
      core();

      await renderOverview();

      await screen.findByRole('region', { name: 'Your disk' });
      expect(screen.queryByText('What you can remove')).toBeNull();
      expect(screen.queryByRole('heading', { level: 2 })).toBeNull();
      expect(screen.queryByText(/ago$/u)).toBeNull();
    });

    it('before the core names a volume, Scan stands alone', async () => {
      core({ getStorageMap: refuse(BUSY) });

      await renderOverview();

      expect(screen.getByRole('button', { name: 'Scan' })).toBeInTheDocument();
      expect(screen.queryByRole('region', { name: 'Your disk' })).toBeNull();
    });

    it('a partial scan that was not stopped never says it was stopped', async () => {
      core({ getOverview: () => ended('partial', UNEXPLAINED_COVERAGE) });

      await renderOverview();

      expect(
        await screen.findByText(/^3 folders could not be read, and no permission opens them\./u),
      ).toBeInTheDocument();
      expect(screen.queryByText('The scan was stopped')).toBeNull();
    });

    it('folders no permission opens promise no step on Suggestions', async () => {
      core({ getOverview: () => ended('partial', UNEXPLAINED_COVERAGE) });

      await renderOverview();

      await screen.findByText(/^3 folders could not be read, and no permission opens them\./u);
      expect(screen.queryByText(/Suggestions says how to open them/u)).toBeNull();
      expect(screen.queryByRole('button', { name: 'Open Suggestions' })).toBeNull();
    });

    it('a finished scan shows no notice', async () => {
      core({ getOverview: () => DEMO_OVERVIEW });

      await renderOverview();

      expect(await screen.findByRole('list', { name: 'Safe to remove' })).toBeInTheDocument();
      expect(screen.queryByText('The scan was stopped')).toBeNull();
      expect(screen.queryByText(/Some folders were not scanned/u)).toBeNull();
    });

    it('a stopped scan that saw every folder shows no coverage heading', async () => {
      core({ getOverview: () => ended('stopped', FULL_COVERAGE) });

      await renderOverview();

      expect(await screen.findByText('The scan was stopped')).toBeInTheDocument();
      expect(screen.queryByText(/Some folders were not scanned/u)).toBeNull();
    });

    it.each<Access>(['granted', 'unknown'])('a %s access shows no permission card', async (access) => {
      const probed = vi.fn(() => allFiles(access));
      core({ getAccessStatus: probed });

      await renderOverview();

      await waitFor(() => {
        expect(probed).toHaveBeenCalledOnce();
      });
      expect(screen.queryByText('Fresher cannot see every folder')).toBeNull();
      expect(screen.queryByText('Fresher cannot tell if it has Full Disk Access')).toBeNull();
    });

    it('a refused access probe shows no permission card and leaves the refusal to the frame', async () => {
      core({ getAccessStatus: refuse(BUSY) });

      const { store } = await renderOverview();

      await waitFor(() => {
        expect(store.getState().failure).toStrictEqual({ kind: 'refused', refusal: BUSY });
      });
      expect(screen.queryByText('Fresher cannot see every folder')).toBeNull();
    });

    it("a failed scan shows the core's reason", async () => {
      core({ getOverview: () => FAILED });

      await renderOverview();

      expect(await screen.findByText('The demo folder vanished.')).toBeInTheDocument();
      expect(screen.getByText('The scan could not finish')).toBeInTheDocument();
      expect(screen.queryByRole('region', { name: 'Safe to remove' })).toBeNull();
    });

    it('after a scan there is no view switch, no apps, no places and no rest of the disk', async () => {
      core({ getOverview: () => DEMO_OVERVIEW, getStorageMap: () => DEMO_MAP_COMPLETE });

      await renderOverview();

      expect(await screen.findByRole('region', { name: 'Safe to remove' })).toBeInTheDocument();
      expect(screen.queryByRole('radiogroup')).toBeNull();
      expect(screen.queryByRole('radio', { name: 'By place' })).toBeNull();
      expect(screen.queryByRole('group', { name: 'Apps' })).toBeNull();
      expect(screen.queryByRole('list', { name: 'Places' })).toBeNull();
      expect(screen.queryByRole('list', { name: 'The rest of the disk' })).toBeNull();
      expect(screen.queryByRole('button', { name: /Look inside/u })).toBeNull();
    });

    it('an unavailable category that found nothing has no tile, only its line under the tiles', async () => {
      core({ getModules: () => downloadsWithout('unavailable'), getOverview: () => CACHES_ONLY });

      await renderOverview();

      await screen.findByRole('region', { name: 'Safe to remove' });
      expect(cardNames('Safe to remove')).toStrictEqual(['Example caches']);
      expect(screen.queryByRole('region', { name: 'Usually safe' })).not.toBeInTheDocument();
      expect(screen.getAllByRole('heading', { level: 2 }).map(({ textContent }) => textContent)).toStrictEqual([
        'Safe to remove',
        'Not looked at',
      ]);
    });

    it('nothing is said to be not looked at when every category was looked at', async () => {
      core({ getOverview: () => DEMO_OVERVIEW });

      await renderOverview();

      await screen.findByRole('region', { name: 'Safe to remove' });
      expect(screen.queryByRole('region', { name: 'Not looked at' })).not.toBeInTheDocument();
    });

    it('shows no selection bar while nothing is selected', async () => {
      core({ getOverview: () => DEMO_OVERVIEW });

      await renderOverview();

      await screen.findByRole('region', { name: 'Safe to remove' });
      expect(screen.queryByRole('region', { name: 'Selection' })).toBeNull();
    });

    it('an Only if you are sure group has no Select all and its tile ticked selects none of its items', async () => {
      const { high, store } = await renderWithHigh();

      expect(within(high).queryByRole('checkbox', { name: 'Select all' })).toBeNull();
      expect(within(high).getByRole('heading', { level: 3, name: 'Example projects' })).toBeInTheDocument();
      expect(within(high).getByRole('button', { name: 'Details' })).toBeInTheDocument();

      fireEvent.click(within(high).getByRole('checkbox', { name: 'Select Example projects' }));

      expect(store.getState().selection.categories.size).toBe(0);
      expect(broughtCategories(store)).toStrictEqual(['demo.projects']);
      expect(screen.getByRole('region', { name: 'Selection' })).toHaveTextContent(/^1 to check in Review/u);
    });

    it('Select all of a Safe zone does not ask', async () => {
      const { store } = await renderWithHigh();

      fireEvent.click(
        within(screen.getByRole('region', { name: 'Safe to remove' })).getByRole('checkbox', { name: 'Select all' }),
      );

      expect(screen.queryByRole('dialog')).toBeNull();
      expect(broughtCategories(store)).toStrictEqual(['demo.caches']);
    });

    it("a Select all of the Safe zone leaves the other zones' cards unticked", async () => {
      core({ getOverview: () => DEMO_OVERVIEW });
      const { store } = await renderOverview();
      const safe = await screen.findByRole('region', { name: 'Safe to remove' });

      fireEvent.click(within(safe).getByRole('checkbox', { name: 'Select all' }));

      expect(broughtCategories(store)).toStrictEqual(['demo.caches']);
      expect(screen.getByRole('checkbox', { name: 'Select Example downloads' })).not.toBeChecked();
    });

    it("a failed scan offers one way to scan again, the hero's Try again", async () => {
      const startScan = vi.fn(() => 2);
      core({ getOverview: () => FAILED, startScan });
      await renderOverview();

      fireEvent.click(await screen.findByRole('button', { name: 'Try again' }));

      expect(screen.queryByRole('button', { name: 'Scan again' })).toBeNull();
      await waitFor(() => {
        expect(startScan).toHaveBeenCalledOnce();
      });
    });

    it('while scanning nothing of what can be removed is shown yet', async () => {
      core({ getOverview: () => SCANNING, getStorageMap: () => DEMO_MAP_SCANNING });
      await renderOverview();

      expect(await screen.findByRole('region', { name: 'Scanning' })).toBeInTheDocument();
      expect(screen.queryByText('What you can remove')).toBeNull();
      expect(screen.queryByRole('heading', { level: 3, name: 'Example downloads' })).toBeNull();
      expect(screen.queryByRole('checkbox')).toBeNull();
    });
  });

  describe('positive cases', () => {
    it('the tile counts and opens suggestions', async () => {
      core({ getOverview: () => SUGGESTED });

      const { navigation } = await renderOverview();

      expect(await screen.findByText('Not for Fresher to tick')).toBeInTheDocument();
      const tile = screen.getByRole('region', { name: '3 suggestions' });
      expect(within(tile).getByRole('img', { name: /Suggestions by section/u })).toBeInTheDocument();
      fireEvent.click(within(tile).getByRole('button', { name: 'Open Suggestions' }));

      expect(navigation.getScreen()).toStrictEqual({ kind: 'suggestions' });
    });

    it('shows what waits in the Trash and opens it by its index', async () => {
      const opened = vi.fn(() => null);
      core({ getOverview: () => DEMO_OVERVIEW, getTrash: () => TRASH, openTrash: opened });
      await renderOverview();

      expect(await screen.findByText('Waiting in the Trash: 3 GB, 1 GB of it from cleanups here.')).toBeInTheDocument();
      fireEvent.click(screen.getByRole('button', { name: 'Open Trash' }));

      await waitFor(() => {
        expect(opened).toHaveBeenCalledWith({ index: 0 });
      });
    });

    it('counts what is ignored and opens the settings to show it', async () => {
      const lastScan = DEMO_OVERVIEW.lastScan === null ? null : { ...DEMO_OVERVIEW.lastScan, settingsChanged: true };
      core({
        getOverview: () => ({
          ...DEMO_OVERVIEW,
          ignored: { categories: 1, groups: 1, modules: 2, paths: 1 },
          lastScan,
        }),
      });
      const { navigation } = await renderOverview();

      expect(await screen.findByText('5 things you ignored are not shown here.')).toBeInTheDocument();
      expect(screen.getByText('Scan again to apply it')).toBeInTheDocument();
      fireEvent.click(screen.getByRole('button', { name: 'Show in Settings' }));

      expect(navigation.getScreen()).toEqual({ kind: 'settings', tab: 'groups' });
    });

    it('a second volume has its compact disk card under the first', async () => {
      const home = DEMO_MAP_COMPLETE.volumes[0];
      const archive = home === undefined ? [] : [{ ...home, kind: 'external' as const, name: 'Archive' }];
      core({
        getOverview: () => DEMO_OVERVIEW,
        getStorageMap: () => ({ ...DEMO_MAP_COMPLETE, volumes: [...DEMO_MAP_COMPLETE.volumes, ...archive] }),
      });

      await renderOverview();

      const second = await screen.findByRole('region', { name: 'Archive' });
      const first = screen.getByRole('region', { name: 'Your disk' });
      expect(second).toHaveAttribute('data-compact');
      expect(first.compareDocumentPosition(second) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
      expect(within(second).queryByRole('button', { name: 'Scan' })).toBeNull();
    });

    it('shows the card between the disk card and what can be removed', async () => {
      core({ getOverview: () => GROWN_OVERVIEW, getStorageMap: () => DEMO_MAP_COMPLETE });

      await renderOverview();

      const card = await screen.findByRole('region', { name: 'What grew since Dec 24, 2024' });
      const disk = screen.getByRole('region', { name: 'Your disk' });
      const separator = screen.getByText('What you can remove');
      expect(disk.compareDocumentPosition(card) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
      expect(card.compareDocumentPosition(separator) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    });

    it("each category's growth is on its own tile", async () => {
      core({ getOverview: () => GROWN_OVERVIEW });

      await renderOverview();

      await screen.findByRole('heading', { level: 3, name: 'Example caches' });
      expect(
        within(cardOf('Example caches', 'Safe to remove')).getByText(
          'Grew by 1.2 GB since Dec 24, 2024, even after you cleaned 3.2 GB',
        ),
      ).toBeInTheDocument();
      expect(
        within(cardOf('Example downloads', 'Usually safe')).getByText('You cleaned 800 MB since Dec 24, 2024'),
      ).toBeInTheDocument();
    });

    it('the disk card, then the separator, then the groups', async () => {
      core({ getOverview: () => DEMO_OVERVIEW, getStorageMap: () => DEMO_MAP_COMPLETE });

      await renderOverview();

      const safe = await screen.findByRole('region', { name: 'Safe to remove' });
      const disk = screen.getByRole('region', { name: 'Your disk' });
      const separator = screen.getByText('What you can remove');
      expect(disk.compareDocumentPosition(separator) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
      expect(separator.compareDocumentPosition(safe) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
      expect(within(safe).getByText('· Apps make these again on their own')).toBeInTheDocument();
    });

    it('Scan again shows after a finished scan with when it was scanned, read again each minute', async () => {
      const clock = createFakeClock();
      const finished = DEMO_OVERVIEW.lastScan?.finished ?? 0;
      core({ getOverview: () => DEMO_OVERVIEW });

      await renderOverview(createNavigation(), { ...clock, epochMs: () => (finished + 150) * 1000 + clock.now() });

      expect(await screen.findByRole('button', { name: 'Scan again' })).toBeInTheDocument();
      expect(screen.getByText('2 minutes ago')).toBeInTheDocument();

      act(() => {
        clock.advance(60_000);
      });

      expect(screen.getByText('3 minutes ago')).toBeInTheDocument();
    });

    it("a sandbox's scan that just finished reads now, though its world's clock is days behind the Mac's", async () => {
      const finished = DEMO_OVERVIEW.lastScan?.finished ?? 0;
      vi.useFakeTimers({ now: (finished + 7 * 86_400) * 1000, toFake: ['Date'] });
      core({
        appInfo: () => ({
          build: sandboxBuild(),
          flags: { high: 'withheld', largest: 'shown' },
          home: '/demo',
          now: finished + 5,
          version: '0.1.0',
        }),
        getOverview: () => DEMO_OVERVIEW,
      });

      try {
        render(
          <AppProviders store={createCoreStore()}>
            <ScanScreen />
          </AppProviders>,
        );

        expect(await screen.findByText('now')).toBeInTheDocument();
        expect(screen.queryByText('7 days ago')).toBeNull();
      } finally {
        vi.useRealTimers();
      }
    });

    it('an unavailable category that found nothing is a line that says why, and its Details opens it', async () => {
      core({ getModules: () => downloadsWithout('unavailable'), getOverview: () => CACHES_ONLY });

      const { navigation } = await renderOverview();

      const unseen = await screen.findByRole('region', { name: 'Not looked at' });
      const [line] = within(unseen).getAllByRole('listitem', { name: 'Example downloads' });
      expect(line).toHaveTextContent('Example downloads Your Desktop was not looked at.');
      expect(within(unseen).getAllByRole('listitem')).toHaveLength(1);
      expect(screen.queryByRole('checkbox', { name: 'Select Example downloads' })).not.toBeInTheDocument();
      fireEvent.click(within(unseen).getByRole('button', { name: 'Details' }));
      expect(navigation.getScreen()).toStrictEqual({ category: 'demo.downloads', kind: 'category' });
    });

    it('a limited category that found items keeps its tile and says what could not be seen', async () => {
      core({ getModules: () => downloadsWithout('limited'), getOverview: () => DEMO_OVERVIEW });

      await renderOverview();

      await screen.findByRole('region', { name: 'Usually safe' });
      expect(cardNames('Usually safe')).toStrictEqual(['Example downloads']);
      expect(cardOf('Example downloads', 'Usually safe')).toHaveTextContent(
        'Some of it could not be seen: Desktop folder.',
      );
      expect(screen.queryByRole('region', { name: 'Not looked at' })).not.toBeInTheDocument();
    });

    it('the cards sit in their danger zones, the safest first', async () => {
      core({ getOverview: () => DEMO_OVERVIEW });

      await renderOverview();

      await screen.findByRole('region', { name: 'Safe to remove' });
      expect(screen.getAllByRole('heading', { level: 2 }).map(({ textContent }) => textContent)).toStrictEqual([
        'Safe to remove',
        'Usually safe',
      ]);
      expect(cardNames('Safe to remove')).toStrictEqual(['Example caches']);
      expect(cardNames('Usually safe')).toStrictEqual(['Example downloads']);
    });

    it("a zone's Select all selects every category of that zone and nothing else", async () => {
      core({ getOverview: () => DEMO_OVERVIEW });
      const { store } = await renderOverview();
      const low = await screen.findByRole('region', { name: 'Usually safe' });

      fireEvent.click(within(low).getByRole('checkbox', { name: 'Select all' }));

      expect(broughtCategories(store)).toStrictEqual(['demo.downloads']);
      expect(within(low).getByRole('checkbox', { name: 'Select all' })).toBeChecked();
      expect(
        within(screen.getByRole('region', { name: 'Safe to remove' })).getByRole('checkbox', { name: 'Select all' }),
      ).not.toBeChecked();
    });

    it("turning a zone's Select all off clears only that zone", async () => {
      core({ getOverview: () => DEMO_OVERVIEW });
      const { store } = await renderOverview();
      const safe = await screen.findByRole('region', { name: 'Safe to remove' });
      const low = screen.getByRole('region', { name: 'Usually safe' });
      fireEvent.click(within(safe).getByRole('checkbox', { name: 'Select all' }));
      fireEvent.click(within(low).getByRole('checkbox', { name: 'Select all' }));

      fireEvent.click(within(safe).getByRole('checkbox', { name: 'Select all' }));

      expect(broughtCategories(store)).toStrictEqual(['demo.downloads']);
    });

    it('the selection bar shows the count, Deselect all empties it and Review opens Review', async () => {
      core({ getOverview: () => DEMO_OVERVIEW });
      const { navigation, store } = await renderOverview();
      const safe = await screen.findByRole('region', { name: 'Safe to remove' });

      fireEvent.click(within(safe).getByRole('checkbox', { name: 'Select all' }));

      const bar = await screen.findByRole('region', { name: 'Selection' });
      expect(within(bar).getByText('2 items to review')).toBeInTheDocument();
      fireEvent.click(within(bar).getByRole('button', { name: 'Review' }));
      expect(navigation.getScreen()).toStrictEqual({ kind: 'review' });

      fireEvent.click(within(bar).getByRole('button', { name: 'Deselect all' }));
      expect(store.getState().selection.toCheck.size).toBe(0);
    });

    it('while scanning the card holds the swoosh and the toolbar holds Stop', async () => {
      const startScan = vi.fn(() => 1);
      core({ startScan });
      await renderOverview();

      fireEvent.click(screen.getByRole('button', { name: 'Scan' }));
      await waitFor(() => {
        expect(startScan).toHaveBeenCalledOnce();
      });
      act(() => {
        pushEvents(SCAN_STARTED, {
          bytes: 1_500_000_000,
          entries: 10_000,
          expected: 20_000,
          scan: 1,
          type: 'scan-progress',
        });
      });

      const card = screen.getByRole('region', { name: 'Scanning' });
      expect(within(card).getByRole('progressbar', { name: 'Scanning, 50 percent' })).toBeInTheDocument();
      expect(within(card).getByText('Scanning Macintosh HD')).toBeInTheDocument();
      expect(within(card).getByText('Looking at Demo module')).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'Stop' })).toBeInTheDocument();
      expect(screen.queryByRole('button', { name: 'Scan again' })).toBeNull();
    });

    it('the cards appear once the scan has ended, each in the zone of its level', async () => {
      let overview = SCANNING;
      core({ getOverview: () => overview });
      await renderOverview();

      expect(await screen.findByRole('region', { name: 'Scanning' })).toBeInTheDocument();

      overview = DEMO_OVERVIEW;
      act(() => {
        pushEvents(...DEMO_SCAN.slice(2));
      });

      await waitFor(() => {
        expect(cardNames('Safe to remove')).toStrictEqual(['Example caches']);
      });
      expect(cardNames('Usually safe')).toStrictEqual(['Example downloads']);
    });

    it('a scan the events started shows its card, and its cards once it ends', async () => {
      let overview = IDLE;
      core({ getOverview: () => overview });
      await renderOverview();

      overview = SCANNING;
      act(() => {
        pushEvents(SCAN_STARTED, FIRST_BATCH);
      });

      expect(await screen.findByRole('button', { name: 'Stop' })).toBeInTheDocument();
      expect(screen.queryByRole('heading', { level: 3, name: 'Example downloads' })).toBeNull();

      overview = DEMO_OVERVIEW;
      act(() => {
        pushEvents(...DEMO_SCAN.slice(2));
      });

      expect(await screen.findByRole('heading', { level: 3, name: 'Example downloads' })).toBeInTheDocument();
    });

    it("a card's Details opens the category's details", async () => {
      core({ getOverview: () => DEMO_OVERVIEW });
      const { navigation } = await renderOverview();

      await screen.findByRole('heading', { level: 3, name: 'Example caches' });
      fireEvent.click(within(cardOf('Example caches', 'Safe to remove')).getByRole('button', { name: 'Details' }));

      expect(navigation.getScreen()).toStrictEqual({ category: 'demo.caches', kind: 'category' });
    });

    it('selecting a card selects its category', async () => {
      core({ getOverview: () => DEMO_OVERVIEW });
      const { store } = await renderOverview();

      fireEvent.click(await screen.findByRole('checkbox', { name: 'Select Example caches' }));

      expect(broughtCategories(store)).toStrictEqual(['demo.caches']);
      expect(screen.getByRole('checkbox', { name: 'Select Example caches' })).toBeChecked();
    });

    it('a denied access without a limited result shows no permission card', async () => {
      const probed = vi.fn(() => allFiles('denied'));
      core({ getAccessStatus: probed, getOverview: () => DEMO_OVERVIEW });

      await renderOverview();

      await waitFor(() => {
        expect(probed).toHaveBeenCalledOnce();
      });
      expect(screen.queryByText('Fresher cannot see every folder')).toBeNull();
    });

    it('shows one partial line', async () => {
      const limited: Overview = {
        ...DEMO_OVERVIEW,
        lastScan: { ...DEMO_OVERVIEW.lastScan, coverage: LIMITED_COVERAGE } as NonNullable<Overview['lastScan']>,
      };
      core({ getOverview: () => limited }, 'denied');

      const { navigation } = await renderOverview();

      // One line for the whole coverage: its notices are steps on Suggestions.
      expect(
        await screen.findByText('Some folders were not scanned. Suggestions says how to open them.'),
      ).toBeInTheDocument();
      expect(screen.queryByText('Fresher cannot see every folder')).toBeNull();
      expect(screen.queryByText('312 folders could not be read.')).toBeNull();
      expect(screen.queryByRole('button', { name: 'Let Fresher look there' })).toBeNull();

      fireEvent.click(screen.getByRole('button', { name: 'Open Suggestions' }));

      expect(navigation.getScreen()).toStrictEqual({ kind: 'suggestions' });
    });

    it('a stopped scan tells the user to scan again', async () => {
      core({ getOverview: () => ended('stopped', FULL_COVERAGE) });

      await renderOverview();

      expect(await screen.findByText('The scan was stopped')).toBeInTheDocument();
      expect(screen.getByText(/Scan again to see everything\.$/u)).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'Scan again' })).toBeInTheDocument();
    });

    it('a stopped scan that also missed folders shows the notice and what was not scanned', async () => {
      core({ getOverview: () => ended('stopped', LIMITED_COVERAGE) }, 'denied');

      await renderOverview();

      expect(await screen.findByText('The scan was stopped')).toBeInTheDocument();
      expect(screen.getByText('Some folders were not scanned. Suggestions says how to open them.')).toBeInTheDocument();
    });

    it('a partial scan with folders no permission opens says it in one line', async () => {
      core({ getOverview: () => ended('partial', UNEXPLAINED_COVERAGE) });

      await renderOverview();

      expect(
        await screen.findByText(/^3 folders could not be read, and no permission opens them\./u),
      ).toBeInTheDocument();
    });

    it('Scan again starts a new scan after a scan', async () => {
      const startScan = vi.fn(() => 2);
      core({ getOverview: () => DEMO_OVERVIEW, startScan });
      await renderOverview();

      fireEvent.click(await screen.findByRole('button', { name: 'Scan again' }));

      await waitFor(() => {
        expect(startScan).toHaveBeenCalledOnce();
      });
    });
  });
});
