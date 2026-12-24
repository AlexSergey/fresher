import type {
  Dictionary,
  Event,
  Finding,
  LeftOutCount,
  ModuleInfo,
  Overview,
  SettingsView,
  Sizes,
  TextArg,
} from '../ipc/bindings.generated';

import coreTexts from '../../../../crates/core/locales/en.json' with { type: 'json' };
import aiAssistantsTexts from '../../../../modules/ai-assistants/locales/en.json' with { type: 'json' };
import { FULL_COVERAGE, readyCategory, SCRIPTS_DICTIONARY } from './demo-scan';
import { FINDING_DICTIONARY } from './finding-fixtures';
import { leftOutEntry, recentCount } from './left-out';
import { noStats } from './scan-stats';

// A scan of the AI assistants module as the core streams it: two old Claude Code sessions, one of a project that is
// still there and one of a project Fresher did not find, and one session left out (written to recently). The texts are the module's own and the core's, read from their locale
// files. Shared by the unit tests and the e2e mock.

const MB = 1_000_000;

const CATEGORY = 'ai-assistants.sessions';
const PROJECTS = '/Users/demo/.claude/projects';

// Noon UTC, so the date reads the same in every time zone.
const NOV_19_2024 = 1_732_017_600;
const JUN_1_2024 = 1_717_243_200;

const sized = (bytes: number): Sizes => ({
  allocated: bytes,
  completeness: 'complete',
  logical: bytes,
  reclaimable: bytes,
});

const text = (value: string): TextArg => ({ kind: 'text', value });
const date = (value: number): TextArg => ({ kind: 'date', value });

const titleOf = (project: string, when: number): Finding['title'] => ({
  args: { assistant: text('Claude Code'), date: date(when), project: text(project) },
  key: 'ai-assistants.title',
});

const SHOP_FOLDER = `${PROJECTS}/-Users-demo-shop`;
const SHOP_SESSION = `${SHOP_FOLDER}/0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d`;
const GONE_FOLDER = `${PROJECTS}/-Users-gone-proj`;
const GONE_SESSION = `${GONE_FOLDER}/3d4e5f6a-7b8c-4d9e-9f0a-2b3c4d5e6f7a`;

export const AI_ASSISTANTS_FINDINGS: readonly Finding[] = [
  {
    category: CATEGORY,
    danger: 'high',
    id: 1,
    key: { identity: 'claude-code/-Users-demo-shop/0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d', module: 'ai-assistants' },
    module: 'ai-assistants',
    reason: {
      args: { date: date(NOV_19_2024), path: { kind: 'path', value: '/Users/demo/work/shop' } },
      key: 'ai-assistants.reason.found',
    },
    removability: 'removable',
    removal: { kind: 'move-together', value: [`${SHOP_SESSION}.jsonl`, SHOP_SESSION] },
    sizes: sized(220 * MB),
    subject: { kind: 'path', value: `${SHOP_SESSION}.jsonl` },
    title: titleOf('shop', NOV_19_2024),
  },
  {
    category: CATEGORY,
    danger: 'high',
    id: 2,
    key: { identity: 'claude-code/-Users-gone-proj/3d4e5f6a-7b8c-4d9e-9f0a-2b3c4d5e6f7a', module: 'ai-assistants' },
    module: 'ai-assistants',
    reason: {
      args: { assistant: text('Claude Code'), date: date(JUN_1_2024), name: text('-Users-gone-proj') },
      key: 'ai-assistants.reason.not-found',
    },
    removability: 'removable',
    removal: { kind: 'move-to-trash', value: `${GONE_SESSION}.jsonl` },
    sizes: sized(3 * MB),
    subject: { kind: 'path', value: `${GONE_SESSION}.jsonl` },
    title: titleOf('gone-proj', JUN_1_2024),
  },
];

