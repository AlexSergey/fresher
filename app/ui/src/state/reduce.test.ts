import { describe, expect, it } from 'vitest';

import type {
  Coverage,
  Event,
  Insight,
  Overview,
  ScanId,
  SettingsView,
  SettingValue,
  Sizes,
} from '../ipc/bindings.generated';

import { cleanupEventsOf, DEMO_PLAN, MOVED_REPORT } from '../test/cleanup-plan';
import {
  allFiles,
  DEMO_DICTIONARY,
  DEMO_FINDINGS,
  DEMO_LEFT_OUT,
  DEMO_OVERVIEW,
  DEMO_SCAN,
  FIRST_BATCH,
  FULL_COVERAGE,
  IDLE,
} from '../test/demo-scan';
import { noStats } from '../test/scan-stats';
import { SAMPLE_STORAGE_MAP } from '../test/storage-map';
import { type CoreAction, type CoreState, INITIAL_STATE, reduce } from './reduce';
import { NOTHING_SELECTED } from './selection';

const run = (actions: readonly CoreAction[], from: CoreState = INITIAL_STATE): CoreState =>
  actions.reduce(reduce, from);

const started: Event = { modules: ['demo'], scan: 1, type: 'scan-started' };

const scanning = (scan: ScanId): Overview => ({ ...IDLE, status: { scan, state: 'scanning' } });

const moduleDone: Event = {
  insights: [],
  leftOut: [DEMO_LEFT_OUT],
  module: 'demo',
  outcome: { kind: 'completed' },
  scan: 1,
  type: 'module-finished',
};

const INSIGHT: Insight = {
  figures: [{ label: { args: {}, key: 'demo.insight.figure' }, size: 4096 }],
  identity: 'demo-runtime',
  notes: [],
  parts: [
    {
      command: { args: ['prune'], line: 'demo prune', tool: 'demo' },
      danger: 'safe',
      detail: { args: {}, key: 'demo.insight.detail' },
      effect: { args: {}, key: 'demo.insight.effect' },
      label: { args: {}, key: 'demo.insight.part' },
      size: 2048,
    },
  ],
  section: 'tool',
  size: 0,
  summary: { args: {}, key: 'demo.insight.summary' },
  title: { args: {}, key: 'demo.insight.title' },
};

const requested: CoreAction = { type: 'overview-requested' };

const loaded = (overview: Overview): CoreAction => ({ overview, type: 'overview-loaded' });

const LIMITED: Coverage = {
  notEntered: [{ access: 'denied', capability: { kind: 'all-files' } }],
  unreadable: [],
};

const NOTHING: Sizes = { allocated: 0, completeness: 'complete', logical: 0, reclaimable: 0 };

const PICKED: CoreAction = { category: 'demo.caches', type: 'toggle-category' };

const changed = (key: string, value: SettingValue): CoreAction => ({ key, type: 'setting-changed', value });

const SETTINGS: SettingsView = {
  file: 'loaded',
  problems: [
    { key: 'demo.count', kind: 'out-of-range', max: 50, min: 1 },
    { key: 'demo.enabled', kind: 'wrong-type' },
  ],
  settings: [
    {
      default: { kind: 'switch', value: true },
      effect: 'next-scan',
      group: 'module',
      key: 'demo.enabled',
      kind: { kind: 'switch' },
    },
    {
      default: { kind: 'number', value: 8 },
      effect: 'next-scan',
      group: 'module',
      key: 'demo.count',
      kind: { kind: 'number', max: 50, min: 1, unit: null },
    },
  ],
  values: { 'demo.count': { kind: 'number', value: 8 }, 'demo.enabled': { kind: 'switch', value: true } },
};

