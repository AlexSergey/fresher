import assert from 'node:assert/strict';
import { describe, it } from 'node:test';

import { developmentIdentifier, freshCommand, freshFolder, parseArgs } from './dev-fresh.ts';
import { UsageError } from './sandbox-dev.ts';

const NOW = new Date('2026-11-27T10:15:30.123Z');
const FACTS = { commit: '26e4cb0', dirty: false };
const FOLDER = '/Users/me/Library/Application Support/io.github.alexsergey.fresher.dev/fresh/x';

describe('dev-fresh', () => {
  describe('negative cases', () => {
    it('an_unknown_flag_or_argument_is_refused', () => {
      assert.throws(() => parseArgs(['--release']), UsageError);
      assert.throws(() => parseArgs(['trial']), UsageError);
      assert.throws(() => parseArgs(['--pretend-no-access', '--real-trash']), UsageError);
    });

    it('without_the_flag_access_is_not_pretended', () => {
      const command = freshCommand(parseArgs([]), FOLDER, '/repo', FACTS);
      assert.equal(command.env.FRESHER_PRETEND_NO_ACCESS, undefined);
    });

    it('the_command_never_names_a_sandbox_or_a_release_build', () => {
      const command = freshCommand(parseArgs(['--pretend-no-access']), FOLDER, '/repo', FACTS);
      assert.deepEqual(command.args, ['exec', '--', 'tauri', 'dev', '--config', 'app/tauri/tauri.dev.conf.json']);
      assert.equal('FRESHER_SANDBOX' in command.env, false);
    });

    it('a_config_without_a_development_identifier_is_refused', () => {
      assert.throws(() => developmentIdentifier('{}'), UsageError);
      assert.throws(() => developmentIdentifier('{ "identifier": "io.github.alexsergey.fresher" }'), UsageError);
      assert.throws(() => developmentIdentifier('{ "identifier": "../x.dev" }'), UsageError);
      assert.throws(() => developmentIdentifier('{ "identifier": 1 }'), UsageError);
    });
  });

  describe('positive cases', () => {
    it('the_folder_is_a_new_one_in_the_development_apps_data_folder_named_by_the_time', () => {
      assert.equal(
        freshFolder('/Users/me', 'io.github.alexsergey.fresher.dev', NOW),
        '/Users/me/Library/Application Support/io.github.alexsergey.fresher.dev/fresh/2026-11-27T10-15-30-123Z',
      );
    });

    it('the_identifier_is_the_development_configs', () => {
      assert.equal(
        developmentIdentifier('{ "identifier": "io.github.alexsergey.fresher.dev", "app": {} }'),
        'io.github.alexsergey.fresher.dev',
      );
    });

    it('the_data_folder_is_passed_to_the_development_build_with_its_run_record', () => {
      const command = freshCommand(parseArgs([]), FOLDER, '/repo', FACTS);
      assert.equal(command.program, 'npm');
      assert.equal(command.env.FRESHER_DATA_DIR, FOLDER);
      assert.equal(command.env.FRESHER_DEV_RUNS, '/repo/NO_COMMIT/dev-runs');
      assert.equal(command.env.FRESHER_BUILD_COMMIT, '26e4cb0');
    });

    it('the_flag_pretends_no_access', () => {
      const command = freshCommand(parseArgs(['--pretend-no-access']), FOLDER, '/repo', FACTS);
      assert.equal(command.env.FRESHER_PRETEND_NO_ACCESS, '1');
    });
  });
});
