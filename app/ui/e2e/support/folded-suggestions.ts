import type {
  Dictionary,
  Event,
  Finding,
  LeftOutCount,
  ModuleInfo,
  Overview,
  SettingsView,
  SuggestionSection,
  SuggestionTotal,
} from '../../src/ipc/bindings.generated';

import coreTexts from '../../../../crates/core/locales/en.json' with { type: 'json' };
import { FULL_COVERAGE } from '../../src/test/demo-scan';
import { ORBSTACK_INSIGHT } from '../../src/test/docker-scan';
import { LOGS_DICTIONARY, LOGS_MODULES } from '../../src/test/logs-scan';
import {
  heldFinding,
  LOCKED_FINDING,
  PHOTOS_INSIGHT,
  quitStep,
  recentOf,
  STEP_COUNT,
  SUGGESTIONS_DICTIONARY,
  SUGGESTIONS_MODULES,
  SUGGESTIONS_OVERVIEW,
  SWAP_INSIGHT,
} from '../../src/test/suggestions-scan';

// Scans whose steps and held-back lines do not all fit in view, as the core streams them and counts them at each
// choice of "Smallest suggestion to show". At 100 MB: one step in view and two small ones only counted; of nine
// held-back lines five in view, the sixth large one folded and three small ones only counted. The small scan has no line of 100 MB.

const MB = 1_000_000;

// The setting's key, as the core's schema names it.
export const MIN_SIZE_KEY = 'core.suggestions.min-size';

// The sizes of the choices these scans are shown at.
const CHOICES = { '100-mb': 100 * MB, '500-mb': 500 * MB } as const;

type FoldScan = {
  readonly events: readonly Event[];
  // What `get_overview` answers once the setting has the choice.
  readonly overviews: Readonly<Record<keyof typeof CHOICES, Overview>>;
};

type Lines = {
  readonly findings: readonly Finding[];
  readonly recent: readonly LeftOutCount[];
  readonly steps: readonly LeftOutCount[];
  // With the tool, the locked item and the two holders of the Suggestions script.
  readonly withOthers: boolean;
};

// A section's lines; `notable` counts them and `sizes` adds them from `minSize`, as the core does for the sections that
// fold.
const totalOf = (section: SuggestionSection, sizes: readonly number[], minSize: number): SuggestionTotal => {
  const large = sizes.filter((size) => size >= minSize);
  const bytes = large.reduce((sum, size) => sum + size, 0);

  return {
    lines: sizes.length,
    notable: large.length,
    section,
    sizes: { allocated: bytes, completeness: 'complete', logical: bytes, reclaimable: bytes },
  };
};

