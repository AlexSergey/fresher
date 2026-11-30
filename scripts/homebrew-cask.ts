import { readFileSync } from 'node:fs';

import { isVersion } from './release-version.ts';

// The Homebrew cask of the tap AlexSergey/homebrew-tap (plan 049): `node scripts/homebrew-cask.ts <version>
// <SHA256SUMS>` prints `Casks/fresher.rb` for a published release, its checksum read from the release's own
// `SHA256SUMS`. Its test pins the whole text, so a change to the cask is reviewed here; the tap holds only the output.

// The app's ids: the current one, and 0.1.0's, so `brew uninstall --zap` leaves nothing of either.
const APP_IDS = ['app.getfresher.fresher', 'io.github.alexsergey.fresher'] as const;

const SHA256 = /^[\da-f]{64}$/u;

// A line of `shasum -a 256`: the checksum, a space, then a space (text) or `*` (binary), then the file's name.
const SUMS_LINE = /^([\da-f]{64}) [ *](.+)$/u;

export const imageName = (version: string): string => `Fresher_${version}_universal.dmg`;

// The image's checksum from the release's `SHA256SUMS`: exactly one line must name it.
export const imageChecksum = (
  sums: string,
  version: string,
): { readonly checksum: string } | { readonly problem: string } => {
  const name = imageName(version);
  const checksums = sums.split('\n').flatMap((line) => {
    const match = SUMS_LINE.exec(line.trimEnd());

    return match?.[2] === name && match[1] !== undefined ? [match[1]] : [];
  });
  const [checksum, ...others] = checksums;
  if (checksum === undefined) {
    return { problem: `SHA256SUMS has no line for ${name}` };
  }
  if (others.length > 0) {
    return { problem: `SHA256SUMS has ${String(checksums.length)} lines for ${name}` };
  }

  return { checksum };
};

// Every folder macOS or the app makes under the user's Library for one id, sorted as `brew style` wants.
const zapPaths = (): readonly string[] =>
  APP_IDS.flatMap((id) => [
    `~/Library/Application Support/${id}`,
    `~/Library/Caches/${id}`,
    `~/Library/HTTPStorages/${id}`,
    `~/Library/Preferences/${id}.plist`,
    `~/Library/Saved Application State/${id}.savedState`,
    `~/Library/WebKit/${id}`,
  ]).toSorted((left, right) => left.localeCompare(right, 'en'));

export const caskText = (version: string, sha256: string): { readonly problem: string } | { readonly text: string } => {
  if (!isVersion(version)) {
    return { problem: `the version ${JSON.stringify(version)} is not MAJOR.MINOR.PATCH` };
  }
  if (!SHA256.test(sha256)) {
    return { problem: `the checksum ${JSON.stringify(sha256)} is not 64 lowercase hex digits` };
  }

  const text = [
    'cask "fresher" do',
    `  version "${version}"`,
    `  sha256 "${sha256}"`,
    '',
    `  url "https://github.com/AlexSergey/fresher/releases/download/v#{version}/${imageName('#{version}')}",`,
    '      verified: "github.com/AlexSergey/fresher/"',
    '  name "Fresher"',
    '  desc "Disk cleaner that explains where the space went"',
    '  homepage "https://getfresher.app/"',
    '',
    '  livecheck do',
    '    url :url',
    '    strategy :github_latest',
    '  end',
    '',
    '  depends_on macos: :ventura',
    '',
    '  app "Fresher.app"',
    '',
    '  zap trash: [',
    ...zapPaths().map((path) => `    "${path}",`),
    '  ]',
    'end',
    '',
  ].join('\n');

  return { text };
};

if (import.meta.main) {
  const [version, sumsFile, ...rest] = process.argv.slice(2);
  if (version === undefined || sumsFile === undefined || rest.length > 0) {
    process.stderr.write('homebrew-cask: usage: node scripts/homebrew-cask.ts <version> <SHA256SUMS>\n');
    process.exitCode = 2;
  } else {
    const sums = imageChecksum(readFileSync(sumsFile, 'utf8'), version);
    const cask = 'problem' in sums ? sums : caskText(version, sums.checksum);
    if ('problem' in cask) {
      process.stderr.write(`homebrew-cask: ${cask.problem}\n`);
      process.exitCode = 1;
    } else {
      process.stdout.write(cask.text);
    }
  }
}
