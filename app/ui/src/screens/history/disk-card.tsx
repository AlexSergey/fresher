import { type JSX, useId } from 'react';

import type { History } from '../../ipc/bindings.generated';

import { TimelineChart } from '../../design/data/timeline-chart/timeline-chart';
import { Icon } from '../../design/icons/icon';
import { ChartLine } from '../../design/icons/icons';
import { Tile } from '../../design/layout/tile/tile';
import { t } from '../../i18n';
import { formatBytes } from '../../i18n/format-size';
import styles from './disk-card.module.css';
import { marksOf, pointsOf, spanOf } from './to-points';

export type DiskCardProps = { readonly history: History };

const dateOf = (value: number): string => t('ui.screen.history.date', { date: { kind: 'date', value } });

// The disk over time: the used space at each scan on the big chart, with what the chart draws named under it. Scans
// that recorded no volume leave a line instead of the chart; one scan leaves its dot and a line on what to do.
export const DiskCard = ({ history }: DiskCardProps): JSX.Element => {
  const headingId = useId();
  const { capacity, scans, used } = history;
  const { first, last } = spanOf(scans);
  const points = pointsOf(scans, used);
  const marks = marksOf(scans);
  const now = [...used].reverse().find(({ bytes }) => bytes !== null)?.bytes ?? null;
  const measured = now !== null;
  const gap = used.some(({ link }) => link === 'gap');

  return (
    <Tile as="section" labelledBy={headingId}>
      <div className={styles.head}>
        <span aria-hidden="true" className={styles.icon}>
          <Icon icon={ChartLine} size={20} />
        </span>
        <div className={styles.words}>
          <h2 className={styles.title} id={headingId}>
            {t('ui.screen.history.disk.title')}
          </h2>
          <span className={styles.text}>{t('ui.screen.history.disk.text')}</span>
        </div>
        {measured && capacity !== null ? (
          <span className={styles.now} data-numeric>
            {t('ui.screen.history.disk.now', {
              capacity: { kind: 'size', value: capacity },
              used: { kind: 'size', value: now },
            })}
          </span>
        ) : null}
      </div>
      {measured ? (
        <>
          <TimelineChart
            {...(first === last ? {} : { dates: { first: dateOf(first), last: dateOf(last) } })}
            describe={({ at, bytes }) =>
              t('ui.screen.history.disk.point', {
                date: { kind: 'date', value: at },
                size: { kind: 'size', value: bytes ?? 0 },
              })
            }
            first={first}
            label={t('ui.screen.history.disk.chart', {
              count: { kind: 'count', value: scans.length },
              first: { kind: 'date', value: first },
              last: { kind: 'date', value: last },
            })}
            last={last}
            marks={marks}
            points={points}
            size="large"
            tick={formatBytes}
            tone="used"
          />
          {/* eslint-disable-next-line jsx-a11y-x/no-redundant-roles -- WebKit drops the role of a list without markers */}
          <ul className={styles.legend} role="list">
            <li className={styles.entry}>
              <span aria-hidden="true" className={styles.dot} />
              {t('ui.screen.history.legend.used')}
            </li>
            {marks.length > 0 ? (
              <li className={styles.entry}>
                <span aria-hidden="true" className={styles.macos} />
                {t('ui.screen.history.legend.macos')}
              </li>
            ) : null}
            {gap ? (
              <li className={styles.entry}>
                <span aria-hidden="true" className={styles.dashed} />
                {t('ui.screen.history.legend.gap')}
              </li>
            ) : null}
          </ul>
        </>
      ) : (
        <p className={styles.quiet}>{t('ui.screen.history.disk.no-volume')}</p>
      )}
      {scans.length === 1 ? <p className={styles.quiet}>{t('ui.screen.history.one-scan')}</p> : null}
    </Tile>
  );
};
