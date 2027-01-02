import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

// What CI has to run (docs/quality.md, "Layer 5"): `code=false` when every file changed since the base is a document,
// so the e2e suites and the app bundle, which read none of them, are left out. Any doubt (no base, a base git does not
// know) is `code=true`.

const DOCUMENTS = [/^docs\//u, /^[^/]+\.md$/u, /^\.github\/[^/]+\.md$/u];

export const changesCode = (files: readonly string[]): boolean =>
  files.some((file) => !DOCUMENTS.some((pattern) => pattern.test(file)));

// The files changed from the base to HEAD, a moved file under both its names; `null` when git cannot tell.
export const changedSince = (root: string, base: string): null | readonly string[] => {
  if (!/^[0-9a-f]{40}$/u.test(base)) {
    return null;
  }
  try {
    return execFileSync('git', ['diff', '--name-only', '--no-renames', '-z', base, 'HEAD'], {
      cwd: root,
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'ignore'],
    })
      .split('\0')
      .filter((file) => file !== '');
  } catch {
    return null;
  }
};

if (import.meta.main) {
  const files = changedSince(fileURLToPath(new URL('..', import.meta.url)), process.argv[2] ?? '');
  process.stdout.write(`code=${String(files === null || changesCode(files))}\n`);
}
