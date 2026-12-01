import { readFileSync } from 'node:fs';

// The analyzer's reader (plan 057): `npm run analysis:read -- <report>` prints a plain-text summary of a report written
// by `analyze.sh`: where the used space is and what is still unexplained, the biggest places marked as known to
// Fresher or not, the folders with the most items, then held deleted files, snapshots, accounts, volumes and swap.

const USAGE = 'usage: npm run analysis:read -- <report>';

const KNOWN_SECTIONS = [
  'meta',
  'access',
  'df',
  'apfs',
  'snapshots',
  'apfs-snapshots',
  'vm',
  'accounts',
  'held',
  'tree',
  'unreadable',
  'end',
] as const;

const REQUIRED_SECTIONS = ['df', 'tree'] as const;

const BIGGEST_PLACES = 10;
const SITTING_PLACES = 15;
const MOST_ITEMS = 10;

export type Account = {
  readonly home: string;
  readonly label: string;
  readonly readable: boolean;
  readonly uid: string;
};

export type Container = {
  readonly ceilingBytes: number | undefined;
  readonly freeBytes: number | undefined;
  readonly name: string;
  readonly volumes: readonly Volume[];
};

export type Held = { readonly count: number; readonly files: readonly HeldFile[]; readonly totalBytes: number };

// A place a module claims; `ifAppGone` when it claims it only once the app is gone or the user removes the app.
export type KnownPlace = { readonly ifAppGone: boolean; readonly pattern: string };

export type Mark = 'if-app-gone' | 'known' | 'unknown';

export type Parsed = { readonly ok: false; readonly problem: string } | { readonly ok: true; readonly report: Report };

export type Place = TreeEntry & {
  readonly mark: Mark;
  // For a folder, the part its kept children do not explain: the things too small to be named.
  readonly smallerKb: number | undefined;
};

export type Reconciliation = {
  readonly heldBytes: number | undefined;
  readonly lockedAccounts: readonly string[];
  readonly snapshots: readonly string[];
  readonly unexplainedBytes: number | undefined;
  readonly unreadable: readonly Unreadable[];
  readonly usedBytes: number | undefined;
  readonly usedFrom: 'apfs' | 'df' | undefined;
  readonly walkedBytes: number | undefined;
};

export type Report = {
  readonly sections: ReadonlyMap<string, Section>;
  readonly thresholdKb: number | undefined;
  readonly time: string;
  // Sections this reader does not know, in the order they came: listed, never fatal.
  readonly unknown: readonly string[];
  readonly usedKb: number | undefined;
  readonly version: string;
};

export type TreeEntry = {
  readonly items: number;
  readonly kb: number;
  readonly kind: TreeKind;
  readonly path: string;
};

export type Unreadable = { readonly path: string; readonly reason: UnreadableReason };

type HeldFile = {
  readonly bytes: number;
  readonly command: string;
  readonly holders: number;
  readonly path: string;
};

type Section = {
  // The `failed: <tool> <code>` line when the tool behind the section failed.
  readonly failed: string | undefined;
  readonly lines: readonly string[];
  readonly name: string;
};

type TreeKind = 'file' | 'folder' | 'root';

type UnreadableReason = 'not-permitted' | 'permission';

type Volume = {
  readonly bytes: number | undefined;
  readonly container: string;
  readonly name: string;
  readonly roles: readonly string[];
};

const KB = 1024;
const HEADER = 'fresher-analysis';
const FAILED = 'failed: ';
const SECTION = /^## (.+)$/u;
const WHOLE_NUMBER = /^\d+$/u;
const KB_LINE = /^(used-kb|threshold-kb)\t(\d+)$/u;

const isKnownSection = (name: string): boolean => (KNOWN_SECTIONS as readonly string[]).includes(name);

