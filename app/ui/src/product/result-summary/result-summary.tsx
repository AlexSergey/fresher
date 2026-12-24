import { type JSX, useEffect, useId, useState } from 'react';

import type { CleanupReport, Ended, ItemOutcome, Text } from '../../ipc/bindings.generated';

import { AnimatedNumber } from '../../design/data/animated-number/animated-number';
import { AmbientLight } from '../../design/effects/ambient-light/ambient-light';
import { Icon } from '../../design/icons/icon';
import { Check, Square } from '../../design/icons/icons';
import { useMotion } from '../../design/motion';
import { Button } from '../../design/primitives/button/button';
import { t, tText } from '../../i18n';
import { formatSize } from '../../i18n/format-size';
import { skipReasonText } from '../cleanup-texts';
import { ProblemText } from '../problem-text/problem-text';
import { RecoveryHelp } from '../recovery-help/recovery-help';
import styles from './result-summary.module.css';

export type ResultSummaryProps = {
  readonly onDone: () => void;
  // Opens this cleanup in the history.
  readonly onSeeCleanup?: () => void;
  // Shows a moved item in the Trash; offered after a move to the Trash only.
  readonly onShowInTrash?: () => void;
  // The item the cleanup stopped at after some of it went; `null` when there is none.
  readonly partly: null | ResultPartly;
  readonly problems: readonly ResultProblem[];
  // The core's report: every figure shown is its own.
  readonly report: CleanupReport;
  // Where the moved items are, when the build says it (a sandbox's own Trash); shown after a move to the Trash only.
  readonly trashNote?: string;
};

// An item of which some went and the rest stayed, with its title as a problem has it.
type ResultPartly = {
  readonly outcome: Extract<ItemOutcome, { readonly kind: 'partly-deleted' | 'partly-moved' }>;
  readonly title: null | Text;
};

// An item that was not removed: the title the confirmation showed (`null` when it is not known) and why.
type ResultProblem = {
  readonly outcome: Extract<ItemOutcome, { readonly kind: 'failed' | 'skipped' }>;
  readonly title: null | Text;
};

const titleText = (title: null | Text): string => (title === null ? t('ui.result.unnamed') : tText(title));

const Reason = ({ problem: { outcome } }: { readonly problem: ResultProblem }): JSX.Element =>
  outcome.kind === 'failed' ? <ProblemText text={outcome.reason} /> : <>{skipReasonText(outcome.reason)}</>;

const countArg = (value: number): { readonly count: { readonly kind: 'count'; readonly value: number } } => ({
  count: { kind: 'count', value },
});

// How much of the item went, and what to do next: files and folders deleted, or parts in the Trash, never mixed. A
// cleanup that stopped because its history could not be saved does not send to History for the parts.
const partlyText = ({ outcome, title }: ResultPartly, ended: Ended): string => {
  const args = { ...countArg(outcome.gone), title: { kind: 'text', value: titleText(title) } } as const;

  if (outcome.kind === 'partly-deleted') {
    return t('ui.result.partly-deleted', args);
  }

  return ended === 'stopped' ? t('ui.result.partly-moved-unsaved', args) : t('ui.result.partly-moved', args);
};

// What the moment is called. An item that went in part, with nothing freed or moved whole, says so, and so does a
// cleanup that removed nothing.
const headingOf = (alone: null | ResultPartly, trash: boolean, nothing: boolean): string => {
  if (nothing) {
    return t('ui.result.nothing-title');
  }

  if (alone !== null) {
    return alone.outcome.kind === 'partly-deleted'
      ? t('ui.result.partly-deleted-title')
      : t('ui.result.partly-moved-title');
  }

  return trash ? t('ui.result.moved-title') : t('ui.result.freed');
};

const stoppedText = (notReached: number): string =>
  notReached === 0 ? t('ui.result.stopped-none') : t('ui.result.stopped', countArg(notReached));

// What happened besides the removal: how many a tool removed, how a stopped cleanup ended, what went in part, and the
// space on the disk unless nothing was removed.
const Notes = ({
  nothing,
  partly,
  report,
  trashNote,
}: {
  readonly nothing: boolean;
  readonly partly: null | ResultPartly;
  readonly report: CleanupReport;
  readonly trashNote: string | undefined;
}): JSX.Element => {
  const { counts, ended, measured, method } = report;
  const size = { kind: 'size', value: measured ?? 0 } as const;

  return (
    <div className={styles.notes}>
      {counts.toolDone === 0 ? null : <p>{t('ui.result.tool-done', countArg(counts.toolDone))}</p>}
      {ended === 'cancelled' ? <p>{stoppedText(counts.notReached)}</p> : null}
      {ended === 'stopped' || ended === 'interrupted' ? (
        <p>{tText({ args: {}, key: `core.cleanup.ended.${ended}` })}</p>
      ) : null}
      {partly === null ? null : <p className={styles.partly}>{partlyText(partly, ended)}</p>}
      {method === 'trash' && !nothing ? <p className={styles.later}>{t('ui.result.space-later')}</p> : null}
      {nothing ? null : (
        <p>
          {measured === null
            ? t('ui.result.unmeasured')
            : t(method === 'trash' ? 'ui.result.measured-trash' : 'ui.result.measured', { size })}
        </p>
      )}
      {method === 'trash' && !nothing && trashNote !== undefined ? (
        <p className={styles.trashNote}>{trashNote}</p>
      ) : null}
    </div>
  );
};