const foldScan = ({ findings, recent, steps, withOthers }: Lines): FoldScan => {
  const allocated = ({ sizes }: Finding | LeftOutCount): number => sizes.allocated;
  const overviewAt = (minSize: number): Overview => {
    const others = withOthers
      ? {
          holder: totalOf('holder', [PHOTOS_INSIGHT.size, SWAP_INSIGHT.size], 0),
          onlyYou: totalOf('only-you', [allocated(LOCKED_FINDING)], 0),
          tool: totalOf('tool', [ORBSTACK_INSIGHT.size], 0),
        }
      : null;
    const suggestions = [
      totalOf('step', steps.map(allocated), minSize),
      ...(others === null ? [] : [others.tool]),
      totalOf('held-back', [...findings, ...recent].map(allocated), minSize),
      ...(others === null ? [] : [others.onlyYou, others.holder]),
    ];
    const sum = (of: (total: SuggestionTotal) => number): number =>
      suggestions.reduce((all, total) => all + of(total), 0);
    const bytes = sum(({ sizes }) => sizes.allocated);

    return {
      ...SUGGESTIONS_OVERVIEW,
      growth: null,
      suggestions,
      suggestionsMinSize: minSize,
      suggestionsTotal: {
        lines: sum(({ lines }) => lines),
        notable: sum(({ notable }) => notable),
        sizes: { allocated: bytes, completeness: 'complete', logical: bytes, reclaimable: bytes },
      },
      unremovable: withOthers ? SUGGESTIONS_OVERVIEW.unremovable : [],
    };
  };
  const finished = (
    module: string,
    leftOut: readonly LeftOutCount[],
    insights: Extract<Event, { type: 'module-finished' }>['insights'] = [],
  ): Event => ({
    insights,
    leftOut: [...leftOut],
    module,
    outcome: { kind: 'completed' },
    scan: 1,
    type: 'module-finished',
  });

  return {
    events: [
      { modules: ['docker', 'app-caches', 'temp', 'logs', 'user-data'], scan: 1, type: 'scan-started' },
      { findings: [...findings, ...(withOthers ? [LOCKED_FINDING] : [])], scan: 1, type: 'findings-added' },
      finished('docker', [], withOthers ? [ORBSTACK_INSIGHT] : []),
      finished('app-caches', steps),
      finished('temp', []),
      finished('logs', recent),
      finished('user-data', [], withOthers ? [PHOTOS_INSIGHT] : []),
      { insights: withOthers ? [SWAP_INSIGHT] : [], module: 'core', scan: 1, type: 'insights-changed' },
      { coverage: FULL_COVERAGE, scan: 1, type: 'scan-coverage' },
      { kind: { kind: 'full' }, outcome: { kind: 'completed' }, scan: 1, type: 'scan-finished' },
    ],
    overviews: { '100-mb': overviewAt(CHOICES['100-mb']), '500-mb': overviewAt(CHOICES['500-mb']) },
  };
};

const SMALL_STEPS: readonly LeftOutCount[] = [
  quitStep('Editor', 'com.example.Editor', 40 * MB),
  quitStep('Mailer', 'com.example.Mailer', 15 * MB),
];

const SMALL_HELD: readonly Finding[] = [heldFinding(916, 'small-60', 60 * MB), heldFinding(917, 'small-12', 12 * MB)];

// Every section, with lines to fold in two of them. The held-back findings come in no order of size.
export const FOLDED: FoldScan = foldScan({
  findings: [
    ...SMALL_HELD,
    heldFinding(911, 'large-420', 420 * MB),
    heldFinding(912, 'large-120', 120 * MB),
    heldFinding(913, 'large-390', 390 * MB),
    heldFinding(914, 'large-310', 310 * MB),
    heldFinding(915, 'large-260', 260 * MB),
    heldFinding(918, 'large-180', 180 * MB),
  ],
  recent: [recentOf('logs.app-logs', 3 * MB)],
  steps: [...SMALL_STEPS, STEP_COUNT],
  withOthers: true,
});

// Steps and held-back lines only, none of 100 MB.
export const SMALL: FoldScan = foldScan({ findings: SMALL_HELD, recent: [], steps: SMALL_STEPS, withOthers: false });

export const FOLD_MODULES: readonly ModuleInfo[] = [...SUGGESTIONS_MODULES, ...LOGS_MODULES];

// The setting as the core describes it, on Settings' Scan page.
export const FOLD_SETTINGS: SettingsView = {
  file: 'loaded',
  problems: [],
  settings: [
    {
      default: { kind: 'choice', value: '100-mb' },
      effect: 'now',
      group: 'scan',
      key: MIN_SIZE_KEY,
      kind: { kind: 'choice', options: ['10-mb', '50-mb', '100-mb', '500-mb', '1-gb'] },
    },
  ],
  values: { [MIN_SIZE_KEY]: { kind: 'choice', value: '100-mb' } },
};

export const FOLD_DICTIONARY: Dictionary = {
  ...SUGGESTIONS_DICTIONARY,
  ...LOGS_DICTIONARY,
  ...Object.fromEntries(Object.entries(coreTexts).filter(([key]) => key.startsWith(MIN_SIZE_KEY))),
};
