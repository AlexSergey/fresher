import { type JSX, useLayoutEffect, useRef, useState } from 'react';

import type { Level } from '../danger-badge/danger-badge';

import { type Box, layout, type Placed, rangeOf, ticksOf, type TimelinePoint, xOf, yOf } from './geometry';
import styles from './timeline-chart.module.css';

export type TimelineChartProps = {
  // The dates under the axis (large only).
  readonly dates?: { readonly first: string; readonly last: string };
  // The title of a dot, "Dec 6, 2026: 400 GB used".
  readonly describe: (point: TimelinePoint) => string;
  // The span of the x axis: every chart of a screen gets the same, so they line up in time.
  readonly first: number;
  // The chart's accessible name, written by the caller.
  readonly label: string;
  readonly last: number;
  readonly marks?: readonly TimelineMark[];
  readonly points: readonly TimelinePoint[];
  readonly size: 'large' | 'small';
  // A tick's label, "400 GB" (large only).
  readonly tick?: (bytes: number) => string;
  readonly tone: TimelineTone;
};

type TimelineMark = { readonly at: number; readonly label: string };

type TimelineTone = 'used' | Level;

const LARGE = { dot: 4, height: 200, inset: { bottom: 28, left: 64, right: 16, top: 24 }, line: 2 } as const;
const SMALL = { dot: 2.5, height: 48, inset: { bottom: 4, left: 4, right: 4, top: 4 }, line: 1.5 } as const;

// Before the first measure the chart assumes a width, so it never draws at zero.
const FIRST_WIDTH = 320;

const useWidth = (): { readonly ref: React.RefObject<HTMLDivElement | null>; readonly width: number } => {
  const ref = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(FIRST_WIDTH);

  useLayoutEffect(() => {
    const frame = ref.current;

    if (frame === null) {
      return;
    }

    const measure = (): void => {
      if (frame.clientWidth > 0) {
        setWidth(frame.clientWidth);
      }
    };

    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(frame);

    return (): void => {
      observer.disconnect();
    };
  }, []);

  return { ref, width };
};

const Dot = ({
  placed,
  radius,
  text,
}: {
  readonly placed: Placed;
  readonly radius: number;
  readonly text: string;
}): JSX.Element => (
  <circle
    className={styles.dot}
    cx={placed.x}
    cy={placed.y}
    data-dot
    data-hollow={placed.point.hollow ? '' : undefined}
    r={radius}
  >
    <title>{text}</title>
  </circle>
);

// The timeline chart: one dot per scan that knows the value, and a straight line only where the core says the two
// scans may be joined (solid) or have a gap between them (dashed). Nothing is drawn between them otherwise.
export const TimelineChart = ({
  dates,
  describe,
  first,
  label,
  last,
  marks = [],
  points,
  size,
  tick,
  tone,
}: TimelineChartProps): JSX.Element => {
  const { ref, width } = useWidth();
  const look = size === 'large' ? LARGE : SMALL;
  const box: Box = { height: look.height, inset: look.inset, width };
  const { dots, segments } = layout(points, first, last, box);
  const range = rangeOf(points);
  const large = size === 'large';
  const { bottom, left, right, top } = look.inset;
  const plotBottom = look.height - bottom;
  const grid =
    range === null
      ? [top, (top + plotBottom) / 2, plotBottom].map((y) => ({ text: undefined, y }))
      : ticksOf(range, tick).map((bytes) => ({ text: tick?.(bytes), y: yOf(bytes, range, box) }));

  return (
    <div className={styles.frame} ref={ref}>
      <svg
        aria-label={label}
        className={styles.chart}
        data-size={size}
        data-tone={tone}
        focusable="false"
        height={look.height}
        role="img"
        viewBox={`0 0 ${String(width)} ${String(look.height)}`}
        width={width}
      >
        {large
          ? grid.map(({ text, y }) => (
              <g key={y}>
                <line className={styles.grid} data-grid x1={left} x2={width - right} y1={y} y2={y} />
                {text === undefined ? null : (
                  <text
                    className={styles.label}
                    data-label
                    dominantBaseline="middle"
                    textAnchor="end"
                    x={left - 8}
                    y={y}
                  >
                    {text}
                  </text>
                )}
              </g>
            ))
          : null}
        {large && dates !== undefined ? (
          <>
            <text className={styles.label} data-label textAnchor="start" x={left} y={look.height - 8}>
              {dates.first}
            </text>
            <text className={styles.label} data-label textAnchor="end" x={width - right} y={look.height - 8}>
              {dates.last}
            </text>
          </>
        ) : null}
        {large
          ? marks.map((mark, index) => {
              const x = xOf(mark.at, first, last, box);

              return (
                <g data-mark key={`${String(mark.at)}-${String(index)}`}>
                  <line className={styles.mark} x1={x} x2={x} y1={top} y2={plotBottom} />
                  <text className={styles.markLabel} textAnchor="middle" x={x} y={top - 8}>
                    {mark.label}
                  </text>
                </g>
              );
            })
          : null}
        <g className={styles.data} key={`${String(first)}-${String(last)}`}>
          {segments.map(({ dashed, from, to }, index) => (
            <line
              className={styles.line}
              data-dashed={dashed ? '' : undefined}
              data-segment
              key={`${String(to.point.at)}-${String(index)}`}
              strokeDasharray={dashed ? '4 4' : undefined}
              strokeWidth={look.line}
              x1={from.x}
              x2={to.x}
              y1={from.y}
              y2={to.y}
            />
          ))}
          {dots.map((placed, index) => (
            <Dot
              key={`${String(placed.point.at)}-${String(index)}`}
              placed={placed}
              radius={look.dot}
              text={describe(placed.point)}
            />
          ))}
        </g>
      </svg>
    </div>
  );
};
