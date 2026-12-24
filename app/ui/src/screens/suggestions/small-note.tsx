import type { JSX } from 'react';

import { Button } from '../../design/primitives/button/button';
import { t } from '../../i18n';
import styles from './small-note.module.css';

export type SmallNoteProps = {
  // How many lines of the section are under the smallest size.
  readonly count: number;
  // The smallest size listed (`Overview.suggestionsMinSize`).
  readonly minSize: number;
  // Whether the section lists no line at all: it says so first.
  readonly nothing: boolean;
  // Opens the setting that says what is small.
  readonly onSettings: () => void;
};

// The last line of a section that leaves small lines out: how many, under what size, and the way to the setting.
// Nothing when none is left out.
export const SmallNote = ({ count, minSize, nothing, onSettings }: SmallNoteProps): JSX.Element | null => {
  if (count === 0) {
    return null;
  }

  const size = { kind: 'size', value: minSize } as const;

  return (
    <div className={styles.note}>
      <p className={styles.text}>
        {nothing ? <span className={styles.none}>{t('ui.suggestions.small.none', { size })} </span> : null}
        {t('ui.suggestions.small.count', { count: { kind: 'count', value: count }, size })}
      </p>
      <Button onClick={onSettings} size="small" variant="ghost">
        {t('ui.suggestions.small.settings')}
      </Button>
    </div>
  );
};
