import { execFileSync } from 'node:child_process';

// Without full keyboard access WebKit's Tab skips buttons on macOS. It is turned on for Playwright's WebKit alone, by
// its bundle id, so the tests do not depend on the Mac's own setting and never change it.
const PLAYWRIGHT_WEBKIT = 'org.webkit.Playwright';
const EVERY_CONTROL = '3';

const turnOnFullKeyboardAccess = (): void => {
  if (process.platform !== 'darwin') return;

  execFileSync('/usr/bin/defaults', ['write', PLAYWRIGHT_WEBKIT, 'AppleKeyboardUIMode', '-int', EVERY_CONTROL]);
};

export default turnOnFullKeyboardAccess;
