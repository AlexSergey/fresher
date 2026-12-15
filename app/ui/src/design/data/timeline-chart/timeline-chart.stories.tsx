import type { JSX } from 'react';

import type { Level } from '../danger-badge/danger-badge';

import { stories as storiesOf } from '../../../gallery/story';
import { STORY_TIMELINE, STORY_TIMELINE_MARKS, STORY_TIMELINE_ONE, STORY_TIMELINE_SPAN } from '../chart-stories';
import { TimelineChart, type TimelineChartProps } from './timeline-chart';

const describe: TimelineChartProps['describe'] = ({ bytes }) =>
  `${String(Math.round((bytes ?? 0) / 1_000_000_000))} GB used`;
const tick = (bytes: number): string => `${String(Math.round(bytes / 1_000_000_000))} GB`;
const DATES = { first: 'Nov 24, 2025', last: 'Jan 23, 2026' };
const LEVELS: readonly Level[] = ['safe', 'low', 'medium', 'high'];

const Small = ({
  breaks = false,
  tone,
}: {
  readonly breaks?: boolean;
  readonly tone: TimelineChartProps['tone'];
}): JSX.Element => (
  <TimelineChart
    {...STORY_TIMELINE_SPAN}
    describe={describe}
    label={`Growth, ${tone}`}
    points={breaks ? STORY_TIMELINE : STORY_TIMELINE.slice(0, 4)}
    size="small"
    tone={tone}
  />
);

export const stories = storiesOf('TimelineChart', {
  'large-marks-and-gap': {
    render: () => (
      <TimelineChart
        {...STORY_TIMELINE_SPAN}
        dates={DATES}
        describe={describe}
        label="Used space over time"
        marks={STORY_TIMELINE_MARKS}
        points={STORY_TIMELINE}
        size="large"
        tick={tick}
        tone="used"
      />
    ),
    width: 900,
  },
  'large-one-scan': {
    render: () => (
      <TimelineChart
        {...STORY_TIMELINE_SPAN}
        dates={DATES}
        describe={describe}
        label="Used space over time"
        points={STORY_TIMELINE_ONE}
        size="large"
        tick={tick}
        tone="used"
      />
    ),
    width: 900,
  },
  'small-levels': {
    render: () => (
      <>
        {LEVELS.map((level) => (
          <Small key={level} tone={level} />
        ))}
      </>
    ),
    width: 240,
  },
  'small-with-break': { render: () => <Small breaks tone="used" />, width: 240 },
});
