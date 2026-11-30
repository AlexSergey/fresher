import { type JSX, useId } from 'react';

import type { NotLookedAt as Line } from '../permission/category-access';

import { Tile } from '../../design/layout/tile/tile';
import { Button } from '../../design/primitives/button/button';
import { t, tText } from '../../i18n';
import { useNavigation } from '../../state/navigation';
import styles from './not-looked-at.module.css';

export type NotLookedAtProps = {
  // The unavailable categories that found nothing, each with why it was not looked at.
  readonly lines: readonly Line[];
};

const NotLookedAtLine = ({ category, text }: Line): JSX.Element => {
  const navigation = useNavigation();
  const nameId = useId();

  return (
    <li aria-labelledby={nameId} className={styles.line} data-category={category}>
      <div className={styles.words}>
        <h3 className={styles.name} id={nameId}>
          {tText({ args: {}, key: `${category}.name` })}
        </h3>{' '}
        <span className={styles.why}>{text}</span>
      </div>
      <span className={styles.details}>
        <Button
          aria-describedby={nameId}
          onClick={() => {
            navigation.navigate({ category, kind: 'category' });
          }}
          size="small"
          variant="ghost"
        >
          {t('ui.category-card.details')}
        </Button>
      </span>
    </li>
  );
};

// The categories the scan could not look at and that found nothing, under the groups (a heading like theirs): no tile
// each, but one quiet line each in one tile, its name, why, and Details (where the access is turned on). Nothing when
// every category was looked at.
export const NotLookedAt = ({ lines }: NotLookedAtProps): JSX.Element | null => {
  const headingId = useId();

  if (lines.length === 0) {
    return null;
  }

  return (
    <section aria-labelledby={headingId} className={styles.section}>
      <div className={styles.heading}>
        <h2 className={styles.title} id={headingId}>
          {t('ui.screen.scan.not-looked-at.title')}
        </h2>
        <p className={styles.text}>
          {t('ui.screen.scan.group-line', { line: { kind: 'text', value: t('ui.screen.scan.not-looked-at.text') } })}
        </p>
      </div>
      <Tile>
        <ul className={styles.lines}>
          {lines.map((line) => (
            <NotLookedAtLine category={line.category} key={line.category} text={line.text} />
          ))}
        </ul>
      </Tile>
    </section>
  );
};
