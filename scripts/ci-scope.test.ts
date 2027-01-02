import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, beforeEach, describe, it } from 'node:test';

import { changedSince, changesCode } from './ci-scope.ts';

describe('ci-scope', () => {
  let root = '';
  const git = (...args: readonly string[]): string =>
    execFileSync(
      'git',
      ['-c', 'user.name=t', '-c', 'user.email=t@example.com', '-c', 'commit.gpgsign=false', ...args],
      {
        cwd: root,
        encoding: 'utf8',
        // A git hook sets these for the repository it runs in.
        env: { ...process.env, GIT_DIR: undefined, GIT_INDEX_FILE: undefined, GIT_WORK_TREE: undefined },
      },
    ).trim();

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), 'ci-scope-'));
    git('init', '-q');
    mkdirSync(join(root, 'docs'));
    writeFileSync(join(root, 'code.ts'), 'export const a = 1;\n');
    git('add', '.');
    git('commit', '-q', '--no-verify', '-m', 'first');
  });

  afterEach(() => {
    rmSync(root, { force: true, recursive: true });
  });

  describe('negative cases', () => {
    it('documents_alone_are_no_code', () => {
      assert.equal(changesCode(['docs/testing.md', 'docs/a/b.png', 'README.md', '.github/CONTRIBUTING.md']), false);
      assert.equal(changesCode([]), false);
    });

    it('a_base_git_cannot_read_gives_no_list', () => {
      assert.equal(changedSince(root, ''), null);
      assert.equal(changedSince(root, '--output=x'), null);
      assert.equal(changedSince(root, 'a'.repeat(40)), null);
    });
  });

  describe('positive cases', () => {
    it('one_file_outside_the_documents_is_code', () => {
      for (const file of ['app/ui/src/main.tsx', '.github/workflows/ci.yml', 'modules/temp/readme.md', 'flags.toml']) {
        assert.equal(changesCode(['docs/testing.md', file]), true, file);
      }
    });

    it('a_file_moved_into_the_documents_is_listed_under_both_names', () => {
      const base = git('rev-parse', 'HEAD');
      renameSync(join(root, 'code.ts'), join(root, 'docs/code.ts'));
      git('add', '-A');
      git('commit', '-q', '--no-verify', '-m', 'moved');

      assert.deepEqual(changedSince(root, base), ['code.ts', 'docs/code.ts']);
    });
  });
});
