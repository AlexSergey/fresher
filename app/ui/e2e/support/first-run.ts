import { expect, type Locator, type Page } from '@playwright/test';

import { type CoreScript, mockCore, SCRIPTS } from '../core-mock';

// The first-run screen in each of its states, reached as the user reaches them.

export const ASKING = 'Give Fresher Full Disk Access';
export const WAITING = 'Turn on Fresher in the list';
export const ON = 'Full Disk Access is on';
export const NOT_YET = 'Not on yet. If you turned it on, Fresher sees it after it reopens.';

export const firstRunHeading = (page: Page, name: string): Locator => page.getByRole('heading', { level: 1, name });

// Not yet's note on the screen (the app's live region speaks the same words).
export const notYetNote = (page: Page): Locator => page.getByRole('main').getByText(NOT_YET, { exact: true });

// Opens the app on the first-run screen of `script` (a first run without Full Disk Access): Asking, its heading
// focused.
export const openFirstRun = async (page: Page, script: CoreScript = SCRIPTS.firstRun): Promise<void> => {
  await mockCore(page, script);
  await page.goto('/');
  await expect(firstRunHeading(page, ASKING)).toBeFocused();
};

// Asking's Open System Settings pressed: Waiting.
export const toWaiting = async (page: Page): Promise<void> => {
  await page.getByRole('button', { name: 'Open System Settings' }).click();
  await expect(firstRunHeading(page, WAITING)).toBeVisible();
};

// Waiting's Check again pressed in a world where the permission is still off: Not yet.
export const toNotYet = async (page: Page): Promise<void> => {
  await page.getByRole('button', { name: 'Check again' }).click();
  await expect(notYetNote(page)).toBeVisible();
};

// Waiting's Check again pressed in a world where the permission was turned on: On.
export const toOn = async (page: Page): Promise<void> => {
  await page.getByRole('button', { name: 'Check again' }).click();
  await expect(firstRunHeading(page, ON)).toBeVisible();
};
