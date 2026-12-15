import type { JSX, ReactNode } from 'react';

import type { Moved } from '../../ipc/bindings.generated';

import { Surface } from '../../design/layout/surface/surface';
import { t } from '../../i18n';
import styles from './change-list.module.css';

export type ChangeLine = {
  // The icon, drawn by the caller.
  readonly icon: ReactNode;
  readonly key: string;
  // An app's or a folder's kind, under its name.
  readonly kind?: string;
  readonly moved: Moved;
  readonly name: string;
};

export type ChangeListProps = {
  readonly heading: string;
  readonly lines: readonly ChangeLine[];
  // How many more moved than the lines show.
  readonly more: number;
};

// The narrowest bar, in percent: the smallest move is still seen.
const MIN_BAR = 2;

const barOf = (by: number, most: number): string =>
  `${String(most > 0 ? Math.max(MIN_BAR, (by / most) * 100) : MIN_BAR)}%`;

// A list of moves: an icon, the name (and the kind under it), a bar against the list's largest move, and the move,
// coloured by its direction only. A list with no line is not drawn.
export const ChangeList = ({ heading, lines, more }: ChangeListProps): JSX.Element | null => {
  if (lines.length === 0) {
    return null;
  }

  const most = Math.max(...lines.map(({ moved }) => moved.by));

  return (
    <Surface elevation={1} padding="medium" radius="lg">
      <div className={styles.list}>
        <h3 className={styles.heading}>{heading}</h3>
        {/* eslint-disable-next-line jsx-a11y-x/no-redundant-roles -- WebKit drops the role of a list without markers */}
        <ul aria-label={heading} className={styles.lines} role="list">
          {lines.map(({ icon, key, kind, moved, name }) => (
            <li className={styles.line} data-direction={moved.direction} key={key}>
              <span aria-hidden="true" className={styles.icon}>
                {icon}
              </span>
              <span className={styles.what}>
                <span className={styles.name} title={name}>
                  {name}
                </span>
                {kind === undefined ? null : <span className={styles.kind}>{kind}</span>}
              </span>
              <span aria-hidden="true" className={styles.track}>
                <span className={styles.bar} data-bar style={{ width: barOf(moved.by, most) }} />
              </span>
              <span className={styles.by} data-numeric>
                {t(moved.direction === 'grew' ? 'ui.screen.history.compare.grew' : 'ui.screen.history.compare.shrank', {
                  size: { kind: 'size', value: moved.by },
                })}
              </span>
            </li>
          ))}
        </ul>
        {more > 0 ? (
          <p className={styles.more}>
            {t('ui.screen.history.compare.more-lines', { count: { kind: 'count', value: more } })}
          </p>
        ) : null}
      </div>
    </Surface>
  );
};
