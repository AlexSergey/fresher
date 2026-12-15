import type { TimelinePoint } from '../../design/data/timeline-chart/geometry';
import type { HistoryScan, SeriesValue } from '../../ipc/bindings.generated';

import { t } from '../../i18n';

// The chart's points for a series of the history: one per scan, in the core's order, with the core's own link and its
// partial flag as the hollow dot. Nothing is worked out here.
export const pointsOf = (scans: readonly HistoryScan[], values: readonly SeriesValue[]): readonly TimelinePoint[] =>
  scans.map(({ at }, index) => ({
    at,
    bytes: values[index]?.bytes ?? null,
    hollow: values[index]?.partial ?? false,
    link: values[index]?.link ?? 'none',
  }));

// The macOS updates the core marked on the scans.
export const marksOf = (scans: readonly HistoryScan[]): readonly { readonly at: number; readonly label: string }[] =>
  scans.flatMap(({ at, macos }) =>
    macos === null
      ? []
      : [{ at, label: t('ui.screen.history.mark.macos', { version: { kind: 'text', value: macos } }) }],
  );

// The span every chart of the tab shares: the earliest scan's time and the latest one's.
export const spanOf = (scans: readonly HistoryScan[]): { readonly first: number; readonly last: number } =>
  scans.length === 0
    ? { first: 0, last: 0 }
    : { first: Math.min(...scans.map(({ at }) => at)), last: Math.max(...scans.map(({ at }) => at)) };
