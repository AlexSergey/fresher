import type { Failure } from '../ipc';
import type {
  AccessStatus,
  ByteSize,
  Coverage,
  Dictionary,
  EngineStatus,
  Event,
  FindingId,
  Insight,
  LeftOutCount,
  ModuleId,
  ModuleOutcome,
  Overview,
  ScanId,
  ScanOutcome,
  SettingsView,
  StorageMap,
} from '../ipc/bindings.generated';

import { NO_SIZES } from '../product/sum-sizes';
import { type AgreementAction, type AgreementState, NO_AGREEMENT, reduceAgreement } from './agreement';
import { type CleanupAction, type CleanupState, NO_CLEANUP, reduceCleanup } from './cleanup';
import { type OnboardingAction, type OnboardingState, reduceOnboarding } from './onboarding';
import { NOTHING_SELECTED, reduceSelection, type Selection, type SelectionAction, withoutRemoved } from './selection';

// What happened to the UI itself: answers of commands and what the user picked, next to the core's events.
export type CoreAction =
  | AgreementAction
  | CleanupAction
  | Event
  | OnboardingAction
  | SelectionAction
  | { readonly dictionary: Dictionary; readonly type: 'dictionary-loaded' }
  | { readonly failure: Failure; readonly type: 'command-failed' }
  | { readonly overview: Overview; readonly type: 'overview-loaded' }
  | { readonly settings: SettingsView; readonly type: 'settings-loaded' }
  // The first-run screen's Check again answered: the core's status as it checked it now.
  | { readonly status: AccessStatus; readonly type: 'access-checked' }
  | { readonly status: AccessStatus; readonly type: 'access-loaded' }
  | { readonly storageMap: StorageMap; readonly type: 'storage-map-loaded' }
  // Items of a cleanup were put back: what was cleaned since an earlier scan is counted again.
  | { readonly type: 'cleanups-changed' }
  // The demo player (demo/start.ts) began to play a scenario.
  | { readonly type: 'demo-started' }
  // "Open System Settings" was pressed for Full Disk Access.
  | { readonly type: 'full-disk-settings-opened' }
  | { readonly type: 'overview-requested' }
  // The quit question was answered, either way.
  | { readonly type: 'quit-answered' };

// What the UI knows of the core: the scan whose events it follows, what they told, and the core's totals. No finding
// is kept: the lists ask the core for pages (state/findings.ts), so the memory does not grow with the scan.
export type CoreState = {
  // The permissions the app has, as `get_access_status` answered and `access-changed` events keep them.
  readonly access: AccessStatus | null;
  // The agreement the first cleanup asks for, and the cleanup step waiting for it (state/agreement.ts).
  readonly agreement: AgreementState;
  // How far the measure of the apps' bundles for the Apps list got, as the last `apps-measuring` told; `null` before
  // one and once a scan starts.
  readonly appsMeasuring: null | { readonly done: number; readonly total: number };
  // The cleanup from the review screen's button to its result (state/cleanup.ts).
  readonly cleanup: CleanupState;
  // What the result on screen did not see (guarded places, unreadable folders): the followed scan's `scan-coverage`,
  // or the last scan's coverage from the overview when the window did not follow it. `null` while a scan runs or none is known.
  readonly coverage: Coverage | null;
  // A demo plays in a development build: the page renders nothing of its sandbox (the banner, where its Trash is), so
  // a recording shows no private path and the player's check finds none (plan 038).
  readonly demo: boolean;
  readonly dictionary: Dictionary | null;
  readonly failure: Failure | null;
  // Settings were opened for Full Disk Access in this session: "Reopen Fresher" shows beside it, not saved.
  readonly fullDiskSettingsOpened: boolean;
  // How many times an ignore list changed in this session: the finding pages start again (state/findings.ts).
  readonly ignoreChanges: number;
  // The modules that finished in the followed scan, with how, what each left out (counted by the engine) and what
  // each described and does not offer.
  readonly modules: readonly {
    readonly insights: readonly Insight[];
    readonly leftOut: readonly LeftOutCount[];
    readonly module: ModuleId;
    readonly outcome: ModuleOutcome;
  }[];
  // Whether the first-run screen shows (state/onboarding.ts).
  readonly onboarding: OnboardingState;
  readonly outcome: null | ScanOutcome;
  // The totals per category, everything found and the last scan, as `get_overview` answered them.
  readonly overview: null | Overview;
  // The last progress of the scan: what it read, and the entries it will most likely read (`null` when the core cannot tell).
  readonly progress: null | {
    readonly bytes: ByteSize;
    readonly entries: number;
    readonly expected: null | number;
  };
  // The window was closed during a cleanup: the frame asks whether to stop at the item in hand and quit.
  readonly quitAsked: boolean;
  // The findings the last cleanup removed: the finding pages drop them (state/findings.ts).
  readonly removed: null | readonly FindingId[];
  readonly scan: null | ScanId;
  // The modules the followed scan runs, as its `scan-started` listed them (a module switched off is not among them);
  // `null` until a `scan-started` arrived, as for a scan the UI learned of from an overview only.
  readonly scanModules: null | readonly ModuleId[];
  // The newest scan the events told of, and how far it got: what an overview answered later must not undo.
  readonly seen: null | SeenScan;
  // What the user picked for removal in this scan (state/selection.ts); nothing is picked when a scan starts.
  readonly selection: Selection;
  // Every setting and its value, as `get_settings` answered and `setting-changed` events keep them.
  readonly settings: null | SettingsView;
  // The events told of changes the overview does not count yet: the refresher (state/refresh.ts) asks for a new one.
  readonly stale: boolean;
  readonly status: EngineStatus;
  // The storage map as `get_storage_map` last answered: totals per volume, never rows. A new scan keeps it until the
  // first answer of that scan replaces it.
  readonly storageMap: null | StorageMap;
};