// The check mark of a success, or a plain stop mark.
const Mark = ({ success }: { readonly success: boolean }): JSX.Element => (
  <span className={success ? styles.check : styles.stopped}>
    <Icon icon={success ? Check : Square} size={24} />
  </span>
);

// How many items Fresher removed whole.
const removedOf = ({ counts, method }: CleanupReport): number =>
  counts.emptied + (method === 'trash' ? counts.moved : counts.deleted);

// What was not removed, each item with why; nothing when every item was.
const Problems = ({ problems }: { readonly problems: readonly ResultProblem[] }): JSX.Element | null => {
  const problemsId = useId();

  return problems.length === 0 ? null : (
    <div className={styles.skipped}>
      <p className={styles.skippedTitle} id={problemsId}>
        {t('ui.result.skipped', countArg(problems.length))}
      </p>
      <ul aria-labelledby={problemsId} className={styles.list}>
        {problems.map((problem, index) => (
          // Two items may carry the same texts; their order is the order the core reported them in.
          // eslint-disable-next-line @eslint-react/no-array-index-key -- the list is fixed once shown
          <li className={styles.item} key={index}>
            <span className={styles.itemTitle}>{titleText(problem.title)}</span>
            <span className={styles.reason}>
              <Reason problem={problem} />
            </span>
          </li>
        ))}
      </ul>
    </div>
  );
};

// The cleaned moment, once the removal is over: a check mark that draws itself, the size counting up from 0 over one
// soft green light wave, then — with no motion — what was done, what was not and why, and the ways on. A move to the
// Trash says "Moved to the Trash", never "Freed": the space comes back when the Trash is emptied, and the space the
// disk measured is shown beside it. When Fresher removed no item whole and one in part, the title says so under a plain
// stop mark, with no green, no count and no size: how much went is not known. When nothing was removed at all, it says
// that under the same mark, then why, and nothing of the Trash or of space. Serious, not festive: no bounce, no
// confetti. Under reduced motion the final values fade in once; with motion off they are simply there.
export const ResultSummary = ({
  onDone,
  onSeeCleanup,
  onShowInTrash,
  partly,
  problems,
  report,
  trashNote,
}: ResultSummaryProps): JSX.Element => {
  const motion = useMotion();
  const titleId = useId();
  const inviteId = useId();
  const trash = report.method === 'trash';
  const sizes = trash ? report.moved : report.deleted;
  // The number counts from 0: it mounts at 0 and is given the size on the next frame.
  const [counted, setCounted] = useState(0);
  // The wave and the green light belong to the first moment only; once the wave ends they never come back.
  const [waved, setWaved] = useState(false);
  const { counts } = report;
  const invited = trash && counts.moved > 0 && onShowInTrash !== undefined;
  const removed = removedOf(report);
  // The item that went in part, when Fresher removed no other whole; what a tool removed has its own note.
  const alone = removed === 0 ? partly : null;
  // Neither Fresher nor a tool removed anything, not even a part.
  const nothing = removed === 0 && partly === null && counts.toolDone === 0;
  const success = alone === null && !nothing;
  const waving = motion === 'full' && !waved && success;

  useEffect(() => {
    const frame = requestAnimationFrame(() => {
      setCounted(sizes.allocated);
    });

    return (): void => {
      cancelAnimationFrame(frame);
    };
  }, [sizes.allocated]);

  return (
    <section aria-labelledby={titleId} className={styles.summary} data-motion={motion}>
      <AmbientLight tone={waving ? 'safe' : 'iris'} />
      <div className={styles.moment}>
        <Mark success={success} />
        <h2 className={styles.title} id={titleId}>
          {headingOf(alone, trash, nothing)}
        </h2>
        {success ? (
          <span className={styles.freed}>
            {waving ? (
              <span
                aria-hidden="true"
                className={styles.wave}
                data-light-wave
                onAnimationEnd={() => {
                  setWaved(true);
                }}
              />
            ) : null}
            <span className={styles.number}>
              <AnimatedNumber
                duration="deliberate"
                format={(value) => formatSize(value, sizes.completeness)}
                value={motion === 'full' ? counted : sizes.allocated}
              />
            </span>
          </span>
        ) : null}
      </div>
      {success ? (
        <p className={styles.method}>{t(trash ? 'ui.result.moved' : 'ui.result.deleted', countArg(removed))}</p>
      ) : null}
      <Notes nothing={nothing} partly={partly} report={report} trashNote={trashNote} />
      <Problems problems={problems} />
      <div className={styles.actions}>
        {invited ? (
          <Button aria-describedby={inviteId} onClick={onShowInTrash}>
            {t('ui.result.show-in-trash')}
          </Button>
        ) : null}
        {onSeeCleanup === undefined ? null : <Button onClick={onSeeCleanup}>{t('ui.result.see-cleanup')}</Button>}
        {nothing ? null : <RecoveryHelp />}
        <Button onClick={onDone} variant="primary">
          {t('ui.result.done')}
        </Button>
      </div>
      {invited ? (
        <p className={styles.invite} id={inviteId}>
          {t('ui.trash.invite')}
        </p>
      ) : null}
    </section>
  );
};