describe('reduce', () => {
  describe('negative cases', () => {
    it('no settings were opened for Full Disk Access before the press', () => {
      expect(run([]).fullDiskSettingsOpened).toBe(false);
    });

    it('a setting-changed event for another key keeps the selection', () => {
      const state = run([PICKED, changed('demo.count', { kind: 'number', value: 3 })]);

      expect(state.selection).not.toBe(NOTHING_SELECTED);
    });

    it('a setting outside the ignore lists keeps the count of ignore changes', () => {
      const state = run([changed('demo.count', { kind: 'number', value: 3 })]);

      expect(state.ignoreChanges).toBe(0);
    });

    it('a new scan clears the left-outs', () => {
      const state = run([started, moduleDone, { modules: ['demo'], scan: 2, type: 'scan-started' }]);

      expect(state.modules).toStrictEqual([]);
    });

    it('an insight of another scan is ignored', () => {
      const state = run([started, { ...moduleDone, insights: [INSIGHT], scan: 2 }]);

      expect(state.modules).toStrictEqual([]);
      expect(JSON.stringify(state)).not.toContain(JSON.stringify(INSIGHT));
    });

    it('a left-out of another scan is ignored', () => {
      const state = run([started, { ...moduleDone, scan: 2 }]);

      expect(state.modules).toStrictEqual([]);
    });

    it('a findings batch does not grow the state', () => {
      const once = run([started, FIRST_BATCH]);

      const state = run(
        Array.from({ length: 1000 }, (): CoreAction => FIRST_BATCH),
        once,
      );

      expect(state).toBe(once);
      expect(JSON.stringify(state)).not.toContain('editor-cache');
    });

    it('an event of another scan does not mark the overview stale', () => {
      const state = run([
        started,
        { findings: [...DEMO_FINDINGS], scan: 2, type: 'findings-added' },
        { insights: [], leftOut: [], module: 'demo', outcome: { kind: 'completed' }, scan: 2, type: 'module-finished' },
        { kind: { kind: 'full' }, outcome: { kind: 'completed' }, scan: 2, type: 'scan-finished' },
      ]);

      expect(state.stale).toBe(false);
      expect(state.modules).toEqual([]);
      expect(state.status).toEqual({ scan: 1, state: 'scanning' });
    });

    it('ignores the insights of another scan', () => {
      const once = run([started, moduleDone]);

      expect(run([{ insights: [INSIGHT], module: 'demo', scan: 2, type: 'insights-changed' }], once)).toBe(once);
    });

    it('a scan learned of from an overview only has no module list', () => {
      expect(run([loaded(scanning(4))]).scanModules).toBeNull();
    });

    it('an overview of an older scan is ignored', () => {
      const finished = run([...DEMO_SCAN, requested]);

      expect(run([loaded({ ...DEMO_OVERVIEW, lastScan: null })], finished)).toBe(finished);
      expect(
        run([{ modules: ['demo'], scan: 2, type: 'scan-started' }, loaded(DEMO_OVERVIEW)], finished).overview,
      ).toBeNull();
    });

    it('keeps the overview stale when an event comes after the request', () => {
      const state = run([started, FIRST_BATCH, requested, FIRST_BATCH]);

      expect(state.stale).toBe(true);
    });

    it('keeps findings counted when the scan is cancelled and marks it partial', () => {
      const state = run([
        started,
        FIRST_BATCH,
        { insights: [], leftOut: [], module: 'demo', outcome: { kind: 'cancelled' }, scan: 1, type: 'module-finished' },
        { kind: { kind: 'full' }, outcome: { kind: 'partial' }, scan: 1, type: 'scan-finished' },
        requested,
        loaded({
          ...DEMO_OVERVIEW,
          lastScan: {
            coverage: FULL_COVERAGE,
            finished: 1,
            kind: { kind: 'full' },
            outcome: { kind: 'partial' },
            scan: 1,
            settingsChanged: false,
            stats: noStats,
          },
        }),
      ]);

      expect(state.overview?.totals).toEqual(DEMO_OVERVIEW.totals);
      expect(state.outcome).toEqual({ kind: 'partial' });
      expect(state.modules).toEqual([{ insights: [], leftOut: [], module: 'demo', outcome: { kind: 'cancelled' } }]);
      expect(state.status).toEqual({ state: 'idle' });
    });

    it('a new scan forgets the growth, the suggestions and what the last scan could not remove', () => {
      const sizes: Sizes = { allocated: 4096, completeness: 'partial', logical: 4096, reclaimable: 4096 };
      const last: Overview = {
        ...DEMO_OVERVIEW,
        growth: { categories: [], cleaned: 4096, largest: [], macos: null, more: 0, since: 1 },
        suggestions: [{ lines: 3, notable: 2, section: 'step', sizes }],
        suggestionsMinSize: 10_000_000,
        suggestionsTotal: { lines: 3, notable: 2, sizes },
        unremovable: [{ count: 1, removability: 'locked', sizes }],
      };

      const { overview } = run([...DEMO_SCAN, loaded(last), { modules: ['demo'], scan: 2, type: 'scan-started' }]);

      expect(overview?.growth).toBeNull();
      expect(overview?.suggestions).toStrictEqual([]);
      expect(overview?.suggestionsTotal).toStrictEqual({ lines: 0, notable: 0, sizes: NOTHING });
      expect(overview?.unremovable).toStrictEqual([]);
      // The threshold is the setting's, not the scan's.
      expect(overview?.suggestionsMinSize).toBe(10_000_000);
    });

    it('keeps a failure until the next scan starts', () => {
      const failed = run([{ failure: { kind: 'unreachable' }, type: 'command-failed' }]);

      expect(failed.failure).toEqual({ kind: 'unreachable' });
      expect(run([started], failed).failure).toBeNull();
    });

    it('keeps a scan the events started when a stale idle overview arrives', () => {
      const state = run([started, loaded(IDLE)]);

      expect(state.status).toEqual({ scan: 1, state: 'scanning' });
      expect(state.scan).toBe(1);
    });

    it('keeps a scan the events finished when a stale overview says it still runs', () => {
      const state = run([
        { bytes: 2048, entries: 10, expected: null, scan: 4, type: 'scan-progress' },
        { kind: { kind: 'full' }, outcome: { kind: 'completed' }, scan: 4, type: 'scan-finished' },
        loaded(scanning(4)),
      ]);

      expect(state.status).toEqual({ state: 'idle' });
      expect(state.overview).toBeNull();
    });

    it('keeps the scan of the events when the overview reports an older one', () => {
      const state = run([{ modules: ['demo'], scan: 5, type: 'scan-started' }, loaded(scanning(4))]);

      expect(state.status).toEqual({ scan: 5, state: 'scanning' });
      expect(state.scan).toBe(5);
    });

    it('leaves the state as it is for a coverage and a request of a fresh overview', () => {
      const state = run([{ coverage: FULL_COVERAGE, scan: 1, type: 'scan-coverage' }, requested]);

      expect(state).toBe(INITIAL_STATE);
    });

    it.each<Event>([
      { cleanup: 1, done: 1, items: [{ finding: 1, index: 0, outcome: { kind: 'moved' } }], type: 'cleanup-items' },
      {
        cleanup: 1,
        report: {
          counts: {
            deleted: 0,
            emptied: 0,
            failed: 0,
            moved: 1,
            notReached: 0,
            partly: 0,
            skipped: 0,
            toolDone: 0,
            unknown: 0,
          },
          deleted: NOTHING,
          ended: 'completed',
          measured: null,
          method: 'trash',
          moved: NOTHING,
        },
        type: 'cleanup-finished',
      },
    ])('leaves the state as it is for a $type event of a cleanup it does not follow', (event) => {
      expect(run([event])).toBe(INITIAL_STATE);
    });

    it('an access-changed event does not touch the findings', () => {
      const before = run([started, FIRST_BATCH, { coverage: LIMITED, scan: 1, type: 'scan-coverage' }]);
      const after = run([{ status: allFiles('granted'), type: 'access-changed' }], before);

      expect(after).toEqual({ ...before, access: allFiles('granted') });
    });

    it('scan started forgets how far the measure of the apps got', () => {
      const state = run([{ done: 3, total: 12, type: 'apps-measuring' }, started]);

      expect(state.appsMeasuring).toBeNull();
    });

    it('scan started clears the coverage', () => {
      const state = run([started, { coverage: LIMITED, scan: 1, type: 'scan-coverage' }, { ...started, scan: 2 }]);

      expect(state.coverage).toBeNull();
    });

    it('keeps the coverage of the followed scan when a later overview carries another', () => {
      const lastScan = { ...DEMO_OVERVIEW.lastScan, coverage: FULL_COVERAGE } as NonNullable<Overview['lastScan']>;
      const state = run([
        started,
        { coverage: LIMITED, scan: 1, type: 'scan-coverage' },
        loaded({ ...DEMO_OVERVIEW, lastScan }),
      ]);

      expect(state.coverage).toEqual(LIMITED);
    });

    it('a coverage of another scan is ignored', () => {
      const state = run([started, { coverage: LIMITED, scan: 2, type: 'scan-coverage' }]);

      expect(state.coverage).toBeNull();
    });

    it('an access status answered after an access-changed event does not undo it', () => {
      const state = run([
        { status: allFiles('granted'), type: 'access-changed' },
        { status: allFiles('denied'), type: 'access-loaded' },
      ]);

      expect(state.access).toEqual(allFiles('granted'));
    });

    it('no demo plays until the player says it started', () => {
      expect(INITIAL_STATE.demo).toBe(false);
      expect(run([started, moduleDone]).demo).toBe(false);
    });

    it('a demo started again changes nothing', () => {
      const playing = run([{ type: 'demo-started' }]);

      expect(run([{ type: 'demo-started' }], playing)).toBe(playing);
    });

    it('a settings view answered again does not undo the changes since the first', () => {
      const first = run([
        { settings: SETTINGS, type: 'settings-loaded' },
        changed('demo.count', { kind: 'number', value: 3 }),
      ]);

      expect(run([{ settings: SETTINGS, type: 'settings-loaded' }], first)).toBe(first);
    });
  });

  describe('positive cases', () => {
    it('keeps that settings were opened for Full Disk Access, a scan does not forget it', () => {
      const state = run([{ type: 'full-disk-settings-opened' }, ...DEMO_SCAN]);

      expect(state.fullDiskSettingsOpened).toBe(true);
    });

    it('keeps that a demo plays once the player started it', () => {
      expect(run([{ type: 'demo-started' }]).demo).toBe(true);
    });

    it('keeps how far the measure of the apps got, the last told', () => {
      const state = run([
        { done: 0, total: 12, type: 'apps-measuring' },
        { done: 5, total: 12, type: 'apps-measuring' },
      ]);

      expect(state.appsMeasuring).toStrictEqual({ done: 5, total: 12 });
    });

    it('keeps the left-outs of a finished module', () => {
      const state = run([started, moduleDone]);

      expect(state.modules).toStrictEqual([
        { insights: [], leftOut: [DEMO_LEFT_OUT], module: 'demo', outcome: { kind: 'completed' } },
      ]);
    });

    it("keeps a finished module's insights", () => {
      const state = run([started, { ...moduleDone, insights: [INSIGHT] }]);

      expect(state.modules).toStrictEqual([
        { insights: [INSIGHT], leftOut: [DEMO_LEFT_OUT], module: 'demo', outcome: { kind: 'completed' } },
      ]);
    });

    it("replaces a module's insights and keeps its left-outs", () => {
      const state = run([
        started,
        { ...moduleDone, insights: [INSIGHT] },
        requested,
        { insights: [], module: 'demo', scan: 1, type: 'insights-changed' },
      ]);

      expect(state.modules).toStrictEqual([
        { insights: [], leftOut: [DEMO_LEFT_OUT], module: 'demo', outcome: { kind: 'completed' } },
      ]);
      expect(state.stale).toBe(true);
    });

    it("adds the system's entry for its holders", () => {
      const holder: Insight = { ...INSIGHT, identity: 'swap', parts: [], section: 'holder', size: 4096 };

      const state = run([
        started,
        moduleDone,
        { insights: [holder], module: 'core', scan: 1, type: 'insights-changed' },
      ]);

      expect(state.modules).toStrictEqual([
        { insights: [], leftOut: [DEMO_LEFT_OUT], module: 'demo', outcome: { kind: 'completed' } },
        { insights: [holder], leftOut: [], module: 'core', outcome: { kind: 'completed' } },
      ]);
    });

    it('findings, a module and the end of the scan mark the overview stale', () => {
      expect(run([started, FIRST_BATCH]).stale).toBe(true);
      expect(
        run([
          started,
          {
            insights: [],
            leftOut: [],
            module: 'demo',
            outcome: { kind: 'completed' },
            scan: 1,
            type: 'module-finished',
          },
        ]).stale,
      ).toBe(true);
      expect(
        run([started, { kind: { kind: 'full' }, outcome: { kind: 'completed' }, scan: 1, type: 'scan-finished' }])
          .stale,
      ).toBe(true);
    });

    it('a request clears the stale mark', () => {
      expect(run([started, FIRST_BATCH, requested]).stale).toBe(false);
    });

    it('keeps the overview of the finished scan', () => {
      const state = run([...DEMO_SCAN, requested, loaded(DEMO_OVERVIEW)]);

      expect(state.overview).toBe(DEMO_OVERVIEW);
      expect(state.stale).toBe(false);
      expect(state.outcome).toEqual({ kind: 'completed' });
      expect(state.modules).toEqual([
        { insights: [], leftOut: [DEMO_LEFT_OUT], module: 'demo', outcome: { kind: 'completed' } },
      ]);
    });

    it('keeps the totals counted so far during a scan', () => {
      const sofar: Overview = { ...DEMO_OVERVIEW, status: { scan: 1, state: 'scanning' } };

      const state = run([started, FIRST_BATCH, requested, loaded(sofar)]);

      expect(state.overview).toBe(sofar);
      expect(state.status).toEqual({ scan: 1, state: 'scanning' });
    });

    it('starts a new scan from nothing but the last scan', () => {
      const state = run([...DEMO_SCAN, loaded(DEMO_OVERVIEW), { modules: ['demo'], scan: 2, type: 'scan-started' }]);

      expect(state.overview).toEqual({
        ...DEMO_OVERVIEW,
        found: { allocated: 0, completeness: 'complete', logical: 0, reclaimable: 0 },
        status: { scan: 2, state: 'scanning' },
        totals: [],
      });
      expect(state.stale).toBe(false);
      expect(state.outcome).toBeNull();
      expect(state.scan).toBe(2);
    });

    it('keeps the modules a scan runs, as its scan-started listed them', () => {
      const state = run([...DEMO_SCAN, { modules: ['logs'], scan: 2, type: 'scan-started' }]);

      expect(run([started]).scanModules).toStrictEqual(['demo']);
      expect(state.scanModules).toStrictEqual(['logs']);
    });

    it('keeps the progress, the dictionary and the state of the engine', () => {
      const state = run([
        { dictionary: DEMO_DICTIONARY, type: 'dictionary-loaded' },
        loaded(scanning(4)),
        { bytes: 2048, entries: 10, expected: null, scan: 4, type: 'scan-progress' },
      ]);

      expect(state.dictionary).toBe(DEMO_DICTIONARY);
      expect(state.scan).toBe(4);
      expect(state.progress).toEqual({ bytes: 2048, entries: 10, expected: null });
      const cleaning = run([loaded({ ...IDLE, status: { cleanup: 3, state: 'cleaning' } })]);
      expect(cleaning.status).toEqual({ cleanup: 3, state: 'cleaning' });
    });

    it('keeps the bytes and the estimate of a progress', () => {
      const state = run([
        loaded(scanning(4)),
        { bytes: 1024, entries: 5, expected: null, scan: 4, type: 'scan-progress' },
        { bytes: 2048, entries: 10, expected: 8192, scan: 4, type: 'scan-progress' },
      ]);

      expect(state.progress).toEqual({ bytes: 2048, entries: 10, expected: 8192 });
    });

    it('keeps the settings view and the access status the core answered', () => {
      const state = run([
        { settings: SETTINGS, type: 'settings-loaded' },
        { status: allFiles('denied'), type: 'access-loaded' },
      ]);

      expect(state.settings).toBe(SETTINGS);
      expect(state.access).toEqual(allFiles('denied'));
    });

    it('a setting-changed event replaces its value and clears its problem', () => {
      const state = run([
        { settings: SETTINGS, type: 'settings-loaded' },
        changed('demo.count', { kind: 'number', value: 3 }),
      ]);

      expect(state.settings?.values['demo.count']).toEqual({ kind: 'number', value: 3 });
      expect(state.settings?.values['demo.enabled']).toEqual({ kind: 'switch', value: true });
      expect(state.settings?.problems).toEqual([{ key: 'demo.enabled', kind: 'wrong-type' }]);
    });

    it('a setting-changed event of an ignore list drops the selection', () => {
      const state = run([PICKED, changed('core.ignore.modules', { kind: 'ids', value: ['demo'] })]);

      expect(state.selection).toBe(NOTHING_SELECTED);
    });

    it('a change of an ignore list counts one ignore change and clears the selection', () => {
      const state = run([PICKED, changed('core.ignore.items', { kind: 'ids', value: ['a'] })]);

      expect(state.ignoreChanges).toBe(1);
      expect(state.selection).toBe(NOTHING_SELECTED);
    });

    it('a setting-changed event asks for the overview again, even before the settings arrived', () => {
      const state = run([changed('core.ignore.categories', { kind: 'ids', value: ['demo.caches'] })]);

      expect(state.stale).toBe(true);
      expect(state.settings).toBeNull();
    });

    it('a change of the smallest suggestion asks for the overview again', () => {
      const state = run([
        loaded(DEMO_OVERVIEW),
        changed('core.suggestions.min-size', { kind: 'choice', value: '1-gb' }),
      ]);

      expect(state.stale).toBe(true);
    });

    it('scan coverage sets the coverage', () => {
      const state = run([started, { coverage: LIMITED, scan: 1, type: 'scan-coverage' }]);

      expect(state.coverage).toEqual(LIMITED);
    });

    it('an overview of a scan the window did not follow brings its coverage', () => {
      const lastScan = { ...DEMO_OVERVIEW.lastScan, coverage: LIMITED } as NonNullable<Overview['lastScan']>;
      const state = run([loaded({ ...DEMO_OVERVIEW, lastScan })]);

      expect(state.coverage).toEqual(LIMITED);
    });

    it('the answer of the first-run check replaces the access status', () => {
      const state = run([
        { status: allFiles('denied'), type: 'access-loaded' },
        { status: allFiles('granted'), type: 'access-checked' },
      ]);

      expect(state.access).toEqual(allFiles('granted'));
    });

    it('an access-changed event replaces the access status', () => {
      const state = run([
        { status: allFiles('denied'), type: 'access-loaded' },
        { status: allFiles('granted'), type: 'access-changed' },
      ]);

      expect(state.access).toEqual(allFiles('granted'));
    });

    it('follows the scan an overview reports after a reload during that scan', () => {
      const state = run([
        { bytes: 1024, entries: 5, expected: 4096, scan: 4, type: 'scan-progress' },
        loaded(scanning(4)),
        { findings: DEMO_FINDINGS.slice(0, 1).map((finding) => ({ ...finding })), scan: 4, type: 'findings-added' },
        { kind: { kind: 'full' }, outcome: { kind: 'completed' }, scan: 4, type: 'scan-finished' },
      ]);

      expect(state.scan).toBe(4);
      expect(state.stale).toBe(true);
      expect(state.status).toEqual({ state: 'idle' });
      expect(state.outcome).toEqual({ kind: 'completed' });
    });

    it('a finished cleanup marks the overview stale', () => {
      const events = cleanupEventsOf(DEMO_PLAN, MOVED_REPORT);
      // No `findings-removed`: every item may have failed half way, or an uninstall removed no finding.
      const running = run([
        loaded(DEMO_OVERVIEW),
        { origin: 'selection', type: 'cleanup-preparing' },
        { plan: DEMO_PLAN, type: 'cleanup-prepared' },
        { method: 'trash', type: 'cleanup-confirming' },
        { cleanup: 1, type: 'cleanup-confirmed' },
        events.started,
        ...events.items,
      ]);

      expect(running.stale).toBe(false);
      expect(reduce(running, events.finished).stale).toBe(true);
    });

    it('a put back marks the overview stale', () => {
      const state = run([...DEMO_SCAN, loaded(DEMO_OVERVIEW), { type: 'overview-requested' }]);

      expect(state.stale).toBe(false);
      expect(reduce(state, { type: 'cleanups-changed' }).stale).toBe(true);
    });

    it('a loaded map is kept', () => {
      const state = run([{ storageMap: SAMPLE_STORAGE_MAP, type: 'storage-map-loaded' }]);

      expect(state.storageMap).toBe(SAMPLE_STORAGE_MAP);
      expect(reduce(state, { storageMap: { ...SAMPLE_STORAGE_MAP }, type: 'storage-map-loaded' })).toBe(state);
    });

    it('a new scan keeps the last map until its first answer', () => {
      const loadedMap: CoreAction = { storageMap: SAMPLE_STORAGE_MAP, type: 'storage-map-loaded' };
      const scanningMap = { ...SAMPLE_STORAGE_MAP, phase: { kind: 'scanning' } } as const;

      const afterStart = run([loadedMap, started]);
      const afterAnswer = reduce(afterStart, { storageMap: scanningMap, type: 'storage-map-loaded' });

      expect(afterStart.storageMap).toBe(SAMPLE_STORAGE_MAP);
      expect(afterAnswer.storageMap).toBe(scanningMap);
    });
  });
});
