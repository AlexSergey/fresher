import { type JSX, useId } from 'react';

import type { UiKey } from '../../i18n/types';
import type { GrownItem, GrownKind, Growth } from '../../ipc/bindings.generated';

import { Icon } from '../../design/icons/icon';
import { AppWindow, Folder, type IconShape, TrendingUp } from '../../design/icons/icons';
import { Tile } from '../../design/layout/tile/tile';
import { Button } from '../../design/primitives/button/button';
import { t } from '../../i18n';
import { useNavigation } from '../../state/navigation';
import styles from './growth-card.module.css';

export type GrowthCardProps = {
  // `Overview.growth`: what the core compared and summed, never worked out here.
  readonly growth: Growth | null;
};

const KINDS: Readonly<Record<GrownKind, { readonly icon: IconShape; readonly name: UiKey }>> = {
  app: { icon: AppWindow, name: 'ui.screen.scan.growth.app' },
  folder: { icon: Folder, name: 'ui.screen.scan.growth.folder' },
};

// The narrowest bar, in percent: the smallest growth is still seen.
const MIN_BAR = 2;

const barOf = (by: number, most: number): string => `${String(Math.max(MIN_BAR, (by / most) * 100))}%`;

type RowProps = { readonly item: GrownItem; readonly most: number };

// One app or folder: its icon, its name over its kind, a bar of its growth against the largest one's, and the growth.
const Row = ({ item: { by, kind, name }, most }: RowProps): JSX.Element => (
  <li className={styles.row}>
    <span className={styles.kindIcon}>
      <Icon icon={KINDS[kind].icon} size={20} />
    </span>
    <span className={styles.what}>
      <span className={styles.name} title={name}>
        {name}
      </span>
      <span className={styles.kind}>{t(KINDS[kind].name)}</span>
    </span>
    <span aria-hidden="true" className={styles.track}>
      <span className={styles.bar} data-bar style={{ width: barOf(by, most) }} />
    </span>
    <span className={styles.by} data-numeric>
      {t('ui.screen.scan.growth.by', { size: { kind: 'size', value: by } })}
    </span>
  </li>
);

// What takes more room than at an earlier scan: the apps and folders that grew the most, then how many more did, a
// macOS update in between and what the user cleaned since. One line when something was only cleaned; nothing, not even
// an empty box, when there is nothing to tell. Categories speak on their own tiles.
export const GrowthCard = ({ growth }: GrowthCardProps): JSX.Element | null => {
  const navigation = useNavigation();
  const headingId = useId();

  if (growth === null) {
    return null;
  }

  const { cleaned, largest, macos, more, since } = growth;
  const date = { kind: 'date', value: since } as const;
  const cleanedSize = { kind: 'size', value: cleaned } as const;
  const [first] = largest;

  if (first === undefined) {
    return cleaned > 0 ? (
      <p className={styles.onlyCleaned}>{t('ui.screen.scan.growth.only-cleaned', { date, size: cleanedSize })}</p>
    ) : null;
  }

  return (
    <Tile as="section" labelledBy={headingId}>
      <div className={styles.head}>
        <span aria-hidden="true" className={styles.icon}>
          <Icon icon={TrendingUp} size={20} />
        </span>
        <div className={styles.words}>
          <h2 className={styles.title} id={headingId}>
            {t('ui.screen.scan.growth.title', { date })}
          </h2>
          <span className={styles.text}>{t('ui.screen.scan.growth.text')}</span>
        </div>
        {largest.some(({ listed }) => listed) ? (
          <Button
            onClick={() => {
              navigation.navigate({ kind: 'apps' });
            }}
            variant="ghost"
          >
            {t('ui.screen.scan.growth.open-apps')}
          </Button>
        ) : null}
      </div>
      {/* eslint-disable-next-line jsx-a11y-x/no-redundant-roles -- WebKit drops the role of a list without markers */}
      <ul className={styles.rows} role="list">
        {largest.map((item, index) => (
          <Row item={item} key={`${item.kind}-${item.name}-${String(index)}`} most={first.by} />
        ))}
      </ul>
      {more > 0 || macos !== null || cleaned > 0 ? (
        <div className={styles.notes}>
          {more > 0 ? (
            <p className={styles.note}>{t('ui.screen.scan.growth.more', { count: { kind: 'count', value: more } })}</p>
          ) : null}
          {macos === null ? null : (
            <p className={styles.note}>
              {t('ui.screen.scan.growth.macos', { version: { kind: 'text', value: macos } })}
            </p>
          )}
          {cleaned > 0 ? (
            <p className={styles.note}>{t('ui.screen.scan.growth.cleaned', { size: cleanedSize })}</p>
          ) : null}
        </div>
      ) : null}
    </Tile>
  );
};
