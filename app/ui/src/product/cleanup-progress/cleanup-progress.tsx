import { type JSX, useId } from 'react';

import type { ItemProgress, Method, TextArg } from '../../ipc/bindings.generated';

import { Button } from '../../design/primitives/button/button';
import { ProgressBar } from '../../design/primitives/progress-bar/progress-bar';
import { t } from '../../i18n';
import styles from './cleanup-progress.module.css';
import { timeText } from './time-text';

export type CleanupProgressProps = {
  readonly done: number;
  readonly method: Method;
  // The title of the item in hand; `null` when it is not known.
  readonly now: null | string;
  // Asks the core to stop at the item in hand.
  readonly onStop: () => void;
  // What the core tells of an item in hand for long; `null` for a quick one.
  readonly progress: ItemProgress | null;
  // Stop was asked for.
  readonly stopping: boolean;
  readonly total: number;
};

type Counted = { readonly gone: number; readonly of: number };

const countsOf = ({ gone, of }: Counted): { readonly count: TextArg; readonly done: TextArg } => ({
  count: { kind: 'count', value: of },
  done: { kind: 'count', value: gone },
});

// What is being done to the item in hand, how much of it went where the core counts it, and for how long. While macOS
// or a tool has it, Stop waits, and the line says so.
const itemText = ({ seconds, stage }: ItemProgress): string => {
  const time = { kind: 'text', value: timeText(seconds) } as const;

  switch (stage.kind) {
    case 'checking':
      return t('ui.cleanup.item.checking', { time });
    case 'deleting':
      return t('ui.cleanup.item.deleting', { ...countsOf(stage), time });
    case 'moving':
      return t('ui.cleanup.item.moving', { time });
    case 'moving-parts':
      return t('ui.cleanup.item.moving-parts', { ...countsOf(stage), time });
    case 'tool':
      return t('ui.cleanup.item.tool', { time });
  }
};

// A cleanup under way: which item of how many, a plain bar, the item in hand, what is done to it once it takes long,
// and Stop. That line is in no live region: it changes every second. Static by the safety rule: the numbers change as
// the core reports, with no counting, glow or stagger, and the bar's fill jumps.
export const CleanupProgress = ({
  done,
  method,
  now,
  onStop,
  progress,
  stopping,
  total,
}: CleanupProgressProps): JSX.Element => {
  const statusId = useId();
  // The item in hand is the one after those done.
  const args = {
    done: { kind: 'count', value: Math.min(done + 1, total) },
    total: { kind: 'count', value: total },
  } as const;

  return (
    <section aria-labelledby={statusId} className={styles.progress}>
      <p className={styles.status} id={statusId}>
        {method === 'trash' ? t('ui.cleanup.moving', args) : t('ui.cleanup.deleting', args)}
      </p>
      <ProgressBar label={t('ui.cleanup.label')} value={total === 0 ? 0 : (done / total) * 100} />
      <p className={styles.now}>{now === null ? null : t('ui.cleanup.now', { title: { kind: 'text', value: now } })}</p>
      <p className={styles.item}>{progress === null ? null : itemText(progress)}</p>
      <div className={styles.actions}>
        <Button busy={stopping} disabled={stopping} onClick={onStop}>
          {t('ui.cleanup.stop')}
        </Button>
        <p className={styles.stopping} role="status">
          {stopping ? t('ui.cleanup.stopping') : null}
        </p>
      </div>
    </section>
  );
};