type ScanEvent = Extract<Event, { readonly scan: ScanId }>;

type SeenScan = { readonly end: 'finished' | 'running'; readonly scan: ScanId };

export const INITIAL_STATE: CoreState = {
  access: null,
  agreement: NO_AGREEMENT,
  appsMeasuring: null,
  cleanup: NO_CLEANUP,
  coverage: null,
  demo: false,
  dictionary: null,
  failure: null,
  fullDiskSettingsOpened: false,
  ignoreChanges: 0,
  modules: [],
  onboarding: 'loading',
  outcome: null,
  overview: null,
  progress: null,
  quitAsked: false,
  removed: null,
  scan: null,
  scanModules: null,
  seen: null,
  selection: NOTHING_SELECTED,
  settings: null,
  stale: false,
  status: { state: 'idle' },
  storageMap: null,
};

// The overview with nothing of the last scan's findings, as the core counts it when a scan starts: the last scan itself,
// what the ignore lists hold and the threshold stay.
const withoutFindings = (overview: Overview, status: EngineStatus): Overview => ({
  ...overview,
  found: NO_SIZES,
  growth: null,
  status,
  suggestions: [],
  suggestionsTotal: { lines: 0, notable: 0, sizes: NO_SIZES },
  totals: [],
  unremovable: [],
});

// The overview no longer counts everything: unchanged when it already did not, so a batch renders nothing.
const markStale = (state: CoreState): CoreState => (state.stale ? state : { ...state, stale: true });

// Unchanged when it was already set, so nothing renders.
const withFullDiskSettingsOpened = (state: CoreState): CoreState =>
  state.fullDiskSettingsOpened ? state : { ...state, fullDiskSettingsOpened: true };

const withCleanup = (state: CoreState, cleanup: CleanupState): CoreState =>
  cleanup === state.cleanup ? state : { ...state, cleanup };

const withOnboarding = (state: CoreState, onboarding: OnboardingState): CoreState =>
  onboarding === state.onboarding ? state : { ...state, onboarding };

// A finished cleanup's result belongs to the scan and the pick it removed: a new scan or a new pick drops it, so Review
// shows what is picked now and not the last result.
const resultDropped = (cleanup: CleanupState): CleanupState => (cleanup.kind === 'finished' ? NO_CLEANUP : cleanup);

// The core forgets the previous scan's findings when a scan starts: nothing is counted until the next overview.
const startScan = (state: CoreState, event: Extract<Event, { readonly type: 'scan-started' }>): CoreState => {
  const status: EngineStatus = { scan: event.scan, state: 'scanning' };

  return {
    ...state,
    appsMeasuring: null,
    cleanup: resultDropped(state.cleanup),
    coverage: null,
    failure: null,
    modules: [],
    outcome: null,
    overview: state.overview === null ? null : withoutFindings(state.overview, status),
    progress: null,
    scan: event.scan,
    scanModules: event.modules,
    selection: NOTHING_SELECTED,
    stale: false,
    status,
  };
};

