import type { JSX } from 'react';

import type { History } from '../../ipc/bindings.generated';

import { SectionSeparator } from '../../design/layout/section-separator/section-separator';
import { t } from '../../i18n';
import { CategoryHistoryTile } from './category-history-tile';
import styles from './category-tiles.module.css';
import { spanOf } from './to-points';

export type CategoryTilesProps = { readonly history: History };

// "Categories over time": a tile for each category the core tells about; nothing, not even the heading, without one.
export const CategoryTiles = ({ history }: CategoryTilesProps): JSX.Element | null => {
  const { categories, scans } = history;
  const { first, last } = spanOf(scans);

  if (categories.length === 0) {
    return null;
  }

  return (
    <section aria-label={t('ui.screen.history.categories')} className={styles.section}>
      <SectionSeparator label={t('ui.screen.history.categories')} />
      <p className={styles.text}>{t('ui.screen.history.categories.text')}</p>
      {/* eslint-disable-next-line jsx-a11y-x/no-redundant-roles -- WebKit drops the role of a list without markers */}
      <ul className={styles.grid} role="list">
        {categories.map((series) => (
          <li className={styles.cell} key={series.category}>
            <CategoryHistoryTile first={first} last={last} scans={scans} series={series} />
          </li>
        ))}
      </ul>
    </section>
  );
};
