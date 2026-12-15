import type { Segment } from './segment';
import type { TimelinePoint } from './timeline-chart/geometry';

// Segments for the charts' stories: what a scan of a developer's Mac might find, largest first.
export const STORY_SEGMENTS: readonly Segment[] = [
  { key: 'xcode', label: 'Xcode', size: '38.2 GB', tone: 'safe', value: 382 },
  { key: 'docker', label: 'Docker', size: '21.6 GB', tone: 'medium', value: 216 },
  { key: 'simulators', label: 'Simulators', size: '14.9 GB', tone: 'low', value: 149 },
  { key: 'node', label: 'Node modules', size: '9.4 GB', tone: 'safe', value: 94 },
  { key: 'downloads', label: 'Old downloads', size: '7.1 GB', tone: 'high', value: 71 },
  { key: 'caches', label: 'App caches', size: '5.3 GB', tone: 'safe', value: 53 },
  { key: 'logs', label: 'Logs', size: '2.2 GB', tone: 'safe', value: 22 },
  { key: 'gradle', label: 'Gradle', size: '1.8 GB', tone: 'low', value: 18 },
  { key: 'mail', label: 'Mail attachments', size: '1.1 GB', tone: 'medium', value: 11 },
  { key: 'brew', label: 'Homebrew', size: '0.6 GB', tone: 'safe', value: 6 },
  { key: 'trash', label: 'Trash', size: '0.3 GB', tone: 'high', value: 3 },
  { key: 'crash', label: 'Crash reports', size: '12 MB', tone: 'safe', value: 0.12 },
];

// The sum of the story segments.
export const STORY_TOTAL = STORY_SEGMENTS.reduce((sum, { value }) => sum + value, 0);

const DAY = 86_400;
const STORY_START = 1_764_000_000;
const GB = 1_000_000_000;

const scan = (
  day: number,
  gigabytes: null | number,
  link: TimelinePoint['link'] = 'joined',
  hollow = false,
): TimelinePoint => ({
  at: STORY_START + day * DAY,
  bytes: gigabytes === null ? null : gigabytes * GB,
  hollow,
  link,
});

// Ten scans over 60 days of a disk that fills: one gap (dashed), one break (not joined), one partial (hollow) value.
export const STORY_TIMELINE: readonly TimelinePoint[] = [
  scan(0, 300, 'none'),
  scan(4, 306),
  scan(9, 318),
  scan(15, 322),
  scan(24, 340, 'gap'),
  scan(31, 336),
  scan(38, 388, 'none'),
  scan(45, 350, 'joined', true),
  scan(52, 396, 'none'),
  scan(60, 412),
];

// The mark on the story timeline: the day macOS was updated.
export const STORY_TIMELINE_MARKS = [{ at: STORY_START + 38 * DAY, label: 'macOS 27.2' }] as const;

export const STORY_TIMELINE_SPAN = { first: STORY_START, last: STORY_START + 60 * DAY } as const;

// A single scan: one dot, in the middle.
export const STORY_TIMELINE_ONE: readonly TimelinePoint[] = [scan(30, 350, 'none')];