// Splits a report into its sections; `used-kb` and `threshold-kb` are read wherever they stand.
export const parseReport = (text: string): Parsed => {
  const lines = text.split('\n');
  const header = lines[0]?.split('\t') ?? [];
  if (header[0] !== HEADER) {
    return { ok: false, problem: `not a Fresher analysis report: the first line is not "${HEADER}\t…"` };
  }
  const collected = new Map<string, string[]>();
  const unknown: string[] = [];
  let usedKb: number | undefined;
  let thresholdKb: number | undefined;
  let current: string[] | undefined;
  for (const line of lines.slice(1)) {
    const kbLine = KB_LINE.exec(line);
    if (kbLine !== null) {
      const value = Number(kbLine[2]);
      if (kbLine[1] === 'used-kb') {
        usedKb = value;
      } else {
        thresholdKb = value;
      }
      continue;
    }
    const heading = SECTION.exec(line);
    if (heading?.[1] !== undefined) {
      const name = heading[1];
      if (!isKnownSection(name) && !unknown.includes(name)) {
        unknown.push(name);
      }
      current = collected.get(name) ?? [];
      collected.set(name, current);
      continue;
    }
    if (current !== undefined && line !== '') {
      current.push(line);
    }
  }
  const missing = REQUIRED_SECTIONS.filter((name) => !collected.has(name));
  if (missing.length > 0) {
    return {
      ok: false,
      problem: `not a complete report: no ${missing.map((name) => `"${name}"`).join(', no ')} section`,
    };
  }
  const sections = new Map<string, Section>();
  for (const [name, sectionLines] of collected) {
    const failed = sectionLines.find((line) => line.startsWith(FAILED));
    sections.set(name, { failed, lines: sectionLines, name });
  }

  return {
    ok: true,
    report: { sections, thresholdKb, time: header[2] ?? '', unknown, usedKb, version: header[1] ?? '' },
  };
};

// The rows of a section that did not fail, split by tabs.
const rowsOf = (report: Report, name: string): readonly (readonly string[])[] => {
  const section = report.sections.get(name);
  if (section === undefined || section.failed !== undefined) {
    return [];
  }

  return section.lines.map((line) => line.split('\t'));
};

const numberOf = (text: string | undefined): number | undefined =>
  text !== undefined && WHOLE_NUMBER.test(text) ? Number(text) : undefined;

const isTreeKind = (text: string | undefined): text is TreeKind =>
  text === 'root' || text === 'folder' || text === 'file';

export const treeOf = (report: Report): readonly TreeEntry[] =>
  rowsOf(report, 'tree').flatMap(([kind, kb, items, ...path]): TreeEntry[] => {
    const size = numberOf(kb);
    const count = numberOf(items);
    if (!isTreeKind(kind) || size === undefined || count === undefined || path.length === 0) {
      return [];
    }

    return [{ items: count, kb: size, kind, path: path.join('\t') }];
  });

const DEFAULT_ROOT = '/System/Volumes/Data';

// Whether the home `~` is `/Users/<you>`: the report says so only when the default root was walked and the accounts
// list you with the home `~`.
export const homeInUsers = (report: Report): boolean =>
  metaOf(report).get('walked') === DEFAULT_ROOT &&
  accountsOf(report).some((account) => account.label === 'you' && account.home === '~');

// The folder holding a place, as the report writes paths; the home `~` has `/Users` as parent only when it lies there.
export const parentOf = (path: string, homeIsInUsers: boolean): string | undefined => {
  if (path === '/' || path === '') {
    return undefined;
  }
  if (path === '~') {
    return homeIsInUsers ? '/Users' : undefined;
  }
  const cut = path.lastIndexOf('/');
  if (cut < 0) {
    return undefined;
  }

  return cut === 0 ? '/' : path.slice(0, cut);
};

