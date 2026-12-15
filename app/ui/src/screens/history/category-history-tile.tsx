import { type JSX, useId } from 'react';

import type { CategorySeries, HistoryScan } from '../../ipc/bindings.generated';

import { TimelineChart } from '../../design/data/timeline-chart/timeline-chart';
import { Tile } from '../../design/layout/tile/tile';
import { t, tText } from '../../i18n';
import { CategoryIconBadge } from '../../product/category-icon/category-icon';
import { wholeSizes } from '../../product/category-tile/category-tile';
import styles from './category-history-tile.module.css';
import { pointsOf } from './to-points';

export type CategoryHistoryTileProps = {
  // The span of the x axis, the same on every tile and on the big chart.
  readonly first: number;
  readonly last: number;
  readonly scans: readonly HistoryScan[];
  readonly series: CategorySeries;
};

// One category over time: its icon in its danger level's colour, its name, the newest value and the scan's date, how it
// moved when the core tells, and a small chart of its values. Not a button: the details are on Clean up.
export const CategoryHistoryTile = ({ first, last, scans, series }: CategoryHistoryTileProps): JSX.Element => {
  const nameId = useId();
  const { category, change, danger, icon, latest, values } = series;
  const name = tText({ args: {}, key: `${category}.name` });
  const newest = values.findLastIndex(({ bytes }) => bytes !== null);
  const newestAt = scans[newest]?.at;

  return (
    <Tile as="article" labelledBy={nameId} tone={danger}>
      <div className={styles.top}>
        <CategoryIconBadge icon={icon} level={danger} />
        <div className={styles.text}>
          <h3 className={styles.name} id={nameId}>
            {name}
          </h3>
          {newestAt === undefined ? null : (
            <span className={styles.latest} data-numeric>
              {wholeSizes(
                t(
                  values[newest]?.partial === true
                    ? 'ui.screen.history.category.latest-partial'
                    : 'ui.screen.history.category.latest',
                  {
                    date: { kind: 'date', value: newestAt },
                    size: { kind: 'size', value: latest },
                  },
                ),
              )}
            </span>
          )}
          {change === null ? null : (
            <span className={styles.change} data-direction={change.direction} data-numeric>
              {wholeSizes(
                t(
                  change.direction === 'grew' ? 'ui.screen.history.category.grew' : 'ui.screen.history.category.shrank',
                  {
                    date: { kind: 'date', value: change.since },
                    size: { kind: 'size', value: change.by },
                  },
                ),
              )}
            </span>
          )}
        </div>
      </div>
      <TimelineChart
        describe={({ at, bytes, hollow }) =>
          t(hollow ? 'ui.screen.history.category.point-partial' : 'ui.screen.history.category.point', {
            date: { kind: 'date', value: at },
            size: { kind: 'size', value: bytes ?? 0 },
          })
        }
        first={first}
        label={t('ui.screen.history.category.chart', { name: { kind: 'text', value: name } })}
        last={last}
        points={pointsOf(scans, values)}
        size="small"
        tone={danger}
      />
    </Tile>
  );
};
