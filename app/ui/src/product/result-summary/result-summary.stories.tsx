import type { JSX } from 'react';

import type { CleanupPlanView, CleanupReport, ItemOutcome, Text } from '../../ipc/bindings.generated';

import { stories as storiesOf } from '../../gallery/story';
import { setCoreDictionary, tText } from '../../i18n';
import {
  CLEANUP_DICTIONARY,
  DELETED_REPORT,
  DEMO_PLAN,
  MOVED_REPORT,
  PARTLY_DELETED_OUTCOMES,
  PARTLY_DELETED_REPORT,
  PARTLY_MOVED_OUTCOMES,
  PARTLY_MOVED_REPORT,
  planOf,
  reportOf,
  SKIPPED_OUTCOMES,
  SKIPPED_REPORT,
  STOPPED_REPORT,
  TOGETHER_FINDING,
  TOGETHER_PLAN,
  UNMEASURED_REPORT,
} from '../../test/cleanup-plan';
import { DEMO_DICTIONARY } from '../../test/demo-scan';
import { BUILD_DICTIONARY, SANDBOX_TRASH } from '../../test/sandbox-build';
import { ResultSummary, type ResultSummaryProps } from './result-summary';
import styles from './result-summary.stories.module.css';

const ignore = (): void => undefined;

const titlesOf = (plan: CleanupPlanView): readonly Text[] =>
  plan.groups.flatMap((group) => group.items.map((item) => item.title));

const TITLES = titlesOf(DEMO_PLAN);

// The item of `plan` that `outcomes` end part way, with the title the confirmation showed.
const partlyOf = (plan: CleanupPlanView, outcomes: readonly ItemOutcome[]): ResultSummaryProps['partly'] => {
  for (const [index, outcome] of outcomes.entries()) {
    if (outcome.kind === 'partly-deleted' || outcome.kind === 'partly-moved') {
      return { outcome, title: titlesOf(plan)[index] ?? null };
    }
  }

  return null;
};

// A cleanup of `plan` that ended with `outcomes`, stopped inside one of its items.
const partly = (
  plan: CleanupPlanView,
  outcomes: readonly ItemOutcome[],
  report: CleanupReport,
): Pick<ResultSummaryProps, 'partly' | 'report'> => ({ partly: partlyOf(plan, outcomes), report });

const MODEL_PLAN = planOf([TOGETHER_FINDING]);

const MODEL_OUTCOMES: readonly ItemOutcome[] = [{ gone: 2, kind: 'partly-moved' }];

// The first cache deleted whole, then stopped inside the second.
const DELETED_THEN_PARTLY: readonly ItemOutcome[] = [
  { kind: 'deleted' },
  { gone: 12_400, kind: 'partly-deleted' },
  { kind: 'not-reached' },
];

// The skipped items of `SKIPPED_REPORT`, with the titles the confirmation showed.
const PROBLEMS: ResultSummaryProps['problems'] = SKIPPED_OUTCOMES.flatMap((outcome, index) =>
  outcome.kind === 'skipped' ? [{ outcome, title: TITLES[index] ?? null }] : [],
);

// Nothing went: every item was gone or in use.
const NOTHING_REPORT = reportOf(DEMO_PLAN, {
  measured: null,
  outcomes: TITLES.map((): ItemOutcome => ({ kind: 'skipped', reason: { kind: 'vanished' } })),
});

// A summary with `props`; with `trash`, the trash note a sandbox build gives, in the core's words.
const summary = (props: Partial<ResultSummaryProps>, trash?: Text): (() => JSX.Element) =>
  function Story(): JSX.Element {
    // Each story reads the demo texts; set here, so a story shown alone has them whatever else the gallery loads.
    setCoreDictionary({ ...DEMO_DICTIONARY, ...CLEANUP_DICTIONARY, ...BUILD_DICTIONARY });
    const note = trash === undefined ? {} : { trashNote: tText(trash) };

    return (
      <div className={styles.stage}>
        <ResultSummary
          onDone={ignore}
          onSeeCleanup={ignore}
          onShowInTrash={ignore}
          partly={null}
          problems={[]}
          report={MOVED_REPORT}
          {...props}
          {...note}
        />
      </div>
    );
  };

export const stories = storiesOf('ResultSummary', {
  deleted: { render: summary({ report: DELETED_REPORT }), surface: 'raised', width: 560 },
  moved: { render: summary({}), surface: 'raised', width: 560 },
  'not-measured': { render: summary({ report: UNMEASURED_REPORT }), surface: 'raised', width: 560 },
  'nothing-removed': {
    render: summary({ problems: PROBLEMS, report: NOTHING_REPORT }),
    surface: 'raised',
    width: 560,
  },
  'partly-deleted': {
    render: summary(partly(DEMO_PLAN, PARTLY_DELETED_OUTCOMES, PARTLY_DELETED_REPORT)),
    surface: 'raised',
    width: 560,
  },
  'partly-deleted-beside-others': {
    render: summary(
      partly(
        DEMO_PLAN,
        DELETED_THEN_PARTLY,
        reportOf(DEMO_PLAN, {
          ended: 'cancelled',
          measured: 1_600_000_000,
          method: 'permanent',
          outcomes: DELETED_THEN_PARTLY,
        }),
      ),
    ),
    surface: 'raised',
    width: 560,
  },
  'partly-moved': {
    render: summary(
      partly(MODEL_PLAN, MODEL_OUTCOMES, reportOf(MODEL_PLAN, { ended: 'cancelled', outcomes: MODEL_OUTCOMES })),
    ),
    surface: 'raised',
    width: 560,
  },
  'partly-moved-beside-others': {
    render: summary(partly(TOGETHER_PLAN, PARTLY_MOVED_OUTCOMES, PARTLY_MOVED_REPORT)),
    surface: 'raised',
    width: 560,
  },
  'some-skipped': { render: summary({ problems: PROBLEMS, report: SKIPPED_REPORT }), surface: 'raised', width: 560 },
  stopped: { render: summary({ report: STOPPED_REPORT }), surface: 'raised', width: 560 },
  // A sandbox build's cleanup to the Trash says where its Trash is, in the core's words.
  'trash-in-sandbox': { render: summary({}, SANDBOX_TRASH), surface: 'raised', width: 560 },
});