// The cleanup is over: what was picked for it is no longer picked; an uninstall picked nothing. The core forgot the
// growth of what it touched and summed what was cleaned again, even when no finding left: the overview is asked for.
const cleanupEnded = (state: CoreState, cleanup: CleanupState): CoreState => {
  if (cleanup === state.cleanup) {
    return state;
  }
  const uninstall = cleanup.kind === 'finished' && cleanup.origin === 'uninstall';

  return markStale({
    ...state,
    cleanup,
    quitAsked: false,
    selection: uninstall ? state.selection : NOTHING_SELECTED,
  });
};

const reduceEvent = (state: CoreState, event: Event): CoreState => {
  // Every event of a scan belongs to one scan: one the UI does not follow is ignored.
  const follows = (scan: ScanId): boolean => scan === state.scan;

  switch (event.type) {
    case 'access-changed':
      return { ...state, access: event.status };
    case 'apps-measuring':
      return { ...state, appsMeasuring: { done: event.done, total: event.total } };
    case 'cleanup-finished':
      return cleanupEnded(state, reduceCleanup(state.cleanup, event));
    case 'cleanup-items':
    case 'cleanup-progress':
    case 'cleanup-started':
      return withCleanup(state, reduceCleanup(state.cleanup, event));
    case 'findings-added':
      return follows(event.scan) ? markStale(state) : state;
    case 'findings-removed':
      // The removed findings leave the lists, the totals and the selection: the overview is asked for again.
      return {
        ...markStale(state),
        removed: event.findings,
        selection: withoutRemoved(state.selection, event.findings),
      };
    case 'insights-changed':
      return follows(event.scan) ? markStale(changeInsights(state, event)) : state;
    case 'module-finished':
      return follows(event.scan)
        ? markStale({
            ...state,
            modules: [
              ...state.modules,
              { insights: event.insights, leftOut: event.leftOut, module: event.module, outcome: event.outcome },
            ],
          })
        : state;
    case 'quit-requested':
      return state.quitAsked ? state : { ...state, quitAsked: true };
    case 'scan-coverage':
      return follows(event.scan) ? { ...state, coverage: event.coverage } : state;
    case 'scan-finished':
      // The overview is always asked for once more at the end, so the last totals are the finished scan's.
      return follows(event.scan) ? markStale({ ...state, outcome: event.outcome, status: { state: 'idle' } }) : state;
    case 'scan-progress':
      return follows(event.scan)
        ? { ...state, progress: { bytes: event.bytes, entries: event.entries, expected: event.expected } }
        : state;
    case 'scan-started':
      return startScan(state, event);
    case 'setting-changed': {
      // A change may hide or show findings (the ignore lists) or mark the last scan: the overview is asked for again.
      const settings = state.settings === null ? null : changeSetting(state.settings, event);

      // The core drops the pending plan when an ignore list changes, so the selection goes with it.
      if (event.key.startsWith('core.ignore.')) {
        return markStale({ ...state, ignoreChanges: state.ignoreChanges + 1, selection: NOTHING_SELECTED, settings });
      }

      return markStale({ ...state, settings });
    }
  }
};

// The insights of one module replaced; a module with no entry yet (the system's holders, module `core`) gets one.
const changeInsights = (
  state: CoreState,
  { insights, module }: Extract<Event, { readonly type: 'insights-changed' }>,
): CoreState => {
  const known = state.modules.some((entry) => entry.module === module);
  const modules = known
    ? state.modules.map((entry) => (entry.module === module ? { ...entry, insights } : entry))
    : [...state.modules, { insights, leftOut: [], module, outcome: { kind: 'completed' } as const }];

  return { ...state, modules };
};

// A stored value's problem is gone once the setting holds a new value.
const changeSetting = (
  settings: SettingsView,
  { key, value }: Extract<Event, { readonly type: 'setting-changed' }>,
): SettingsView => ({
  ...settings,
  problems: settings.problems.filter((problem) => problem.key !== key),
  values: { ...settings.values, [key]: value },
});

const endOf = (event: ScanEvent): SeenScan['end'] => {
  switch (event.type) {
    case 'findings-added':
    case 'findings-removed':
    case 'insights-changed':
    case 'module-finished':
    case 'scan-coverage':
    case 'scan-progress':
    case 'scan-started':
      return 'running';
    case 'scan-finished':
      return 'finished';
  }
};