// `get_modules`: the module in the group Development, its one category, its switch and its setting.
export const AI_ASSISTANTS_MODULES: readonly ModuleInfo[] = [
  {
    categories: [readyCategory(CATEGORY, 'high')],
    choices: [],
    group: 'development',
    id: 'ai-assistants',
    settings: ['ai-assistants.enabled', 'ai-assistants.older-than-days'],
  },
];

// What the module recognised and left out: a session written to recently. A session the assistant works on now is
// not reported at all.
export const AI_ASSISTANTS_LEFT_OUT: readonly LeftOutCount[] = [
  recentCount(CATEGORY, 'ai-assistants.left-out.recent', sized(1 * MB), [
    leftOutEntry(titleOf('shop', JUN_1_2024), `${SHOP_FOLDER}/2c3d.jsonl`, sized(1 * MB)),
  ]),
];

export const AI_ASSISTANTS_SCAN: readonly Event[] = [
  { modules: ['ai-assistants'], scan: 1, type: 'scan-started' },
  { findings: [...AI_ASSISTANTS_FINDINGS], scan: 1, type: 'findings-added' },
  {
    insights: [],
    leftOut: [...AI_ASSISTANTS_LEFT_OUT],
    module: 'ai-assistants',
    outcome: { kind: 'completed' },
    scan: 1,
    type: 'module-finished',
  },
  { coverage: FULL_COVERAGE, scan: 1, type: 'scan-coverage' },
  { kind: { kind: 'full' }, outcome: { kind: 'completed' }, scan: 1, type: 'scan-finished' },
];

export const AI_ASSISTANTS_OVERVIEW: Overview = {
  found: sized(223 * MB),
  growth: null,
  hiddenModules: [],
  ignored: { categories: 0, groups: 0, modules: 0, paths: 0 },
  lastScan: {
    coverage: FULL_COVERAGE,
    finished: 1_735_689_600,
    kind: { kind: 'full' },
    outcome: { kind: 'completed' },
    scan: 1,
    settingsChanged: false,
    stats: noStats,
  },
  status: { state: 'idle' },
  suggestions: [],
  // Small, so the lines of a megabyte are listed.
  suggestionsMinSize: 1_000_000,
  suggestionsTotal: {
    lines: 0,
    notable: 0,
    sizes: { allocated: 0, completeness: 'complete', logical: 0, reclaimable: 0 },
  },
  totals: [{ category: CATEGORY, count: 2, highestDanger: 'high', sizes: sized(223 * MB) }],
  unremovable: [],
};

// The module's settings: its switch and the days a session must stay unwritten, from 7 (the check only gets stricter).
export const AI_ASSISTANTS_SETTINGS: SettingsView = {
  file: 'loaded',
  problems: [],
  settings: [
    {
      default: { kind: 'switch', value: true },
      effect: 'next-scan',
      group: 'module',
      key: 'ai-assistants.enabled',
      kind: { kind: 'switch' },
    },
    {
      default: { kind: 'number', value: 14 },
      effect: 'next-scan',
      group: 'module',
      key: 'ai-assistants.older-than-days',
      kind: { kind: 'number', max: 3650, min: 7, unit: 'days' },
    },
  ],
  values: {
    'ai-assistants.enabled': { kind: 'switch', value: true },
    'ai-assistants.older-than-days': { kind: 'number', value: 14 },
  },
};

const named = (...keys: readonly string[]): Dictionary =>
  Object.fromEntries(keys.map((key) => [key, (coreTexts as Dictionary)[key] ?? '']));

// The module's own texts, with the core's that the sidebar, the ignore tabs, the permissions and a skipped item show.
export const AI_ASSISTANTS_DICTIONARY: Dictionary = {
  ...SCRIPTS_DICTIONARY,
  ...FINDING_DICTIONARY,
  ...aiAssistantsTexts,
  ...named(
    'core.access.all-files.name',
    'core.access.all-files.unlocks',
    'core.access.state.granted',
    'core.cleanup.skip.changed',
    'core.cleanup.skip.changed.how',
    'core.group.development.description',
    'core.group.development.name',
    'core.ignore.groups.description',
  ),
};
