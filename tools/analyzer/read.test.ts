import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { describe, it } from 'node:test';

import {
  accountsOf,
  biggestPlaces,
  containersOf,
  formatSize,
  heldOf,
  homeInUsers,
  isKnown,
  markOf,
  ownKb,
  parentOf,
  parseKnownPlaces,
  parseReport,
  placesOf,
  reconcile,
  type Report,
  run,
  snapshotsOf,
  summarise,
  treeOf,
  unreadableOf,
  whereSpaceSits,
} from './read.ts';

const FIXTURE = readFileSync(new URL('fixtures/report.txt', import.meta.url), 'utf8');
const KNOWN_PLACES = parseKnownPlaces(readFileSync(new URL('known-places.txt', import.meta.url), 'utf8'));

const reportOf = (text: string): Report => {
  const parsed = parseReport(text);
  if (!parsed.ok) {
    throw new Error(parsed.problem);
  }

  return parsed.report;
};

const minimal = (...sections: readonly string[]): string =>
  ['fresher-analysis\t1\t20261201-101500', '## df', 'Filesystem 1024-blocks Used', ...sections].join('\n');

const TREE = ['## tree', 'used-kb\t1000', 'threshold-kb\t10', 'root\t500\t9\t/'];

const fixture = reportOf(FIXTURE);

const fixturePlaces = placesOf(treeOf(fixture), KNOWN_PLACES, true);

const pathsOf = (places: readonly { readonly path: string }[]): readonly string[] => places.map((place) => place.path);

