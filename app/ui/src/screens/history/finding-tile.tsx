import { type JSX, useId } from 'react';

import type { FindingSubject, HistoryFinding } from '../../ipc/bindings.generated';

import { Icon } from '../../design/icons/icon';
import { AppWindow, Folder, RotateCw, TrendingUp } from '../../design/icons/icons';
import { Tile } from '../../design/layout/tile/tile';
import { t, tText } from '../../i18n';
import { CategoryIconBadge } from '../../product/category-icon/category-icon';
import { wholeSizes } from '../../product/category-tile/category-tile';
import styles from './finding-tile.module.css';

export type FindingTileProps = { readonly finding: HistoryFinding };

// The icon, the name and, for an app or a folder, its kind under it.
const Subject = ({ nameId, subject }: { readonly nameId: string; readonly subject: FindingSubject }): JSX.Element => {
  if (subject.kind === 'category') {
    const name = tText({ args: {}, key: `${subject.category}.name` });

    return (
      <>
        <CategoryIconBadge icon={subject.icon} level={subject.danger} />
        <div className={styles.what}>
          <h3 className={styles.name} id={nameId} title={name}>
            {name}
          </h3>
        </div>
      </>
    );
  }

  return (
    <>
      <span aria-hidden="true" className={styles.chip}>
        <Icon icon={subject.kind === 'app' ? AppWindow : Folder} size={20} />
      </span>
      <div className={styles.what}>
        <h3 className={styles.name} id={nameId} title={subject.name}>
          {subject.name}
        </h3>
        <span className={styles.kind}>
          {t(subject.kind === 'app' ? 'ui.screen.scan.growth.app' : 'ui.screen.scan.growth.folder')}
        </span>
      </div>
    </>
  );
};

// One thing History found: what it is, how it grew (and what was cleaned of it, for one that came back), how much more
// since when and about how much a day. Not a button: acting on it is on Clean up or Largest.
export const FindingTile = ({ finding }: FindingTileProps): JSX.Element => {
  const nameId = useId();
  const { by, pattern, perDay, scans, since, subject } = finding;
  const Mark = pattern.kind === 'came-back' ? RotateCw : TrendingUp;

  return (
    <Tile as="article" labelledBy={nameId} tone={subject.kind === 'category' ? subject.danger : undefined}>
      <div className={styles.top}>
        <Subject nameId={nameId} subject={subject} />
      </div>
      <div className={styles.lines}>
        <span className={styles.pattern}>
          <Mark
            aria-hidden="true"
            className={styles.mark}
            color="currentColor"
            focusable="false"
            size={14}
            strokeWidth={2}
          />
          {pattern.kind === 'came-back'
            ? t('ui.screen.history.finding.came-back')
            : t('ui.screen.history.finding.keeps-growing', { count: { kind: 'count', value: scans } })}
        </span>
        {pattern.kind === 'came-back' ? (
          <span className={styles.measure} data-numeric>
            {wholeSizes(
              t('ui.screen.history.finding.cleaned', {
                date: { kind: 'date', value: pattern.cleanedAt },
                size: { kind: 'size', value: pattern.cleaned },
              }),
            )}
          </span>
        ) : null}
        <span className={styles.measure} data-numeric>
          {wholeSizes(
            t('ui.screen.history.finding.grew', {
              date: { kind: 'date', value: since },
              size: { kind: 'size', value: by },
            }),
          )}
        </span>
        <span className={styles.measure} data-numeric>
          {wholeSizes(t('ui.screen.history.finding.rate', { size: { kind: 'size', value: perDay } }))}
        </span>
      </div>
    </Tile>
  );
};