// Each kept place with the part its nearest kept children do not explain, and whether Fresher knows it.
export const placesOf = (
  entries: readonly TreeEntry[],
  places: readonly KnownPlace[],
  homeIsInUsers: boolean,
): readonly Place[] => {
  const byPath = new Map(entries.map((entry) => [entry.path, entry]));
  const explained = new Map<string, number>();
  for (const entry of entries) {
    let up = parentOf(entry.path, homeIsInUsers);
    while (up !== undefined && !byPath.has(up)) {
      up = parentOf(up, homeIsInUsers);
    }
    if (up !== undefined) {
      explained.set(up, (explained.get(up) ?? 0) + entry.kb);
    }
  }

  return entries.map((entry) => ({
    ...entry,
    mark: markOf(entry.path, places),
    smallerKb: entry.kind === 'file' ? undefined : Math.max(0, entry.kb - (explained.get(entry.path) ?? 0)),
  }));
};

// One glob per line; `#` starts a comment, `? ` marks a place claimed only once its app is gone.
export const parseKnownPlaces = (text: string): readonly KnownPlace[] =>
  text
    .split('\n')
    .map((line) => line.replace(/#.*$/u, '').trim())
    .filter((line) => line !== '')
    .map((line) =>
      line.startsWith('? ') ? { ifAppGone: true, pattern: line.slice(2).trim() } : { ifAppGone: false, pattern: line },
    );

const segmentPattern = (segment: string): RegExp =>
  new RegExp(`^${segment.replaceAll(/[.+?^${}()|[\]\\]/gu, String.raw`\$&`).replaceAll('*', '[^/]*')}$`, 'u');

// Whether the pattern's segments match the first segments of the path: the path is the match or lies inside it.
const matchesPrefix = (pattern: readonly string[], path: readonly string[], at: number, from: number): boolean => {
  if (at === pattern.length) {
    return true;
  }
  const segment = pattern[at];
  if (segment === '**') {
    for (let next = from; next <= path.length; next += 1) {
      if (matchesPrefix(pattern, path, at + 1, next)) {
        return true;
      }
    }

    return false;
  }
  const name = path[from];
  if (segment === undefined || name === undefined || !segmentPattern(segment).test(name)) {
    return false;
  }

  return matchesPrefix(pattern, path, at + 1, from + 1);
};

// `*` is any part of one name, `**` any number of folders; a place inside a match is known too.
export const isKnown = (path: string, patterns: readonly string[]): boolean => {
  const segments = path.split('/');

  return patterns.some((pattern) => matchesPrefix(pattern.split('/'), segments, 0, 0));
};

// A place a module always looks at wins over one it claims only once the app is gone.
export const markOf = (path: string, places: readonly KnownPlace[]): Mark => {
  const matching = places.filter((place) => isKnown(path, [place.pattern]));
  if (matching.some((place) => !place.ifAppGone)) {
    return 'known';
  }

  return matching.length > 0 ? 'if-app-gone' : 'unknown';
};

export const unreadableOf = (report: Report): readonly Unreadable[] =>
  rowsOf(report, 'unreadable').flatMap(([reason, ...path]): Unreadable[] =>
    (reason === 'permission' || reason === 'not-permitted') && path.length > 0
      ? [{ path: path.join('\t'), reason }]
      : [],
  );

export const accountsOf = (report: Report): readonly Account[] =>
  rowsOf(report, 'accounts').flatMap(([label, uid, home, readable]): Account[] =>
    label !== undefined && uid !== undefined && home !== undefined
      ? [{ home, label, readable: readable === 'yes', uid }]
      : [],
  );

export const heldOf = (report: Report): Held | undefined => {
  const rows = rowsOf(report, 'held');
  const total = rows.find(([first]) => first === 'total');
  const totalBytes = numberOf(total?.[1]);
  if (totalBytes === undefined) {
    return undefined;
  }
  const files = rows.flatMap(([bytes, holders, command, ...path]): HeldFile[] => {
    const size = numberOf(bytes);
    const count = numberOf(holders);

    return size !== undefined && count !== undefined && command !== undefined && path.length > 0
      ? [{ bytes: size, command, holders: count, path: path.join('\t') }]
      : [];
  });

  return { count: numberOf(total?.[2]) ?? files.length, files, totalBytes };
};

const SNAPSHOT_NAME = /Name:\s+(\S.*)$/u;

// The snapshots' names, from `tmutil` and from `diskutil`, each once.
export const snapshotsOf = (report: Report): readonly string[] => {
  const fromTmutil = rowsOf(report, 'snapshots')
    .map((row) => row.join('\t').trim())
    .filter((line) => line !== '' && !line.startsWith('Snapshots for'));
  const fromDiskutil = rowsOf(report, 'apfs-snapshots').flatMap((row) => {
    const name = SNAPSHOT_NAME.exec(row.join('\t'))?.[1]?.trim();

    return name === undefined ? [] : [name];
  });

  return [...new Set([...fromTmutil, ...fromDiskutil])];
};

const isRecord = (value: unknown): value is Readonly<Record<string, unknown>> =>
  typeof value === 'object' && value !== null && !Array.isArray(value);

const arrayOf = (value: unknown): readonly unknown[] => (Array.isArray(value) ? (value as unknown[]) : []);

const bytesOf = (value: unknown): number | undefined =>
  typeof value === 'number' && Number.isFinite(value) ? value : undefined;

const textOf = (value: unknown): string => (typeof value === 'string' ? value : '?');

// The APFS containers and volumes from the JSON `plutil` wrote; nothing when it failed or does not parse.
export const containersOf = (report: Report): readonly Container[] => {
  const text = rowsOf(report, 'apfs')
    .map((row) => row.join('\t'))
    .join('\n');
  if (text === '') {
    return [];
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return [];
  }
  if (!isRecord(parsed)) {
    return [];
  }

  return arrayOf(parsed.Containers)
    .filter(isRecord)
    .map((container) => {
      const name = textOf(container.ContainerReference);

      return {
        ceilingBytes: bytesOf(container.CapacityCeiling),
        freeBytes: bytesOf(container.CapacityFree),
        name,
        volumes: arrayOf(container.Volumes)
          .filter(isRecord)
          .map((volume) => ({
            bytes: bytesOf(volume.CapacityInUse),
            container: name,
            name: textOf(volume.Name),
            roles: arrayOf(volume.Roles).filter((role): role is string => typeof role === 'string'),
          })),
      };
    });
};

// The Data volume of the startup disk: in the container that also holds the System volume, else the first one.
const dataVolumeOf = (containers: readonly Container[]): undefined | Volume => {
  const volumes = containers.flatMap((container) =>
    container.volumes.map((volume) => ({
      startup: container.volumes.some((other) => other.roles.includes('System')),
      volume,
    })),
  );
  const data = volumes.filter(({ volume }) => volume.roles.includes('Data') && volume.bytes !== undefined);

  return (data.find(({ startup }) => startup) ?? data[0])?.volume;
};

export const reconcile = (report: Report): Reconciliation => {
  const data = dataVolumeOf(containersOf(report));
  const usedFromDf = report.usedKb !== undefined && report.usedKb > 0 ? report.usedKb * KB : undefined;
  const usedBytes = data?.bytes ?? usedFromDf;
  const usedFrom = data?.bytes === undefined ? (usedFromDf === undefined ? undefined : 'df') : 'apfs';
  const root = treeOf(report).find((entry) => entry.kind === 'root');
  const walkedBytes = root === undefined ? undefined : root.kb * KB;
  const heldBytes = heldOf(report)?.totalBytes;
  const unexplainedBytes =
    usedBytes === undefined || walkedBytes === undefined ? undefined : usedBytes - walkedBytes - (heldBytes ?? 0);

  return {
    heldBytes,
    lockedAccounts: accountsOf(report)
      .filter((account) => account.label !== 'you' && !account.readable)
      .map((account) => account.label),
    snapshots: snapshotsOf(report),
    unexplainedBytes,
    unreadable: unreadableOf(report),
    usedBytes,
    usedFrom,
    walkedBytes,
  };
};

// Decimal units, as macOS shows sizes.
export const formatSize = (bytes: number): string => {
  const sign = bytes < 0 ? '-' : '';
  const size = Math.abs(bytes);
  if (size >= 1e9) {
    return `${sign}${(size / 1e9).toFixed(1)} GB`;
  }
  if (size >= 1e6) {
    return `${sign}${String(Math.round(size / 1e6))} MB`;
  }

  return `${sign}${String(Math.round(size / 1e3))} KB`;
};

const sizeOrUnknown = (bytes: number | undefined): string => (bytes === undefined ? 'unknown' : formatSize(bytes));

const count = (value: number): string => value.toLocaleString('en-US');

const plural = (value: number, one: string, many: string): string => `${count(value)} ${value === 1 ? one : many}`;

const metaOf = (report: Report): ReadonlyMap<string, string> =>
  new Map(
    rowsOf(report, 'meta').flatMap(([key, ...value]): [string, string][] =>
      key === undefined ? [] : [[key, value.join('\t')]],
    ),
  );

const failures = (report: Report): readonly string[] =>
  [...report.sections.values()].flatMap((section) =>
    section.failed === undefined ? [] : [`  ${section.name}: ${section.failed}`],
  );

const REASONS: Readonly<Record<UnreadableReason, string>> = {
  'not-permitted': 'not permitted (Full Disk Access or a system protection)',
  permission: 'no permission (another account or root)',
};

const headerLines = (report: Report): readonly string[] => {
  const meta = metaOf(report);
  const access = rowsOf(report, 'access').find(([key]) => key === 'full-disk-access')?.[1] ?? 'not in the report';
  const lines = [
    `Fresher analysis ${report.time} (format ${report.version})`,
    `macOS ${meta.get('macos') ?? '?'} (${meta.get('build') ?? '?'}), ${meta.get('arch') ?? '?'}, ${
      meta.get('root') === 'yes' ? 'as root' : 'without root'
    }, walked ${meta.get('walked') ?? '?'}`,
    `Full Disk Access: ${access}${access === 'no' ? ' (the folders only it opens were not read)' : ''}`,
  ];
  if (report.thresholdKb !== undefined) {
    lines.push(`Named places: at least ${formatSize(report.thresholdKb * KB)}`);
  }
  if (report.unknown.length > 0) {
    lines.push(`Sections this reader does not know: ${report.unknown.join(', ')}`);
  }
  const failed = failures(report);
  if (failed.length > 0) {
    lines.push('Failed sections:', ...failed);
  }

  return lines;
};

const row = (label: string, value: string): string => `  ${label.padEnd(28)}${value.padStart(10)}`;

const reconciliationLines = (report: Report): readonly string[] => {
  const result = reconcile(report);
  const lines = [
    'Where the used space is',
    row(
      `Data volume used${result.usedFrom === undefined ? '' : ` (${result.usedFrom})`}`,
      sizeOrUnknown(result.usedBytes),
    ),
    row('The walk found', sizeOrUnknown(result.walkedBytes)),
    row('Held deleted files', sizeOrUnknown(result.heldBytes)),
    row('Unexplained', sizeOrUnknown(result.unexplainedBytes)),
  ];
  const suspects = [
    result.snapshots.length > 0
      ? `${plural(result.snapshots.length, 'local snapshot', 'local snapshots')} (their size needs root)`
      : '',
    result.unreadable.length > 0 ? plural(result.unreadable.length, 'unreadable place', 'unreadable places') : '',
    result.lockedAccounts.length > 0
      ? `${plural(result.lockedAccounts.length, 'account', 'accounts')} not readable (${result.lockedAccounts.join(', ')})`
      : '',
  ].filter((text) => text !== '');
  if (suspects.length > 0) {
    lines.push(`    may be in: ${suspects.join('; ')}`);
  }
  if (result.unreadable.length > 0) {
    lines.push('', 'Unreadable places');
    for (const reason of ['permission', 'not-permitted'] as const) {
      const paths = result.unreadable.filter((place) => place.reason === reason);
      if (paths.length > 0) {
        lines.push(`  ${REASONS[reason]}:`, ...paths.map((place) => `    ${place.path}`));
      }
    }
  }

  return lines;
};

const MARKS: Readonly<Record<Mark, string>> = {
  'if-app-gone': 'if app gone',
  known: 'Fresher knows',
  unknown: 'unknown',
};

// The space that sits in a place itself: a file whole, a folder its part its named children do not explain.
export const ownKb = (place: Place): number => place.smallerKb ?? place.kb;

// The places ranked by their own space, so the leaves come before the folders that only hold them.
export const whereSpaceSits = (places: readonly Place[]): readonly Place[] =>
  places
    .filter((place) => ownKb(place) > 0)
    .toSorted((a, b) => ownKb(b) - ownKb(a) || a.path.localeCompare(b.path))
    .slice(0, SITTING_PLACES);

export const biggestPlaces = (places: readonly Place[]): readonly Place[] =>
  places
    .filter((place) => place.kind !== 'root')
    .toSorted((a, b) => b.kb - a.kb || a.path.localeCompare(b.path))
    .slice(0, BIGGEST_PLACES);

const placeRow = (place: Place): string =>
  `  ${formatSize(place.kb * KB).padStart(9)}  ${(place.smallerKb === undefined ? 'file' : formatSize(place.smallerKb * KB)).padStart(9)}  ${count(place.items).padStart(11)}  ${MARKS[place.mark].padEnd(13)}  ${place.path}`;

const placeTable = (title: string, places: readonly Place[], legend: readonly string[]): readonly string[] =>
  places.length === 0
    ? [title, '  none named']
    : [
        `${title} (${String(places.length)})`,
        `  ${'size'.padStart(9)}  ${'smaller'.padStart(9)}  ${'items'.padStart(11)}  ${'mark'.padEnd(13)}  path`,
        ...places.map(placeRow),
        ...legend,
      ];

const sittingLines = (places: readonly Place[]): readonly string[] =>
  placeTable('Where the space sits', whereSpaceSits(places), [
    '  (smaller: the part of a folder its named children do not explain, its own space; a file counts whole;',
    '   if app gone: Fresher claims it only once its app is removed)',
  ]);

const placeLines = (places: readonly Place[]): readonly string[] =>
  placeTable('Biggest places', biggestPlaces(places), []);

const itemLines = (places: readonly Place[]): readonly string[] => {
  const most = places
    .filter((place) => place.kind === 'folder')
    .toSorted((a, b) => b.items - a.items || a.path.localeCompare(b.path))
    .slice(0, MOST_ITEMS);

  return [
    'Folders with the most items',
    ...(most.length === 0
      ? ['  none named']
      : most.map(
          (place) => `  ${count(place.items).padStart(11)}  ${formatSize(place.kb * KB).padStart(9)}  ${place.path}`,
        )),
  ];
};

const failedOr = (report: Report, name: string, lines: readonly string[]): readonly string[] => {
  const section = report.sections.get(name);
  if (section === undefined) {
    return ['  not in the report'];
  }

  return section.failed === undefined ? lines : [`  ${section.failed}`];
};

const heldLines = (report: Report): readonly string[] => {
  const held = heldOf(report);
  const lines =
    held === undefined
      ? ['  no total in the section']
      : [
          `  ${formatSize(held.totalBytes)} in ${plural(held.count, 'file', 'files')}; the space comes back when the process ends`,
          ...held.files.map(
            (file) =>
              `  ${formatSize(file.bytes).padStart(9)}  ${file.command} (${plural(file.holders, 'holder', 'holders')})  ${file.path}`,
          ),
        ];

  return ['Held deleted files', ...failedOr(report, 'held', lines)];
};

const snapshotLines = (report: Report): readonly string[] => {
  const names = snapshotsOf(report);

  return [
    `Local snapshots (${String(names.length)})`,
    ...failedOr(report, 'snapshots', names.length === 0 ? ['  none'] : names.map((name) => `  ${name}`)),
  ];
};

const accountLines = (report: Report): readonly string[] => [
  'Accounts',
  ...failedOr(
    report,
    'accounts',
    accountsOf(report).map(
      (account) =>
        `  ${account.label.padEnd(12)} uid ${account.uid.padEnd(6)} ${account.home}  ${account.readable ? 'readable' : 'not readable'}`,
    ),
  ),
];

const volumeLines = (report: Report): readonly string[] => {
  const containers = containersOf(report);
  const lines = containers.flatMap((container) => [
    `  ${container.name}: ${sizeOrUnknown(container.ceilingBytes)}, ${sizeOrUnknown(container.freeBytes)} free`,
    ...container.volumes.map(
      (volume) =>
        `    ${sizeOrUnknown(volume.bytes).padStart(9)}  ${volume.name}${volume.roles.length > 0 ? ` (${volume.roles.join(', ')})` : ''}`,
    ),
  ]);

  return ['APFS volumes', ...failedOr(report, 'apfs', lines.length === 0 ? ['  the JSON could not be read'] : lines)];
};

const swapLines = (report: Report): readonly string[] => {
  const lines = rowsOf(report, 'vm').map(([first, bytes, name]) => {
    const size = numberOf(bytes);

    return first === 'file' && size !== undefined && name !== undefined
      ? `  ${formatSize(size).padStart(9)}  ${name}`
      : `  ${[first, bytes, name].filter((part) => part !== undefined).join('\t')}`;
  });

  return ['Swap and sleep image', ...failedOr(report, 'vm', lines.length === 0 ? ['  nothing'] : lines)];
};

export const summarise = (report: Report, known: readonly KnownPlace[]): string => {
  const places = placesOf(treeOf(report), known, homeInUsers(report));
  const blocks = [
    headerLines(report),
    reconciliationLines(report),
    sittingLines(places),
    placeLines(places),
    itemLines(places),
    heldLines(report),
    snapshotLines(report),
    accountLines(report),
    volumeLines(report),
    swapLines(report),
  ];

  return `${blocks.map((block) => block.join('\n')).join('\n\n')}\n`;
};

export type Outcome = { readonly code: 0 | 1 | 2; readonly text: string };

// Reads the report and the known places; the text goes to stdout on success, to stderr otherwise.
export const run = (args: readonly string[], read: (file: string) => string, knownPlaces: string): Outcome => {
  const [file, ...rest] = args;
  if (file === undefined || rest.length > 0) {
    return { code: 2, text: USAGE };
  }
  let text: string;
  try {
    text = read(file);
  } catch (error) {
    return { code: 1, text: `cannot read ${file}: ${error instanceof Error ? error.message : String(error)}` };
  }
  const parsed = parseReport(text);
  if (!parsed.ok) {
    return { code: 1, text: `${file}: ${parsed.problem}` };
  }

  return { code: 0, text: summarise(parsed.report, parseKnownPlaces(knownPlaces)) };
};

if (import.meta.main) {
  const knownPlaces = readFileSync(new URL('known-places.txt', import.meta.url), 'utf8');
  const outcome = run(process.argv.slice(2), (file) => readFileSync(file, 'utf8'), knownPlaces);
  if (outcome.code === 0) {
    process.stdout.write(outcome.text);
  } else {
    process.stderr.write(`read: ${outcome.text}\n`);
  }
  process.exitCode = outcome.code;
}