const see = (seen: null | SeenScan, event: ScanEvent): null | SeenScan => {
  const end = endOf(event);
  const known =
    seen !== null &&
    (seen.scan > event.scan || (seen.scan === event.scan && (seen.end !== 'running' || end === 'running')));

  return known ? seen : { end, scan: event.scan };
};

// The overview is answered after the events, so an event that came before it may be newer than it is: an older
// overview changes nothing, neither the engine's status nor the totals.
const loadOverview = (state: CoreState, overview: Overview): CoreState => {
  const { seen } = state;
  const { status } = overview;

  if (status.state === 'scanning') {
    const outdated =
      seen !== null && (seen.scan > status.scan || (seen.scan === status.scan && seen.end !== 'running'));

    return outdated ? state : { ...state, overview, scan: status.scan, status };
  }

  // A scan the events started is running until its own `scan-finished` arrives; an earlier scan's totals are old.
  const last = overview.lastScan?.scan;
  const outdated = seen !== null && (seen.end === 'running' || last === undefined || last < seen.scan);

  // A result whose `scan-coverage` event this window did not see (it was reloaded) brings its coverage with the overview.
  return outdated
    ? state
    : { ...state, coverage: state.coverage ?? overview.lastScan?.coverage ?? null, overview, status };
};

// The next state: a pure function of the state and one action.
export const reduce = (state: CoreState, action: CoreAction): CoreState => {
  switch (action.type) {
    case 'access-changed':
    case 'apps-measuring':
    case 'cleanup-finished':
    case 'cleanup-items':
    case 'cleanup-progress':
    case 'cleanup-started':
    case 'findings-removed':
    case 'insights-changed':
    case 'quit-requested':
    case 'scan-coverage':
    case 'setting-changed':
      return reduceEvent(state, action);
    case 'access-checked':
      return { ...state, access: action.status };
    case 'access-loaded':
      // An event told of the access before the answer came: the event is newer.
      return state.access === null ? { ...state, access: action.status } : state;
    case 'agreement-asked':
    case 'agreement-dismissed':
    case 'agreement-loaded': {
      const agreement = reduceAgreement(state.agreement, action);

      return agreement === state.agreement ? state : { ...state, agreement };
    }
    case 'choose':
    case 'clear':
    case 'tick-all':
    case 'tick-finding':
    case 'toggle-category':
    case 'toggle-finding':
    case 'untick-all': {
      const selection = reduceSelection(state.selection, action);

      return selection === state.selection ? state : { ...state, cleanup: resultDropped(state.cleanup), selection };
    }
    case 'cleanup-confirmed':
    case 'cleanup-confirming':
    case 'cleanup-dismissed':
    case 'cleanup-prepared':
    case 'cleanup-preparing':
    case 'cleanup-refused':
    case 'cleanup-stopping':
      return withCleanup(state, reduceCleanup(state.cleanup, action));
    case 'cleanups-changed':
      return markStale(state);
    case 'command-failed':
      return { ...state, failure: action.failure };
    case 'demo-started':
      return state.demo ? state : { ...state, demo: true };
    case 'dictionary-loaded':
      return { ...state, dictionary: action.dictionary };
    case 'findings-added':
    case 'module-finished':
    case 'scan-finished':
    case 'scan-progress':
    case 'scan-started': {
      const seen = see(state.seen, action);

      return reduceEvent(seen === state.seen ? state : { ...state, seen }, action);
    }
    case 'full-disk-settings-opened':
      return withFullDiskSettingsOpened(state);
    case 'onboarding-answered':
    case 'onboarding-failed':
    case 'onboarding-loaded':
      return withOnboarding(state, reduceOnboarding(state.onboarding, action));
    case 'overview-loaded':
      return loadOverview(state, action.overview);
    case 'overview-requested':
      // The request counts every event so far; an event after it marks the overview stale again.
      return state.stale ? { ...state, stale: false } : state;
    case 'quit-answered':
      return state.quitAsked ? { ...state, quitAsked: false } : state;
    case 'settings-loaded':
      // The settings are asked for once; the events since keep them, so a later answer is older than they are.
      return state.settings === null ? { ...state, settings: action.settings } : state;
    case 'storage-map-loaded':
      // The map is polled with the overview: an answer equal to the map held changes nothing, so nothing renders.
      return JSON.stringify(state.storageMap) === JSON.stringify(action.storageMap)
        ? state
        : { ...state, storageMap: action.storageMap };
  }
};
