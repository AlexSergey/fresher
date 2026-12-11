import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

// The tests of what changed (docs/testing.md, "Affected tests"): the changed files are mapped to the workspace crates
// that hold them, and only those crates' tests run, with every crate that depends on them (`rdeps`), or, with
// `--direct`, the crates themselves. UI source files run the Vitest files related to them, script files the scripts' tests.
// A change to a file the whole workspace reads runs everything of its side. The full suite still runs before a push
// and in CI; this is the inner loop.

export type Crate = { readonly dir: string; readonly name: string };

export type Reach = 'dependents' | 'direct';

export type Run =
  | { readonly crates: 'all' | readonly string[]; readonly kind: 'rust' }
  | { readonly files: 'all' | readonly string[]; readonly kind: 'ui' }
  | { readonly kind: 'scripts' };

const UI = 'app/ui/';
const UI_SOURCE = 'app/ui/src/';
// The Playwright suite is too slow for the inner loop: it runs in CI.
const UI_E2E = 'app/ui/e2e/';
const WHOLE_RUST = [/^Cargo\.(?:toml|lock)$/u, /^\.config\/nextest\.toml$/u, /^rust-toolchain/u, /^fixtures\//u];
const WHOLE_UI = [/^package(?:-lock)?\.json$/u];
const SCRIPTS = [/^scripts\//u, /^tools\//u];

// The crate whose folder holds the file: the deepest one, as a crate may sit inside another's folder.
const crateOf = (file: string, crates: readonly Crate[]): Crate | undefined =>
  crates
    .filter((crate) => file.startsWith(`${crate.dir}/`))
    .sort((left, right) => right.dir.length - left.dir.length)[0];

export const affectedRuns = (files: readonly string[], crates: readonly Crate[]): readonly Run[] => {
  const rust = new Set<string>();
  const ui = new Set<string>();
  let allRust = false;
  let allUi = false;
  let scripts = false;
  for (const file of files) {
    if (WHOLE_RUST.some((pattern) => pattern.test(file))) {
      allRust = true;
    } else if (WHOLE_UI.some((pattern) => pattern.test(file))) {
      allUi = true;
      scripts = true;
    } else if (SCRIPTS.some((pattern) => pattern.test(file))) {
      scripts = true;
    } else if (file.startsWith(UI_E2E)) {
      continue;
    } else if (file.startsWith(UI_SOURCE)) {
      ui.add(file.slice(UI.length));
    } else if (file.startsWith(UI)) {
      allUi = true;
    } else {
      const crate = crateOf(file, crates);
      if (crate !== undefined) {
        rust.add(crate.name);
      }
    }
  }
  const runs: Run[] = [];
  if (allRust || rust.size > 0) {
    runs.push({ crates: allRust ? 'all' : [...rust].sort(), kind: 'rust' });
  }
  if (allUi || ui.size > 0) {
    runs.push({ files: allUi ? 'all' : [...ui].sort(), kind: 'ui' });
  }
  if (scripts) {
    runs.push({ kind: 'scripts' });
  }

  return runs;
};

export const rustFilter = (crates: readonly string[], reach: Reach): string =>
  crates.map((name) => (reach === 'direct' ? `package(${name})` : `rdeps(${name})`)).join(' | ');

// The command of one run, as the program and its arguments; the working folder is the repository's root.
export const command = (run: Run, reach: Reach): readonly string[] => {
  switch (run.kind) {
    case 'rust':
      return run.crates === 'all'
        ? ['cargo', 'nextest', 'run', '--workspace', '--locked']
        : ['cargo', 'nextest', 'run', '--workspace', '--locked', '-E', rustFilter(run.crates, reach)];
    case 'scripts':
      return ['npm', 'run', 'test:scripts'];
    case 'ui':
      return run.files === 'all'
        ? ['npm', 'run', 'test', '--workspace', 'app/ui']
        : ['npm', 'exec', '--workspace', 'app/ui', '--', 'vitest', 'related', '--run', ...run.files];
  }
};

type Options = { readonly base: string | undefined; readonly reach: Reach };

export const parseArgs = (args: readonly string[]): Options | string => {
  let base: string | undefined;
  let reach: Reach = 'dependents';
  for (let index = 0; index < args.length; index += 1) {
    const arg = args[index];
    if (arg === '--direct') {
      reach = 'direct';
    } else if (arg === '--base') {
      base = args[index + 1];
      index += 1;
      if (base === undefined) {
        return '--base needs a git ref';
      }
    } else {
      return `unknown argument ${String(arg)}`;
    }
  }

  return { base, reach };
};

const git = (root: string, args: readonly string[]): readonly string[] =>
  execFileSync('git', args, { cwd: root, encoding: 'utf8' })
    .split('\n')
    .filter((line) => line !== '');

// The uncommitted changes, staged or not, and new files; with a base, also what the branch committed since it.
const changedFiles = (root: string, base: string | undefined): readonly string[] => {
  const from = base === undefined ? 'HEAD' : (git(root, ['merge-base', base, 'HEAD'])[0] ?? base);

  return [
    ...new Set([
      ...git(root, ['diff', '--name-only', from]),
      ...git(root, ['ls-files', '--others', '--exclude-standard']),
    ]),
  ];
};

const workspaceCrates = (root: string): readonly Crate[] => {
  const metadata = JSON.parse(
    execFileSync('cargo', ['metadata', '--no-deps', '--format-version', '1', '--locked'], {
      cwd: root,
      encoding: 'utf8',
    }),
  ) as { readonly packages: readonly { readonly manifest_path: string; readonly name: string }[] };

  return metadata.packages.map((pkg) => ({
    dir: relative(root, join(pkg.manifest_path, '..')),
    name: pkg.name,
  }));
};

if (import.meta.main) {
  const root = fileURLToPath(new URL('..', import.meta.url));
  const options = parseArgs(process.argv.slice(2));
  if (typeof options === 'string') {
    process.stderr.write(`test-affected: ${options}\n`);
    process.exit(2);
  }
  const files = changedFiles(root, options.base);
  // A deleted UI file has no related tests to find: the whole UI suite runs.
  const runs = affectedRuns(files, workspaceCrates(root)).map((run) =>
    run.kind === 'ui' && run.files !== 'all' && run.files.some((file) => !existsSync(join(root, UI, file)))
      ? { files: 'all' as const, kind: 'ui' as const }
      : run,
  );
  if (runs.length === 0) {
    process.stdout.write('test-affected: no change has tests to run\n');
  }
  for (const run of runs) {
    const [program = '', ...args] = command(run, options.reach);
    process.stdout.write(`test-affected: ${[program, ...args].join(' ')}\n`);
    const result = spawnSync(program, args, { cwd: root, stdio: 'inherit' });
    if (result.status !== 0) {
      process.exit(result.status ?? 1);
    }
  }
}
