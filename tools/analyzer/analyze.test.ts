import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import {
  chmodSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  realpathSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { after, before, describe, it } from 'node:test';

const SCRIPT = path.join(import.meta.dirname, 'analyze.sh');
const FAKE_BIN = path.join(import.meta.dirname, 'fixtures', 'bin');
const NOW = '20261201-120000';
const REPORT_NAME = `fresher-analysis-${NOW}.txt`;
const KB = 1024;
const MB = 1024 * KB;
const SECTIONS = [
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
];

type Fixture = {
  readonly base: string;
  readonly home: string;
  readonly outside: string;
  readonly root: string;
  readonly vm: string;
};

type Run = {
  readonly out: string;
  readonly status: null | number;
  readonly stderr: string;
  readonly temp: string;
};

let fixture: Fixture;
let runCount = 0;

// A small Mac: a home with a folder of many small files, a big file, a small file, a link out of the root, another
// account's home and an unreadable folder at the top. A few MB in all.
function buildFixture(): Fixture {
  const base = realpathSync(mkdtempSync(path.join(tmpdir(), 'fresher-analyzer-')));
  const root = path.join(base, 'root');
  const home = path.join(root, 'Users', 'me');
  const outside = path.join(base, 'outside');
  const vm = path.join(base, 'vm');

  mkdirSync(path.join(home, 'Library', 'Safari'), { recursive: true });
  for (let i = 0; i < 300; i += 1) {
    writeSized(path.join(home, 'Library', 'Caches', 'many', `item-${String(i)}.cache`), 20 * KB);
  }
  writeSized(path.join(home, 'Movies', 'big.mov'), 3 * MB);
  writeSized(path.join(home, 'Documents', 'tiny-note.txt'), 10 * KB);
  writeSized(path.join(root, 'Users', 'alice', 'Documents', 'data.bin'), 2 * MB);
  writeSized(path.join(root, 'locked', 'hidden.bin'), 2 * MB);
  chmodSync(path.join(root, 'locked'), 0o000);
  writeSized(path.join(outside, 'escaped.bin'), 3 * MB);
  symlinkSync(outside, path.join(home, 'link-out'));
  writeSized(path.join(vm, 'swapfile0'), 64 * KB);

  return { base, home, outside, root, vm };
}

// Every file and folder under a folder, the unreadable ones left out.
function listTree(dir: string): string[] {
  let entries: string[];
  try {
    entries = readdirSync(dir);
  } catch {
    return [];
  }

  return entries.flatMap((name) => {
    const full = path.join(dir, name);

    return [full, ...listTree(full)];
  });
}

function runAnalyzer(args: readonly string[], env: Readonly<Record<string, string>> = {}, out?: string): Run {
  runCount += 1;
  const outDir = out ?? path.join(fixture.base, `out-${String(runCount)}`);
  const temp = path.join(fixture.base, `temp-${String(runCount)}`);
  mkdirSync(outDir, { recursive: true });
  mkdirSync(temp);
  const result = spawnSync('/bin/bash', [SCRIPT, ...args], {
    encoding: 'utf8',
    env: {
      ANALYZE_BIN: FAKE_BIN,
      ANALYZE_NOW: NOW,
      ANALYZE_OUT: outDir,
      ANALYZE_ROOT: fixture.root,
      ANALYZE_VM: fixture.vm,
      // dscl names homes as the Mac sees them; the walked root holds them under the same path.
      FAKE_HOME: '/Users/me',
      HOME: fixture.home,
      LC_ALL: 'C',
      PATH: '/usr/bin:/bin:/usr/sbin:/sbin',
      TMPDIR: temp,
      ...env,
    },
  });

  return { out: outDir, status: result.status, stderr: result.stderr, temp };
}

function section(report: string, name: string): string[] {
  const lines = report.split('\n');
  const start = lines.indexOf(`## ${name}`);
  assert.notEqual(start, -1, `no section ${name}`);
  const end = lines.findIndex((line, i) => i > start && line.startsWith('## '));

  return lines.slice(start + 1, end === -1 ? undefined : end);
}

function treeRow(report: string, place: string): string[] | undefined {
  return section(report, 'tree')
    .map((line) => line.split('\t'))
    .find((fields) => fields[3] === place);
}

function writeSized(file: string, bytes: number): void {
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(file, Buffer.alloc(bytes, 'x'));
}

describe('analyze.sh', () => {
  let report = '';
  let main: Run;
  let treeBefore: string[];

  before(() => {
    fixture = buildFixture();
    treeBefore = listTree(fixture.base);
    main = runAnalyzer(['--threshold-mb', '1']);
    report = readFileSync(path.join(main.out, REPORT_NAME), 'utf8');
  });

  after(() => {
    chmodSync(path.join(fixture.root, 'locked'), 0o755);
    rmSync(fixture.base, { force: true, recursive: true });
  });

  describe('negative cases', () => {
    it('an_unknown_option_fails_with_usage_and_writes_no_report', () => {
      const run = runAnalyzer(['--everything']);
      assert.equal(run.status, 2);
      assert.match(run.stderr, /unknown option: --everything/);
      assert.match(run.stderr, /Usage: bash analyze\.sh/);
      assert.deepEqual(readdirSync(run.out), []);
    });

    it('a_threshold_that_is_not_a_whole_number_fails', () => {
      const run = runAnalyzer(['--threshold-mb', 'abc']);
      assert.equal(run.status, 2);
      assert.match(run.stderr, /Usage: bash analyze\.sh/);
      assert.deepEqual(readdirSync(run.out), []);
    });

    it('a_failing_tool_leaves_its_failed_line_and_the_rest_of_the_report', () => {
      const run = runAnalyzer(['--threshold-mb', '1'], { FAKE_FAIL: 'tmutil' });
      assert.equal(run.status, 0);
      const failed = readFileSync(path.join(run.out, REPORT_NAME), 'utf8');
      assert.deepEqual(section(failed, 'snapshots'), ['failed: tmutil 3']);
      assert.ok(
        section(failed, 'apfs-snapshots').some((line) =>
          line.includes('com.apple.TimeMachine.2026-11-30-120000.local'),
        ),
      );
      assert.deepEqual(
        failed.split('\n').filter((line) => line.startsWith('## ')),
        SECTIONS.map((name) => `## ${name}`),
      );
    });

    it('the_sealed_system_snapshot_of_slash_is_not_listed', () => {
      const listed = [...section(report, 'snapshots'), ...section(report, 'apfs-snapshots')];
      assert.ok(listed.every((line) => !line.includes('com.apple.os.update-FIXTURE')));
    });

    it('an_existing_report_is_not_overwritten', () => {
      const out = path.join(fixture.base, 'out-existing');
      mkdirSync(out);
      writeFileSync(path.join(out, REPORT_NAME), 'an earlier report\n');
      const run = runAnalyzer(['--threshold-mb', '1'], {}, out);
      assert.equal(run.status, 0);
      assert.equal(readFileSync(path.join(out, REPORT_NAME), 'utf8'), 'an earlier report\n');
      assert.deepEqual(readdirSync(out).sort(), [`fresher-analysis-${NOW}-2.txt`, REPORT_NAME]);
    });

    it('nothing_is_written_but_the_report_and_the_temporary_files_are_removed', () => {
      assert.equal(main.status, 0);
      assert.deepEqual(readdirSync(main.out), [REPORT_NAME]);
      assert.deepEqual(readdirSync(main.temp), []);
      const added = listTree(fixture.base).filter((entry) => !treeBefore.includes(entry));
      assert.ok(
        added.every(
          (entry) =>
            entry.startsWith(path.join(fixture.base, 'out-')) || entry.startsWith(path.join(fixture.base, 'temp-')),
        ),
        added.join('\n'),
      );
    });

    it('a_small_file_is_never_named', () => {
      assert.doesNotMatch(report, /tiny-note\.txt/);
      assert.doesNotMatch(report, /item-\d+\.cache/);
      assert.doesNotMatch(report, /tiny-held\.tmp/);
    });

    it('another_accounts_name_never_appears', () => {
      assert.doesNotMatch(report, /alice/);
    });

    it('the_walked_roots_real_path_never_appears_in_the_tree', () => {
      for (const name of ['tree', 'unreadable']) {
        assert.ok(
          section(report, name).every((line) => !line.includes(fixture.base)),
          `${name} names ${fixture.base}`,
        );
      }
    });

    it('a_link_out_of_the_root_is_not_followed', () => {
      assert.doesNotMatch(report, /escaped\.bin/);
      assert.equal(treeRow(report, '~/link-out'), undefined);
      assert.ok(Number(treeRow(report, '/')?.[1]) < 15 * KB);
    });
  });

  describe('positive cases', () => {
    it('the_sections_are_in_order', () => {
      assert.match(report, /^fresher-analysis\t1\t20261201-120000\n/);
      assert.deepEqual(
        report.split('\n').filter((line) => line.startsWith('## ')),
        SECTIONS.map((name) => `## ${name}`),
      );
    });

    it('the_folder_of_many_small_files_is_kept_with_its_count', () => {
      const row = treeRow(report, '~/Library/Caches/many');
      assert.equal(row?.[0], 'folder');
      assert.equal(row[2], '300');
      assert.ok(Number(row[1]) >= 300 * 20);
    });

    it('the_big_file_is_kept', () => {
      const row = treeRow(report, '~/Movies/big.mov');
      assert.equal(row?.[0], 'file');
      assert.equal(row[1], '3072');
      assert.equal(row[2], '1');
    });

    it('the_home_is_written_as_a_tilde_and_another_home_as_its_account', () => {
      assert.equal(treeRow(report, '~')?.[0], 'folder');
      assert.equal(treeRow(report, '/Users/account-1')?.[0], 'folder');
      assert.equal(treeRow(report, '/Users/account-1/Documents/data.bin')?.[0], 'file');
      assert.equal(treeRow(report, '/')?.[0], 'root');
    });

    it('the_accounts_are_you_and_account_1_without_the_system_ones', () => {
      assert.deepEqual(section(report, 'accounts'), ['account-1\t502\t/Users/account-1\tyes', 'you\t501\t~\tyes']);
    });

    it('a_held_file_of_a_megabyte_or_more_is_one_row_with_its_holders_and_a_total', () => {
      assert.deepEqual(section(report, 'held'), [
        '2097152\t2\tindexer\t~/Library/Logs/held.log',
        `total\t${String(2097152 + 4096)}\t2`,
      ]);
    });

    it('an_unreadable_folder_is_listed_by_its_place_under_the_root', () => {
      assert.deepEqual(section(report, 'unreadable'), ['permission\t/locked']);
    });

    it('the_system_sections_hold_the_tools_answers', () => {
      assert.deepEqual(section(report, 'meta'), [
        'macos\t26.1',
        'build\t25B78',
        'arch\tarm64',
        'root\tno',
        `walked\t${fixture.root}`,
      ]);
      assert.deepEqual(section(report, 'access'), ['full-disk-access\tyes']);
      assert.ok(section(report, 'df').some((line) => line.includes('/System/Volumes/Data')));
      assert.ok(section(report, 'tree').includes('threshold-kb\t1024'));
      assert.match(section(report, 'apfs').join('\n'), /"CapacityInUse"\s*:\s*348160000000/);
      assert.ok(section(report, 'snapshots').includes('com.apple.TimeMachine.2026-11-30-120000.local'));
      assert.ok(
        section(report, 'apfs-snapshots').some((line) =>
          line.includes('com.apple.TimeMachine.2026-11-30-120000.local'),
        ),
      );
      assert.deepEqual(section(report, 'vm'), [
        'vm.swapusage: total = 2048.00M  used = 1024.50M  free = 1023.50M  (encrypted)',
        `file\t${String(64 * KB)}\tswapfile0`,
      ]);
    });
  });
});