describe('read', () => {
  describe('negative cases', () => {
    it('reports a missing file and exits with 1', () => {
      const outcome = run(
        ['missing.txt'],
        () => {
          throw new Error('ENOENT: no such file or directory');
        },
        '',
      );

      assert.equal(outcome.code, 1);
      assert.match(outcome.text, /^cannot read missing\.txt: ENOENT/u);
    });

    it('asks for exactly one report', () => {
      assert.equal(run([], () => '', '').code, 2);
      assert.equal(run(['a', 'b'], () => '', '').code, 2);
    });

    it('refuses a file that is not a report', () => {
      const outcome = run(['notes.txt'], () => 'hello\n## df\n## tree\n', '');

      assert.equal(outcome.code, 1);
      assert.match(outcome.text, /not a Fresher analysis report/u);
    });

    it('refuses a report without a tree section', () => {
      const parsed = parseReport(minimal());

      assert.deepEqual(parsed, { ok: false, problem: 'not a complete report: no "tree" section' });
    });

    it('refuses a report without df and tree sections, naming both', () => {
      const parsed = parseReport('fresher-analysis\t1\t20261201-101500\n## meta\nroot\tno\n');

      assert.deepEqual(parsed, { ok: false, problem: 'not a complete report: no "df", no "tree" section' });
    });

    it('keeps a failed section as failed and reads none of its rows', () => {
      const report = reportOf(minimal('## held', 'failed: lsof 2', ...TREE));

      assert.equal(report.sections.get('held')?.failed, 'failed: lsof 2');
      assert.equal(heldOf(report), undefined);
      assert.match(summarise(report, []), /Failed sections:\n {2}held: failed: lsof 2/u);
    });

    it('reads a failed walk as an unknown walked size', () => {
      const report = reportOf(minimal('## tree', 'used-kb\t1000', 'threshold-kb\t10', 'failed: du 2'));

      assert.deepEqual(treeOf(report), []);
      assert.equal(reconcile(report).walkedBytes, undefined);
      assert.equal(reconcile(report).unexplainedBytes, undefined);
    });

    it('lists an unknown section without failing', () => {
      const report = reportOf(minimal('## gpu', 'vram\t8', ...TREE));

      assert.deepEqual(report.unknown, ['gpu']);
      assert.match(summarise(report, []), /Sections this reader does not know: gpu/u);
    });

    it('reads an APFS section that is not JSON as no volumes', () => {
      const report = reportOf(minimal('## apfs', '{not json', ...TREE));

      assert.deepEqual(containersOf(report), []);
      assert.equal(reconcile(report).usedFrom, 'df');
    });

    it('does not take a sibling whose name only starts like a known place', () => {
      assert.equal(isKnown('~/Library/CachesX', ['~/Library/Caches/*']), false);
      assert.equal(isKnown('~/Library/CachesX/a', ['~/Library/Caches/*']), false);
      assert.equal(isKnown('~/code/node_modules_old', ['**/node_modules']), false);
    });

    it('does not take the folder above a pattern that needs one more name', () => {
      assert.equal(isKnown('~/Library/Caches', ['~/Library/Caches/*']), false);
    });

    it('marks a place no pattern matches as unknown', () => {
      assert.equal(markOf('~/Library/Containers/com.example.chat', KNOWN_PLACES), 'unknown');
      assert.equal(markOf('/Library/Developer/CoreSimulator/Volumes', KNOWN_PLACES), 'unknown');
    });

    it('has no parent for the root', () => {
      assert.equal(parentOf('/', true), undefined);
    });

    it('does not put the home in /Users when the report does not say it lies there', () => {
      assert.equal(parentOf('~', false), undefined);
      const walkedElsewhere = FIXTURE.replace('walked\t/System/Volumes/Data', 'walked\t/Volumes/Backup');
      const withoutYou = FIXTURE.replace('you\t501\t~\tyes\n', '');

      assert.equal(homeInUsers(reportOf(walkedElsewhere)), false);
      assert.equal(homeInUsers(reportOf(withoutYou)), false);
    });

    it('leaves the home out of /Users when it may lie elsewhere', () => {
      const places = new Map(placesOf(treeOf(fixture), KNOWN_PLACES, false).map((place) => [place.path, place]));

      assert.equal(places.get('/Users')?.smallerKb, 262_600_000 - 2_500_000);
    });

    it('leaves out of where the space sits a folder its named children explain whole', () => {
      const sitting = pathsOf(whereSpaceSits(fixturePlaces));

      assert.equal(sitting.includes('~/Library/Containers/com.example.chat'), false);
      assert.equal(sitting.includes('/Users'), false);
    });
  });

  describe('positive cases', () => {
    it('reads the header, the threshold and the used size inside the tree section', () => {
      assert.equal(fixture.version, '1');
      assert.equal(fixture.time, '20261201-101500');
      assert.equal(fixture.usedKb, 402_343_750);
      assert.equal(fixture.thresholdKb, 2_011_718);
      assert.deepEqual(fixture.unknown, []);
    });

    it('reconciles the used space with the walk, the held files and the rest', () => {
      const result = reconcile(fixture);

      assert.equal(result.usedFrom, 'apfs');
      assert.equal(result.usedBytes, 412_000_000_000);
      assert.equal(result.walkedBytes, 360_000_000_000);
      assert.equal(result.heldBytes, 4_297_064_448);
      assert.equal(result.unexplainedBytes, 412_000_000_000 - 360_000_000_000 - 4_297_064_448);
      assert.deepEqual(result.lockedAccounts, ['account-1']);
      assert.equal(result.snapshots.length, 2);
    });

    it('falls back to df when the APFS section failed', () => {
      const report = reportOf(minimal('## apfs', 'failed: diskutil 1', ...TREE));
      const result = reconcile(report);

      assert.equal(result.usedFrom, 'df');
      assert.equal(result.usedBytes, 1000 * 1024);
      assert.equal(result.unexplainedBytes, 500 * 1024);
    });

    it('takes the Data volume of the startup container', () => {
      const apfs = JSON.stringify({
        Containers: [
          { ContainerReference: 'disk5', Volumes: [{ CapacityInUse: 7, Name: 'External', Roles: ['Data'] }] },
          {
            ContainerReference: 'disk3',
            Volumes: [
              { CapacityInUse: 1, Name: 'Macintosh HD', Roles: ['System'] },
              { CapacityInUse: 42, Name: 'Data', Roles: ['Data'] },
            ],
          },
        ],
      });

      assert.equal(reconcile(reportOf(minimal('## apfs', apfs, ...TREE))).usedBytes, 42);
    });

    it('lists the unreadable places with their reason', () => {
      assert.deepEqual(unreadableOf(fixture), [
        { path: '/Library/Application Support/com.apple.TCC', reason: 'not-permitted' },
        { path: '/Users/account-1', reason: 'permission' },
        { path: '~/Library/Mail', reason: 'not-permitted' },
      ]);
    });

    it('finds the part of each folder its kept children do not explain', () => {
      const places = new Map(fixturePlaces.map((place) => [place.path, place]));

      assert.equal(places.get('~/Library/Application Support')?.smallerKb, 61_000_000 - 52_000_000 - 2_600_000);
      assert.equal(places.get('~/Library/Containers/com.example.chat')?.smallerKb, 0);
      assert.equal(places.get('~')?.smallerKb, 260_000_000 - 200_000_000 - 9_000_000 - 12_000_000 - 26_000_000);
      assert.equal(places.get('/Users')?.smallerKb, 262_600_000 - 2_500_000 - 260_000_000);
      assert.equal(places.get('/')?.smallerKb, 351_562_500 - 262_600_000 - 30_000_000 - 45_000_000 - 6_500_000);
      assert.equal(places.get('~/Movies/export.mov')?.smallerKb, undefined);
    });

    it('marks the places Fresher knows, those it claims once the app is gone, and the rest', () => {
      const marks = new Map(fixturePlaces.map((place) => [place.path, place.mark]));

      assert.equal(marks.get('~/Library/Caches/com.example.browser'), 'known');
      assert.equal(marks.get('~/Projects/shop/node_modules'), 'known');
      assert.equal(marks.get('~/Downloads/video-course.zip'), 'known');
      assert.equal(marks.get('~/Library/Application Support/JetBrains/WebStorm2024.1'), 'known');
      assert.equal(marks.get('~/Library/Application Support/com.example.sync'), 'if-app-gone');
      assert.equal(marks.get('/Applications/Xcode.app'), 'if-app-gone');
      assert.equal(marks.get('~/Library/Containers'), 'unknown');
      assert.equal(marks.get('~/Movies/export.mov'), 'unknown');
    });

    it('matches globs: one name for *, any folders for **, and places inside a match', () => {
      assert.equal(isKnown('~/Library/Caches/com.example.a', ['~/Library/Caches/*']), true);
      assert.equal(isKnown('~/Library/Caches/com.example.a/deep/file', ['~/Library/Caches/*']), true);
      assert.equal(isKnown('~/node_modules', ['**/node_modules']), true);
      assert.equal(isKnown('/opt/work/a/b/node_modules/x', ['**/node_modules']), true);
      assert.equal(isKnown('/Applications/Tools/Editor.app', ['/Applications/*/*.app']), true);
      assert.equal(isKnown('/private/var/folders/ab/cd123/T', ['/private/var/folders/*/*/T']), true);
    });

    it('reads the known places, comments and marks', () => {
      assert.deepEqual(parseKnownPlaces('# app-caches\n~/Library/Caches/* # every app\n\n? /Applications/*.app\n'), [
        { ifAppGone: false, pattern: '~/Library/Caches/*' },
        { ifAppGone: true, pattern: '/Applications/*.app' },
      ]);
    });

    it('puts the home in /Users when the default root was walked and you are listed with ~', () => {
      assert.equal(homeInUsers(fixture), true);
      assert.equal(parentOf('~', true), '/Users');
    });

    it('ranks where the space sits by the own part of each place, leaves first', () => {
      const sitting = whereSpaceSits(fixturePlaces);

      assert.equal(sitting.length, 15);
      assert.deepEqual(pathsOf(sitting.slice(0, 3)), [
        '~/Library/Containers/com.example.chat/Data',
        '~/Library/Application Support/com.example.sync',
        '~/Movies/export.mov',
      ]);
      assert.deepEqual(
        sitting.map(ownKb),
        sitting.map(ownKb).toSorted((a, b) => b - a),
      );
    });

    it('counts a file whole where the space sits', () => {
      const file = fixturePlaces.find((place) => place.path === '~/Movies/export.mov');

      assert.equal(file === undefined ? undefined : ownKb(file), 24_000_000);
    });

    it('ranks the ten biggest places, the root left out', () => {
      const biggest = biggestPlaces(fixturePlaces);

      assert.equal(biggest.length, 10);
      assert.deepEqual(pathsOf(biggest.slice(0, 3)), ['/Users', '~', '~/Library']);
      assert.equal(pathsOf(biggest).includes('/'), false);
    });

    it('ranks the folders with the most items', () => {
      const text = summarise(fixture, KNOWN_PLACES);
      const block = text.slice(text.indexOf('Folders with the most items')).split('\n\n')[0] ?? '';

      assert.equal(block.split('\n').length, 11);
      assert.match(block, /2,100,000 +53\.2 GB {2}~\/Library\/Application Support\/com\.example\.sync/u);
    });

    it('reads the held deleted files and their total', () => {
      assert.deepEqual(heldOf(fixture), {
        count: 3,
        files: [{ bytes: 4_294_967_296, command: 'recorder', holders: 1, path: '~/Movies/.capture-0001.mov' }],
        totalBytes: 4_297_064_448,
      });
    });

    it('reads the snapshots once, from tmutil and diskutil', () => {
      assert.deepEqual(snapshotsOf(fixture), [
        'com.apple.TimeMachine.2026-11-29-221502.local',
        'com.apple.TimeMachine.2026-11-30-221455.local',
      ]);
    });

    it('reads the accounts', () => {
      assert.deepEqual(accountsOf(fixture), [
        { home: '~', label: 'you', readable: true, uid: '501' },
        { home: '/Users/account-1', label: 'account-1', readable: false, uid: '502' },
      ]);
    });

    it('reads every APFS volume with its role and size', () => {
      const [container] = containersOf(fixture);

      assert.equal(container?.name, 'disk3');
      assert.equal(container.volumes.length, 6);
      assert.deepEqual(container.volumes[3], {
        bytes: 412_000_000_000,
        container: 'disk3',
        name: 'Data',
        roles: ['Data'],
      });
    });

    it('formats sizes in decimal GB with one decimal and whole MB', () => {
      assert.equal(formatSize(412_000_000_000), '412.0 GB');
      assert.equal(formatSize(4_297_064_448), '4.3 GB');
      assert.equal(formatSize(512_000_000), '512 MB');
      assert.equal(formatSize(-2_000_000_000), '-2.0 GB');
    });

    it('prints the summary with the reconciliation first', () => {
      const outcome = run(
        ['report.txt'],
        () => FIXTURE,
        readFileSync(new URL('known-places.txt', import.meta.url), 'utf8'),
      );

      assert.equal(outcome.code, 0);
      assert.match(outcome.text, /Full Disk Access: no/u);
      assert.match(outcome.text, /Data volume used \(apfs\) +412\.0 GB/u);
      assert.match(outcome.text, /The walk found +360\.0 GB/u);
      assert.match(outcome.text, /Unexplained +47\.7 GB/u);
      assert.match(
        outcome.text,
        /may be in: 2 local snapshots .*; 3 unreadable places; 1 account not readable \(account-1\)/u,
      );
      assert.match(outcome.text, /vm\.swapusage: total = 3072\.00M/u);
      assert.ok(outcome.text.indexOf('Where the used space is') < outcome.text.indexOf('Where the space sits'));
      assert.ok(outcome.text.indexOf('Where the space sits') < outcome.text.indexOf('Biggest places (10)'));
    });
  });
});
