import assert from 'node:assert/strict';
import { describe, it } from 'node:test';

import { caskText, imageChecksum } from './homebrew-cask.ts';

const SHA = 'a'.repeat(64);
const OTHER_SHA = 'b'.repeat(64);

const CASK = `cask "fresher" do
  version "0.2.0"
  sha256 "${SHA}"

  url "https://github.com/AlexSergey/fresher/releases/download/v#{version}/Fresher_#{version}_universal.dmg",
      verified: "github.com/AlexSergey/fresher/"
  name "Fresher"
  desc "Disk cleaner that explains where the space went"
  homepage "https://getfresher.app/"

  livecheck do
    url :url
    strategy :github_latest
  end

  depends_on macos: :ventura

  app "Fresher.app"

  zap trash: [
    "~/Library/Application Support/app.getfresher.fresher",
    "~/Library/Application Support/io.github.alexsergey.fresher",
    "~/Library/Caches/app.getfresher.fresher",
    "~/Library/Caches/io.github.alexsergey.fresher",
    "~/Library/HTTPStorages/app.getfresher.fresher",
    "~/Library/HTTPStorages/io.github.alexsergey.fresher",
    "~/Library/Preferences/app.getfresher.fresher.plist",
    "~/Library/Preferences/io.github.alexsergey.fresher.plist",
    "~/Library/Saved Application State/app.getfresher.fresher.savedState",
    "~/Library/Saved Application State/io.github.alexsergey.fresher.savedState",
    "~/Library/WebKit/app.getfresher.fresher",
    "~/Library/WebKit/io.github.alexsergey.fresher",
  ]
end
`;

describe('imageChecksum', () => {
  describe('negative cases', () => {
    it('refuses sums without a line for the image', () => {
      assert.deepEqual(imageChecksum(`${SHA}  Fresher_0.1.0_universal.dmg\n`, '0.2.0'), {
        problem: 'SHA256SUMS has no line for Fresher_0.2.0_universal.dmg',
      });
    });

    it('refuses a line whose checksum is not 64 hex digits', () => {
      assert.deepEqual(imageChecksum(`${SHA.slice(1)}  Fresher_0.2.0_universal.dmg\n`, '0.2.0'), {
        problem: 'SHA256SUMS has no line for Fresher_0.2.0_universal.dmg',
      });
    });

    it('refuses sums with two lines for the image', () => {
      const sums = `${SHA}  Fresher_0.2.0_universal.dmg\n${OTHER_SHA}  Fresher_0.2.0_universal.dmg\n`;

      assert.deepEqual(imageChecksum(sums, '0.2.0'), {
        problem: 'SHA256SUMS has 2 lines for Fresher_0.2.0_universal.dmg',
      });
    });
  });

  describe('positive cases', () => {
    it('reads the image line of shasum -a 256', () => {
      assert.deepEqual(imageChecksum(`${SHA}  Fresher_0.2.0_universal.dmg\n`, '0.2.0'), { checksum: SHA });
    });

    it('reads a binary-mode line among other files, with a CRLF ending', () => {
      const sums = `${OTHER_SHA}  notes.md\r\n${SHA} *Fresher_0.2.0_universal.dmg\r\n`;

      assert.deepEqual(imageChecksum(sums, '0.2.0'), { checksum: SHA });
    });
  });
});

describe('caskText', () => {
  describe('negative cases', () => {
    it('refuses a version that is not MAJOR.MINOR.PATCH', () => {
      assert.deepEqual(caskText('v0.2.0', SHA), { problem: 'the version "v0.2.0" is not MAJOR.MINOR.PATCH' });
    });

    it('refuses a checksum that is not 64 lowercase hex digits', () => {
      assert.deepEqual(caskText('0.2.0', SHA.toUpperCase()), {
        problem: `the checksum "${SHA.toUpperCase()}" is not 64 lowercase hex digits`,
      });
    });
  });

  describe('positive cases', () => {
    it('writes the whole cask', () => {
      assert.deepEqual(caskText('0.2.0', SHA), { text: CASK });
    });
  });
});
