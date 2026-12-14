import type {
  Dictionary,
  Event,
  Finding,
  Insight,
  LeftOutCount,
  ModuleInfo,
  Overview,
  Sizes,
  SuggestionsTotal,
  SuggestionTotal,
  TextArg,
} from '../ipc/bindings.generated';
import type { CoreState } from '../state/reduce';

import coreTexts from '../../../../crates/core/locales/en.json' with { type: 'json' };
import userDataTexts from '../../../../modules/user-data/locales/en.json' with { type: 'json' };
import { APP_CACHES, APP_CACHES_DICTIONARY, APP_CACHES_MODULES } from './app-caches-scan';
import { FULL_COVERAGE } from './demo-scan';
import { DOCKER_DICTIONARY, DOCKER_MODULES, ORBSTACK_INSIGHT } from './docker-scan';
import { adminCount, leftOutEntry, needsStepCount, recentCount } from './left-out';
import { TEMP_DICTIONARY, TEMP_MODULES } from './temp-scan';
import { XCODE_FINDINGS, XCODE_LEFT_OUT, XCODE_OVERVIEW } from './xcode-scan';

// A scan with something in every section of Suggestions, as the core streams and counts it: Xcode's findings offered
// on Clean up; an open app's cache left out for a step (Quit Slack); OrbStack's insight (a tool); a temporary item
// held back by time with its finding at High, and thousands of recent items left out; a system item only an
// administrator can remove and a locked one; the Photos library and the swap as holders. The overview's
// `suggestions` are the core's sums of exactly these. The texts are the modules' own and the core's, read from their
// locale files. Shared by the Suggestions tests (and stories) and the e2e mock.

const MB = 1_000_000;
const GB = 1_000 * MB;

const sized = (bytes: number): Sizes => ({
  allocated: bytes,
  completeness: 'complete',
  logical: bytes,
  reclaimable: bytes,
});

const text = (value: string): TextArg => ({ kind: 'text', value });
const key = (name: string): { args: Record<string, never>; key: string } => ({ args: {}, key: name });

const CACHES = '/Users/someone/Library/Caches';
const USER_TEMP = '/private/var/folders/ab/c1d2e3f4g5h6/T';

// A temporary item as the temp module offers one, unchanged for nine days.
const tempFinding = (id: number, name: string, bytes: number): Finding => ({
  category: 'temp.old-files',
  danger: 'safe',
  id,
  key: { identity: `user-temp/${name}`, module: 'temp' },
  module: 'temp',
  reason: { args: { days: { kind: 'count', value: 9 } }, key: 'temp.finding.reason-user' },
  removability: 'removable',
  removal: { kind: 'move-to-trash', value: `${USER_TEMP}/${name}` },
  sizes: sized(bytes),
  subject: { kind: 'path', value: `${USER_TEMP}/${name}` },
  title: { args: { name: text(name) }, key: 'temp.finding.title' },
});

// A temporary item changed lately: held back, offered only when picked, and then at High; its reason is the module's
// left-out text.
export const heldFinding = (id: number, name: string, bytes: number): Finding => ({
  ...tempFinding(id, name, bytes),
  danger: 'high',
  hold: 'recent',
  reason: key('temp.left-out.recent'),
});

export const HELD_FINDING: Finding = heldFinding(901, 'held-build-cache', 420 * MB);

// The user locked it in Finder: Fresher cannot remove it.
export const LOCKED_FINDING: Finding = { ...tempFinding(902, 'locked-export', 120 * MB), removability: 'locked' };

export const SUGGESTIONS_FINDINGS: readonly Finding[] = [...XCODE_FINDINGS, HELD_FINDING, LOCKED_FINDING];

// An open app's cache of `bytes` waits for the user to quit the app; the engine titles the step with its size.
export const quitStep = (app: string, folder: string, bytes: number): LeftOutCount => ({
  ...needsStepCount(APP_CACHES, 'app-caches.left-out.app-open', sized(bytes), [
    leftOutEntry({ args: { app: text(app) }, key: 'app-caches.title.own' }, `${CACHES}/${folder}`, sized(bytes)),
  ]),
  step: {
    args: { size: { kind: 'size', value: bytes }, subject: text(app) },
    key: 'app-caches.left-out.app-open.step',
  },
  subject: app,
});

// Slack is open.
export const STEP_COUNT: LeftOutCount = quitStep('Slack', 'com.tinyspeck.slackmacgap', 620 * MB);

// Thousands of items changed lately (the two largest listed), and three of the system's only an administrator removes.
export const RECENT_COUNT = recentCount(
  'temp.old-files',
  'temp.left-out.recent',
  sized(790 * MB),
  [
    leftOutEntry({ args: { name: text('item-1') }, key: 'temp.finding.title' }, `${USER_TEMP}/item-1`, sized(60 * MB)),
    leftOutEntry({ args: { name: text('item-2') }, key: 'temp.finding.title' }, `${USER_TEMP}/item-2`, sized(55 * MB)),
  ],
  4_712,
);

// Another category's items changed lately, `bytes` in all.
export const recentOf = (category: string, bytes: number): LeftOutCount =>
  recentCount(category, 'temp.left-out.recent', sized(bytes), [], 2);

const ADMIN_COUNT = adminCount('temp.old-files', 'temp.left-out.system', 3, sized(35 * MB));

// The Photos library as the user-data module describes it: 42 GB, made smaller in Photos' settings.
export const PHOTOS_INSIGHT: Insight = {
  figures: [{ label: key('user-data.figure.size'), size: 42 * GB }],
  identity: 'photos-library',
  notes: [],
  parts: [],
  place: key('user-data.photos-library.place'),
  section: 'holder',
  size: 42 * GB,
  summary: key('user-data.photos-library.summary'),
  title: key('user-data.photos-library.title'),
};

