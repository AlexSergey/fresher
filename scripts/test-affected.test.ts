import assert from 'node:assert/strict';
import { describe, it } from 'node:test';

import { affectedRuns, command, parseArgs, rustFilter } from './test-affected.ts';

const CRATES = [
  { dir: 'crates/core', name: 'fresher-core' },
  { dir: 'modules/temp', name: 'fresher-module-temp' },
  { dir: 'app/tauri', name: 'fresher-app' },
  { dir: 'crates/core/nested', name: 'fresher-nested' },
];

describe('test-affected', () => {
  describe('negative cases', () => {
    it('a_change_to_docs_alone_runs_nothing', () => {
      assert.deepEqual(affectedRuns(['docs/testing.md', 'README.md', '.github/workflows/ci.yml'], CRATES), []);
    });

    it('a_change_to_the_playwright_suite_runs_no_unit_test', () => {
      assert.deepEqual(affectedRuns(['app/ui/e2e/scan.spec.ts'], CRATES), []);
    });

    it('an_unknown_argument_or_a_base_without_a_ref_is_refused', () => {
      assert.equal(parseArgs(['--all']), 'unknown argument --all');
      assert.equal(parseArgs(['--base']), '--base needs a git ref');
    });
  });

  describe('positive cases', () => {
    it('a_crate_file_runs_that_crate_once', () => {
      assert.deepEqual(affectedRuns(['modules/temp/src/lib.rs', 'modules/temp/Cargo.toml'], CRATES), [
        { crates: ['fresher-module-temp'], kind: 'rust' },
      ]);
    });

    it('a_file_of_a_crate_inside_another_belongs_to_the_inner_one', () => {
      assert.deepEqual(affectedRuns(['crates/core/nested/src/lib.rs', 'crates/core/src/lib.rs'], CRATES), [
        { crates: ['fresher-core', 'fresher-nested'], kind: 'rust' },
      ]);
    });

    it('a_file_the_whole_workspace_reads_runs_every_rust_test', () => {
      for (const file of ['Cargo.toml', 'Cargo.lock', '.config/nextest.toml', 'fixtures/homes/a/file']) {
        assert.deepEqual(affectedRuns([file, 'crates/core/src/lib.rs'], CRATES), [{ crates: 'all', kind: 'rust' }]);
      }
    });

    it('ui_sources_run_their_related_tests_and_a_ui_config_runs_them_all', () => {
      assert.deepEqual(affectedRuns(['app/ui/src/b.tsx', 'app/ui/src/a.ts'], CRATES), [
        { files: ['src/a.ts', 'src/b.tsx'], kind: 'ui' },
      ]);
      assert.deepEqual(affectedRuns(['app/ui/src/a.ts', 'app/ui/vitest.config.ts'], CRATES), [
        { files: 'all', kind: 'ui' },
      ]);
    });

    it('scripts_tools_and_the_root_manifest_run_the_scripts_tests', () => {
      assert.deepEqual(affectedRuns(['scripts/dev.ts', 'tools/analyzer/read.ts'], CRATES), [{ kind: 'scripts' }]);
      assert.deepEqual(affectedRuns(['package.json'], CRATES), [{ files: 'all', kind: 'ui' }, { kind: 'scripts' }]);
    });

    it('the_filter_takes_dependents_by_default_and_the_crate_alone_when_direct', () => {
      assert.equal(rustFilter(['a', 'b'], 'dependents'), 'rdeps(a) | rdeps(b)');
      assert.equal(rustFilter(['a', 'b'], 'direct'), 'package(a) | package(b)');
      assert.deepEqual(parseArgs([]), { base: undefined, reach: 'dependents' });
      assert.deepEqual(parseArgs(['--direct', '--base', 'main']), { base: 'main', reach: 'direct' });
    });

    it('each_run_has_its_command', () => {
      assert.deepEqual(command({ crates: ['a'], kind: 'rust' }, 'direct'), [
        'cargo',
        'nextest',
        'run',
        '--workspace',
        '--locked',
        '-E',
        'package(a)',
      ]);
      assert.deepEqual(command({ crates: 'all', kind: 'rust' }, 'direct'), [
        'cargo',
        'nextest',
        'run',
        '--workspace',
        '--locked',
      ]);
      assert.deepEqual(command({ files: ['src/a.ts'], kind: 'ui' }, 'dependents'), [
        'npm',
        'exec',
        '--workspace',
        'app/ui',
        '--',
        'vitest',
        'related',
        '--run',
        'src/a.ts',
      ]);
      assert.deepEqual(command({ files: 'all', kind: 'ui' }, 'dependents'), [
        'npm',
        'run',
        'test',
        '--workspace',
        'app/ui',
      ]);
      assert.deepEqual(command({ kind: 'scripts' }, 'dependents'), ['npm', 'run', 'test:scripts']);
    });
  });
});
