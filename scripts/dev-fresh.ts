import { readFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

import { type BuildFacts, buildFacts, devCommand, gitIn } from './dev.ts';
import { type Command, run, spawnReal, UsageError } from './sandbox-dev.ts';

// `npm run dev:fresh -- [--pretend-no-access]`: the development build (`npm run dev`) on the real home, as a first-time
// user sees it. Its own data (settings, the agreement, the cleanup history, the scan cache) goes to a new folder inside
// the development app's own data folder, `~/Library/Application Support/<development identifier>/fresh/<time>/`, named
// by `FRESHER_DATA_DIR`; the app creates it and refuses one that already exists. `--pretend-no-access` sets
// `FRESHER_PRETEND_NO_ACCESS=1`, so Full Disk Access reads as denied until Check again. A development build alone takes
// both and still removes nothing (app/tauri/src/dev_fresh.rs); a release build reads neither.

export type Parsed = { readonly pretendNoAccess: boolean };

const USAGE = 'usage: npm run dev:fresh -- [--pretend-no-access]';

// The suffix every development identifier ends with (app/tauri/src/identity.rs).
const DEVELOPMENT_SUFFIX = '.dev';

export const parseArgs = (argv: readonly string[]): Parsed => {
  let pretendNoAccess = false;

  for (const arg of argv) {
    if (arg === '--pretend-no-access') {
      pretendNoAccess = true;
    } else {
      throw new UsageError(`unexpected argument ${arg}\n${USAGE}`);
    }
  }

  return { pretendNoAccess };
};

// The identifier of `tauri.dev.conf.json`'s text; refused unless it is a development one and a single folder name.
export const developmentIdentifier = (config: string): string => {
  const parsed: unknown = JSON.parse(config);
  const identifier =
    typeof parsed === 'object' && parsed !== null && 'identifier' in parsed ? parsed.identifier : undefined;
  if (typeof identifier !== 'string' || !identifier.endsWith(DEVELOPMENT_SUFFIX) || identifier.includes('/')) {
    throw new UsageError(`tauri.dev.conf.json names no development identifier: ${String(identifier)}`);
  }

  return identifier;
};

// The run's own folder in the development app's data folder, named by the time it starts (UTC, file-name safe).
export const freshFolder = (home: string, identifier: string, now: Date): string =>
  join(
    home,
    'Library',
    'Application Support',
    identifier,
    'fresh',
    now.toISOString().replaceAll(':', '-').replace('.', '-'),
  );

export const freshCommand = (parsed: Parsed, folder: string, root: string, facts: BuildFacts): Command =>
  devCommand(root, facts, [], { dataFolder: folder, pretendNoAccess: parsed.pretendNoAccess });

if (import.meta.main) {
  const root = fileURLToPath(new URL('..', import.meta.url));
  try {
    const parsed = parseArgs(process.argv.slice(2));
    const config = readFileSync(join(root, 'app', 'tauri', 'tauri.dev.conf.json'), 'utf8');
    const folder = freshFolder(homedir(), developmentIdentifier(config), new Date());
    process.stdout.write(`dev:fresh: the app's data goes to ${folder}\n`);
    process.exitCode = run([freshCommand(parsed, folder, root, buildFacts(gitIn(root)))], spawnReal);
  } catch (error) {
    if (!(error instanceof UsageError)) {
      throw error;
    }
    process.stderr.write(`dev:fresh: ${error.message}\n`);
    process.exitCode = 2;
  }
}
