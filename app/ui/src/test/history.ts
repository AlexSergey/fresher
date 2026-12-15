import type {
  CategorySeries,
  Dictionary,
  History,
  HistoryScan,
  Link,
  ScanComparison,
  ScanPair,
  SeriesValue,
} from '../ipc/bindings.generated';

// The History tab's answers as the core tells them, in plain data: six scans over 45 days with one long gap, one
// macOS update and one partial scan, and two scans compared. Shared by the unit tests, the gallery and the e2e mock.

// The names of the categories the history tells about, as the core's dictionary has them.
export const HISTORY_DICTIONARY: Dictionary = {
  'demo.caches.name': 'Example caches',
  'demo.downloads.name': 'Example downloads',
  'demo.logs.name': 'Example logs',
};

const MB = 1_000_000;
const GB = 1_000 * MB;
const DAY = 86_400;

// 1 January 2025 at noon (UTC): the first scan.
const FIRST = 1_735_732_800;

const at = (day: number): number => FIRST + day * DAY;

// Day 10 to day 38 is longer than the 14 days the core joins with a solid line; day 41 is the partial scan.
export const HISTORY_SCANS: readonly HistoryScan[] = [
  { at: at(0), macos: null, partial: false },
  { at: at(3), macos: null, partial: false },
  { at: at(10), macos: null, partial: false },
  { at: at(38), macos: '27.2', partial: false },
  { at: at(41), macos: null, partial: true },
  { at: at(45), macos: null, partial: false },
];

const series = (links: readonly Link[], sizes: readonly (null | number)[], partial: null | number): SeriesValue[] =>
  sizes.map((bytes, index) => ({
    bytes,
    link: links[index] ?? 'none',
    partial: index === partial,
  }));

const JOINED: readonly Link[] = ['none', 'joined', 'joined', 'gap', 'joined', 'joined'];

const used: SeriesValue[] = series(JOINED, [212 * GB, 214 * GB, 219 * GB, 231 * GB, 229 * GB, 226 * GB], null);

const caches: CategorySeries = {
  category: 'demo.caches',
  change: { by: 4_200 * MB, direction: 'grew', since: at(0) },
  danger: 'safe',
  icon: 'cache',
  latest: 9_700 * MB,
  values: series(JOINED, [5_500 * MB, 6_100 * MB, 7_400 * MB, 9_100 * MB, 9_300 * MB, 9_700 * MB], null),
};

const downloads: CategorySeries = {
  category: 'demo.downloads',
  change: { by: 3_000 * MB, direction: 'shrank', since: at(0) },
  danger: 'medium',
  icon: 'download',
  latest: 2_000 * MB,
  values: series(JOINED, [5_000 * MB, 5_000 * MB, 4_200 * MB, 3_100 * MB, 2_400 * MB, 2_000 * MB], null),
};

// Its partial value is never linked, so neither is the one after it, and no run is told.
const logs: CategorySeries = {
  category: 'demo.logs',
  change: null,
  danger: 'low',
  icon: 'log',
  latest: 800 * MB,
  values: series(
    ['none', 'joined', 'joined', 'gap', 'none', 'none'],
    [700 * MB, 700 * MB, 720 * MB, 780 * MB, 760 * MB, 800 * MB],
    4,
  ),
};

export const HISTORY: History = {
  capacity: 500 * GB,
  categories: [caches, downloads, logs],
  pair: { from: at(38), to: at(45) },
  problem: null,
  scans: [...HISTORY_SCANS],
  used,
};

// One scan only: its dot, no line, no category tile (none has a linked value) and no pair to compare.
export const HISTORY_ONE_SCAN: History = {
  capacity: 500 * GB,
  categories: [],
  pair: null,
  problem: null,
  scans: [{ at: at(0), macos: null, partial: false }],
  used: [{ bytes: 212 * GB, link: 'none', partial: false }],
};

// Nothing remembered yet.
export const HISTORY_EMPTY: History = {
  capacity: null,
  categories: [],
  pair: null,
  problem: null,
  scans: [],
  used: [],
};

// The file was written by a newer version: no scan is read.
export const HISTORY_NEWER: History = { ...HISTORY_EMPTY, problem: 'newer' };

// Two scans of the same disk, both of the newest form and read in full, compared: the disk, three places and three
// categories in both directions (every move at the core's 100 MB threshold or more) and a cleaned sum. No note and no
// macOS line: both scans are on one version. Its times are those of the pair asked for.
export const COMPARISON: ScanComparison = {
  categories: [
    { category: 'demo.caches', icon: 'cache', moved: { by: 600 * MB, direction: 'grew' } },
    { category: 'demo.downloads', icon: 'download', moved: { by: 700 * MB, direction: 'shrank' } },
    { category: 'demo.logs', icon: 'log', moved: { by: 150 * MB, direction: 'grew' } },
  ],
  cleaned: 2 * GB,
  disk: { from: 231 * GB, moved: { by: 5 * GB, direction: 'shrank' }, to: 226 * GB },
  from: at(38),
  macos: null,
  min: 100 * MB,
  moreCategories: 0,
  morePlaces: 0,
  notes: [],
  places: [
    { kind: 'app', moved: { by: 3_100 * MB, direction: 'shrank' }, name: 'Video Studio' },
    { kind: 'folder', moved: { by: 1_700 * MB, direction: 'grew' }, name: 'Recordings' },
    { kind: 'app', moved: { by: 120 * MB, direction: 'grew' }, name: 'Chat' },
  ],
  to: at(45),
};

// Like the engine: a reversed pair is swapped, earlier first; nothing for a time not kept or for the same scan twice.
export const compareHistoryScans = (pair: ScanPair): null | ScanComparison => {
  const kept = (time: number): boolean => HISTORY_SCANS.some((scan) => scan.at === time);

  if (!kept(pair.from) || !kept(pair.to) || pair.from === pair.to) {
    return null;
  }

  return { ...COMPARISON, from: Math.min(pair.from, pair.to), to: Math.max(pair.from, pair.to) };
};

// Two scans of the same disk of which nothing moved by the core's threshold: the used space is about the same, no
// list, nothing cleaned.
export const COMPARISON_NOTHING: ScanComparison = {
  ...COMPARISON,
  categories: [],
  cleaned: 0,
  disk: { from: 231 * GB, moved: null, to: 231 * GB + 40 * MB },
  places: [],
};

// A comparison that says less than it might: the earlier scan is of the older form (folders and the used space only),
// one end is partial, the disks differ so the used space is not compared (the core adds that note exactly when there
// is no disk part), and macOS was updated in between. Notes in the core's order.
export const COMPARISON_NOTES: ScanComparison = {
  ...COMPARISON,
  categories: [],
  cleaned: 0,
  disk: null,
  macos: '27.2',
  notes: ['older-scan', 'partial-scan', 'other-disk'],
  places: [{ kind: 'folder', moved: { by: 1_700 * MB, direction: 'grew' }, name: 'Recordings' }],
};