// The swap as the core describes it after the modules: 4 GB, given back by a restart.
export const SWAP_INSIGHT: Insight = {
  figures: [{ label: key('core.holder.figure.size'), size: 4 * GB }],
  identity: 'swap',
  notes: [],
  parts: [],
  place: key('core.holder.swap.place'),
  section: 'holder',
  size: 4 * GB,
  summary: key('core.holder.swap.summary'),
  title: key('core.holder.swap.title'),
};

// `get_modules`: Xcode's and docker's, the app caches, the temporary files and the user's data (no category).
export const SUGGESTIONS_MODULES: readonly ModuleInfo[] = [
  ...DOCKER_MODULES,
  ...APP_CACHES_MODULES,
  ...TEMP_MODULES,
  { categories: [], choices: [], group: 'files', id: 'user-data', settings: ['user-data.enabled'] },
];

// What each module left out and described, as the store keeps it after the scan (`CoreState.modules`).
export const SUGGESTIONS_MODULE_STATES: CoreState['modules'] = [
  { insights: [], leftOut: [...XCODE_LEFT_OUT], module: 'xcode', outcome: { kind: 'completed' } },
  { insights: [ORBSTACK_INSIGHT], leftOut: [], module: 'docker', outcome: { kind: 'completed' } },
  { insights: [], leftOut: [STEP_COUNT], module: 'app-caches', outcome: { kind: 'completed' } },
  { insights: [], leftOut: [RECENT_COUNT, ADMIN_COUNT], module: 'temp', outcome: { kind: 'completed' } },
  { insights: [PHOTOS_INSIGHT], leftOut: [], module: 'user-data', outcome: { kind: 'completed' } },
  { insights: [SWAP_INSIGHT], leftOut: [], module: 'core', outcome: { kind: 'completed' } },
];

const moduleFinished = ({ insights, leftOut, module, outcome }: CoreState['modules'][number]): Event => ({
  insights: [...insights],
  leftOut: [...leftOut],
  module,
  outcome,
  scan: 1,
  type: 'module-finished',
});

export const SUGGESTIONS_SCAN: readonly Event[] = [
  { modules: ['xcode', 'docker', 'app-caches', 'temp', 'user-data'], scan: 1, type: 'scan-started' },
  { findings: [...SUGGESTIONS_FINDINGS], scan: 1, type: 'findings-added' },
  ...SUGGESTIONS_MODULE_STATES.filter(({ module }) => module !== 'core').map(moduleFinished),
  { insights: [SWAP_INSIGHT], module: 'core', scan: 1, type: 'insights-changed' },
  { coverage: FULL_COVERAGE, scan: 1, type: 'scan-coverage' },
  { kind: { kind: 'full' }, outcome: { kind: 'completed' }, scan: 1, type: 'scan-finished' },
];

// The core's sums, in section order: a step (Slack's cache), a tool (OrbStack, its disk file), held back (the held
// finding and the recent count), only you (needs an administrator, locked) and two holders (Photos, swap).
export const SUGGESTION_TOTALS: readonly SuggestionTotal[] = [
  { lines: 1, notable: 1, section: 'step', sizes: sized(620 * MB) },
  { lines: 1, notable: 1, section: 'tool', sizes: sized(ORBSTACK_INSIGHT.size) },
  { lines: 2, notable: 2, section: 'held-back', sizes: sized(1_210 * MB) },
  { lines: 2, notable: 2, section: 'only-you', sizes: sized(155 * MB) },
  { lines: 2, notable: 2, section: 'holder', sizes: sized(46 * GB) },
];

// Every section together, as the core adds them: 8 lines, 47.99 GB.
export const SUGGESTIONS_TOTAL: SuggestionsTotal = {
  lines: 8,
  notable: 8,
  sizes: sized(620 * MB + ORBSTACK_INSIGHT.size + 1_210 * MB + 155 * MB + 46 * GB),
};

export const SUGGESTIONS_OVERVIEW: Overview = {
  ...XCODE_OVERVIEW,
  suggestions: [...SUGGESTION_TOTALS],
  suggestionsTotal: SUGGESTIONS_TOTAL,
  unremovable: [{ count: 1, removability: 'locked', sizes: sized(120 * MB) }],
};

// The same sections when nothing in them reaches the threshold: lines are left, and none is worth a look.
export const SMALL_TOTALS: readonly SuggestionTotal[] = [
  { lines: 4, notable: 0, section: 'step', sizes: sized(60 * MB) },
  { lines: 9, notable: 0, section: 'held-back', sizes: sized(140 * MB) },
];
export const SMALL_TOTAL: SuggestionsTotal = { lines: 13, notable: 0, sizes: sized(200 * MB) };

// The same scan with nothing to suggest: Xcode's findings only.
export const NOTHING_SUGGESTED_OVERVIEW: Overview = { ...XCODE_OVERVIEW, suggestions: [] };

// The core's holder and removability texts beside the modules'.
const coreHolders: Dictionary = Object.fromEntries(
  Object.entries(coreTexts).filter(
    ([name]) => name.startsWith('core.holder.') || name.startsWith('core.removability.'),
  ),
);

export const SUGGESTIONS_DICTIONARY: Dictionary = {
  ...DOCKER_DICTIONARY,
  ...APP_CACHES_DICTIONARY,
  ...TEMP_DICTIONARY,
  ...userDataTexts,
  ...coreHolders,
};
