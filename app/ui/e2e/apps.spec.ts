import { expect, type Locator, type Page, test } from '@playwright/test';

import { type CoreScript, mockCore, releaseScan, SCRIPTS, withheld } from './core-mock';
import { acceptedVersions } from './support/agreement-mock';
import { releaseMeasure, REVEALED } from './support/apps-mock';
import { scanButton, scanFinished } from './support/cards';
import { expectPutBack, preparedCommands } from './support/cleanup-mock';
import { highTick, tickHigh } from './support/confirm';

// The Apps screen and an app's page on the mocked core: the list and its filter, the uninstall from a row or a page with
// its choice made in the confirmation, the two copies of one app, the reason an app is not offered, and put back of an
// uninstall from History.

type Script = CoreScript;

const heading = (page: Page, name: string): Locator => page.getByRole('heading', { level: 1, name });

const appsList = (page: Page): Locator => page.getByRole('list', { name: 'Apps, largest first' });

const appRow = (page: Page, name: string): Locator =>
  appsList(page).getByRole('listitem').filter({ hasText: name }).first();

// Scans the script and opens the Apps screen.
const openApps = async (page: Page, script: Script = SCRIPTS.apps): Promise<void> => {
  await mockCore(page, script);
  await page.goto('/');
  await scanButton(page).click();
  await scanFinished(page);
  await page.getByRole('navigation').getByRole('button', { name: 'Apps' }).click();
  await expect(heading(page, 'Apps')).toBeFocused();
  await expect(appsList(page)).toBeVisible();
};

// The row's open action: the button over its name, lines and size.
const openButton = (row: Locator): Locator => row.getByRole('button', { name: /^(?!Uninstall|What it takes)/ }).first();

// Opens an app's page from its row.
const openApp = async (page: Page, name: string, script: Script = SCRIPTS.apps): Promise<void> => {
  await openApps(page, script);
  await openButton(appRow(page, name)).click();
  await expect(heading(page, name)).toBeFocused();
};

// The copy macOS opens of the app installed twice, and the older copy, told apart by their lines.
const carrierRow = (page: Page): Locator => appRow(page, 'Version 26.3');

const olderRow = (page: Page): Locator => appRow(page, 'An older copy of Editor');

// The apps world before the agreement was accepted.
const UNACCEPTED: Script = { ...SCRIPTS.apps, agreement: 'not-accepted' };

// The page's Uninstall… button.
const uninstallButton = (page: Page): Locator => page.getByRole('button', { exact: true, name: 'Uninstall…' });

// A row's Uninstall… button, named after its app.
const rowUninstall = (row: Locator, name: string): Locator =>
  row.getByRole('button', { exact: true, name: `Uninstall ${name}…` });

const KEEP = /Remove the app, keep its settings and data/;

const EVERYTHING = /Remove the app and everything it left/;

// The confirmation of an uninstall with two choices, its choice at the top.
const CHOOSE = 'Choose what goes, then confirm';

const chooser = (page: Page): Locator => page.getByRole('dialog', { name: CHOOSE });

// The dialog's list once the core answered the plan of its choice.
const listed = async (dialog: Locator): Promise<void> => {
  await expect(dialog.getByText('Reading the list.')).toHaveCount(0);
  await expect(dialog.getByRole('region', { name: 'In all' })).toBeVisible();
};

const confirmButton = (dialog: Locator): Locator => dialog.getByRole('button', { name: 'Yes, move to the Trash' });

const moved = (page: Page): Locator => page.getByRole('region', { name: 'Moved to the Trash' });

test.describe('negative cases', () => {
  test("an app's uninstall offers only Keep my settings and lists no High file while High is withheld", async ({
    page,
  }) => {
    await openApp(page, 'Video Studio', withheld(SCRIPTS.apps));
    await uninstallButton(page).click();
    const dialog = page.getByRole('dialog', { name: KEEP });

    await listed(dialog);
    await expect(dialog.getByRole('radio')).toHaveCount(0);
    await expect(dialog).not.toContainText('High');
    await dialog.getByRole('button', { name: 'Cancel' }).click();
    const files = page.getByRole('region', { name: 'Its files on your disk' });
    await expect(files.getByRole('region', { name: 'Caches' })).toBeVisible();
    await expect(files.getByRole('region', { name: 'Files it keeps for you' })).toHaveCount(0);
  });

  test('an Apps row shows no High part and leaves its bytes out while High is withheld', async ({ page }) => {
    await openApps(page, withheld(SCRIPTS.apps));
    const row = appRow(page, 'Video Studio');

    await row.getByRole('button', { name: 'What it takes' }).click();

    await expect(row.getByRole('listitem').filter({ hasText: 'Caches' })).toBeVisible();
    for (const part of ['Files it keeps for you', 'Its private folder', "Shared with its maker's other apps"]) {
      await expect(row.getByRole('listitem').filter({ hasText: part })).toHaveCount(0);
    }
    await expect(row).toContainText('3.5 GB');
    await expect(row).not.toContainText('4 GB');
  });

  test('an app a manager installed shows its reason, its command and no button', async ({ page }) => {
    await openApp(page, 'Terminal Pro');

    await expect(page.getByRole('region', { name: 'Why it cannot be uninstalled' })).toContainText(
      'Homebrew installed this app',
    );
    await expect(page.locator('code')).toHaveText('brew uninstall --cask terminal-pro');
    await expect(uninstallButton(page)).toHaveCount(0);
    await expect(page.getByRole('radio')).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Show in Finder' })).toHaveCount(0);
  });

  test('a not-offered row has no Uninstall button', async ({ page }) => {
    await openApps(page);

    await expect(appRow(page, 'Chat')).toContainText('This app, or a part of it, is open.');
    await expect(appRow(page, 'Chat').getByRole('button', { name: /^Uninstall/ })).toHaveCount(0);
    await expect(appRow(page, 'Terminal Pro').getByRole('button', { name: /^Uninstall/ })).toHaveCount(0);
    await expect(rowUninstall(appRow(page, 'Video Studio'), 'Video Studio')).toBeVisible();
  });

  test('the older copy offers no everything', async ({ page }) => {
    await openApps(page, SCRIPTS.appsTwins);
    await expect(olderRow(page)).toContainText('1.1 GB');

    await rowUninstall(olderRow(page), 'Editor').click();

    const dialog = page.getByRole('dialog', { name: 'Remove this copy' });
    await listed(dialog);
    await expect(dialog.getByRole('radio')).toHaveCount(0);
    await expect(dialog).not.toContainText('everything it left');
    await expect(highTick(dialog)).toHaveCount(0);
  });

  test('cancelling the dialog prepares nothing more and removes nothing', async ({ page }) => {
    await openApps(page);
    await rowUninstall(appRow(page, 'Video Studio'), 'Video Studio').click();
    const dialog = chooser(page);
    await listed(dialog);

    await dialog.getByRole('button', { name: 'Cancel' }).click();

    await expect(dialog).toHaveCount(0);
    await expect(heading(page, 'Apps')).toBeVisible();
    expect(await preparedCommands(page)).toStrictEqual(['prepare_uninstall']);
    await expect(moved(page)).toHaveCount(0);
  });

  test('cancelling the confirmation from the page removes nothing and stays on the page', async ({ page }) => {
    await openApp(page, 'Video Studio');
    await uninstallButton(page).click();
    const dialog = chooser(page);

    await dialog.getByRole('button', { name: 'Cancel' }).click();

    await expect(dialog).toHaveCount(0);
    await expect(heading(page, 'Video Studio')).toBeVisible();
    await expect(moved(page)).toHaveCount(0);
  });

  test('Not now on an uninstall starts nothing', async ({ page }) => {
    await openApp(page, 'Video Studio', UNACCEPTED);
    await uninstallButton(page).click();
    const sheet = page.getByRole('dialog', { name: 'Before your first cleanup' });

    await sheet.getByRole('button', { name: 'Not now' }).click();

    await expect(sheet).toHaveCount(0);
    await expect(page.getByRole('dialog')).toHaveCount(0);
    await expect(heading(page, 'Video Studio')).toBeVisible();
    expect(await preparedCommands(page)).toStrictEqual([]);
    expect(await acceptedVersions(page)).toStrictEqual([]);
  });

  test('nothing is chosen for removal before the user asks', async ({ page }) => {
    await openApp(page, 'Video Studio');

    await expect(page.getByRole('dialog')).toHaveCount(0);
    await expect(page.getByRole('button', { name: /^Review/ })).not.toContainText('to review');
  });

  test('an uninstall of everything cannot be confirmed without its tick', async ({ page }) => {
    await openApp(page, 'Video Studio');
    await uninstallButton(page).click();
    const dialog = chooser(page);
    await dialog.getByRole('radio', { name: EVERYTHING }).click();
    await listed(dialog);

    await expect(highTick(dialog)).not.toBeChecked();
    await expect(confirmButton(dialog)).toBeDisabled();

    await expect(dialog).toBeVisible();
    await expect(heading(page, 'Video Studio')).toBeVisible();
    await expect(moved(page)).toHaveCount(0);
  });

  test('an uninstall that keeps the data shows no High tick', async ({ page }) => {
    await openApp(page, 'Video Studio');
    await uninstallButton(page).click();
    const dialog = chooser(page);
    await listed(dialog);

    await expect(dialog.getByRole('region', { name: 'In all' })).toContainText('Medium');
    await expect(highTick(dialog)).toHaveCount(0);
    await expect(confirmButton(dialog)).toBeEnabled();
  });

  test('the list waits while the plan of the other choice is read', async ({ page }) => {
    await openApps(page);
    await rowUninstall(appRow(page, 'Video Studio'), 'Video Studio').click();
    const dialog = chooser(page);
    await listed(dialog);

    await dialog.getByRole('radio', { name: EVERYTHING }).click();

    await expect(dialog.getByRole('radio', { name: EVERYTHING })).toBeChecked();
    await listed(dialog);
    expect(await preparedCommands(page)).toStrictEqual(['prepare_uninstall', 'prepare_uninstall']);
  });
});

test.describe('positive cases', () => {
  test('an Apps row shows every part and counts every byte while High is offered', async ({ page }) => {
    await openApps(page);
    const row = appRow(page, 'Video Studio');

    await row.getByRole('button', { name: 'What it takes' }).click();

    await expect(row.getByRole('listitem').filter({ hasText: 'Files it keeps for you' })).toBeVisible();
    await expect(row).toContainText('4 GB');
  });

  test('a scan from Apps shows its progress, then how many apps are measured, then the list', async ({ page }) => {
    await mockCore(page, { ...SCRIPTS.apps, apps: { measuring: true }, hold: 1 });
    await page.goto('/');
    await page.getByRole('navigation').getByRole('button', { name: 'Apps' }).click();
    await page.getByRole('main').getByRole('button', { exact: true, name: 'Scan' }).click();

    const card = page.getByRole('region', { name: 'Scanning' });
    await expect(card).toBeVisible();
    await expect(card.getByRole('progressbar')).toBeVisible();
    await expect(page.getByText(/^Measuring your apps/u)).toHaveCount(0);

    await releaseScan(page);
    await expect(card).toHaveCount(0);
    await expect(page.getByText('Measuring your apps · 2 of 5')).toBeVisible();
    await expect(page.getByRole('progressbar', { name: 'Measuring your apps · 2 of 5' })).toHaveAttribute(
      'aria-valuenow',
      '40',
    );

    await releaseMeasure(page);
    await expect(appsList(page)).toBeVisible();
    await expect(page.getByText(/^Measuring your apps/u)).toHaveCount(0);
  });

  test('Scan again on Apps after a scan shows its progress without Stop, then the list again', async ({ page }) => {
    await mockCore(page, { ...SCRIPTS.apps, hold: 1 });
    await page.goto('/');
    await scanButton(page).click();
    await releaseScan(page);
    await scanFinished(page);
    await page.getByRole('navigation').getByRole('button', { name: 'Apps' }).click();
    await expect(appsList(page)).toBeVisible();
    const main = page.getByRole('main');

    await main.getByRole('button', { name: 'Scan again' }).click();

    const card = page.getByRole('region', { name: 'Scanning' });
    await expect(card).toBeVisible();
    await expect(main.getByRole('button', { name: 'Scan again' })).toHaveCount(0);
    await expect(main.getByRole('button', { name: 'Stop' })).toHaveCount(0);

    await releaseScan(page);
    await expect(card).toHaveCount(0);
    await expect(appsList(page)).toBeVisible();
    await expect(main.getByRole('button', { name: 'Scan again' })).toBeVisible();
  });

  test('Uninstall on a row confirms keep-data and lands on Review', async ({ page }) => {
    await openApps(page);
    await rowUninstall(appRow(page, 'Video Studio'), 'Video Studio').click();
    const dialog = chooser(page);
    await listed(dialog);

    await expect(dialog.getByRole('radio', { name: KEEP })).toBeChecked();
    await expect(dialog.getByRole('radio', { name: EVERYTHING })).not.toBeChecked();
    await expect(dialog.getByRole('list', { name: /^The other files that go with/ })).not.toContainText(
      'Application Support',
    );
    await confirmButton(dialog).click();

    await expect(heading(page, 'Review')).toBeVisible();
    await expect(moved(page)).toContainText('Moved 1 item to the Trash');
  });

  test('switching to everything lists every file and asks the High tick', async ({ page }) => {
    await openApps(page);
    await rowUninstall(appRow(page, 'Video Studio'), 'Video Studio').click();
    const dialog = chooser(page);
    await listed(dialog);

    await dialog.getByRole('radio', { name: EVERYTHING }).click();
    await listed(dialog);

    const files = dialog.getByRole('list', { name: /^The other files that go with/ });
    await expect(files.getByRole('listitem')).toHaveCount(8);
    await expect(files).toContainText('/Library/Application Support/com.example.VideoStudio');
    await expect(confirmButton(dialog)).toBeDisabled();
    await tickHigh(dialog);
    await confirmButton(dialog).click();

    await expect(heading(page, 'Review')).toBeVisible();
    await expect(moved(page)).toContainText('Moved 1 item to the Trash');
  });

  test("the carrier's everything lists the other copy", async ({ page }) => {
    await openApps(page, SCRIPTS.appsTwins);
    await rowUninstall(carrierRow(page), 'Editor').click();
    const dialog = chooser(page);
    await listed(dialog);
    await expect(dialog).toContainText('/Applications/Editor.app');
    await expect(dialog).not.toContainText('/Users/someone/Applications/Editor.app');

    await dialog.getByRole('radio', { name: EVERYTHING }).click();
    await listed(dialog);

    const files = dialog.getByRole('list', { name: /^The other files that go with/ });
    await expect(files.getByRole('listitem').first()).toContainText('/Users/someone/Applications/Editor.app');
    await expect(files).toContainText('/Library/Application Support/Editor');
    await expect(highTick(dialog)).not.toBeChecked();
  });

  test('the older copy removes only this copy', async ({ page }) => {
    await openApps(page, SCRIPTS.appsTwins);
    await rowUninstall(olderRow(page), 'Editor').click();
    const dialog = page.getByRole('dialog', { name: 'Remove this copy' });
    await listed(dialog);

    await expect(dialog).toContainText('Moves only this copy to the Trash.');
    await expect(dialog).toContainText('/Users/someone/Applications/Editor.app');
    await expect(dialog).not.toContainText('Library');
    await expect(dialog.getByRole('button', { name: /more files? that go/ })).toHaveCount(0);
    await confirmButton(dialog).click();

    await expect(heading(page, 'Review')).toBeVisible();
    await expect(moved(page)).toContainText('Moved 1 item to the Trash');
  });

  test('a refused part is named', async ({ page }) => {
    const part = '/Users/someone/Library/LaunchAgents/com.example.VideoStudio.plist';
    await openApps(page, { ...SCRIPTS.apps, cleanup: { ...SCRIPTS.apps.cleanup, uninstallRefused: { 0: part } } });
    await rowUninstall(appRow(page, 'Video Studio'), 'Video Studio').click();
    const dialog = chooser(page);

    await expect(dialog.getByRole('heading', { name: 'Nothing here can be removed' })).toBeVisible();
    await expect(dialog).toContainText('(~/Library/LaunchAgents/com.example.VideoStudio.plist)');
    await expect(dialog.getByRole('radio', { name: KEEP })).toBeChecked();
    await expect(confirmButton(dialog)).toHaveCount(0);
    await expect(dialog.getByRole('button', { name: 'Back to Review' })).toHaveCount(0);
    await dialog.getByRole('button', { name: 'Cancel' }).click();
    await expect(dialog).toHaveCount(0);
  });

  test('the filter keeps the unused apps', async ({ page }) => {
    await openApps(page);
    await expect(appsList(page).getByRole('listitem').filter({ hasText: 'takes' })).not.toHaveCount(0);

    await page.getByRole('radio', { name: 'A year' }).click();

    await expect(appRow(page, 'Old Editor')).toBeVisible();
    await expect(appsList(page)).not.toContainText('Video Studio');
    await expect(appsList(page)).not.toContainText('Terminal Pro');
  });

  test('uninstall from the page keeps the data by default', async ({ page }) => {
    await openApp(page, 'Video Studio');

    await uninstallButton(page).click();

    const dialog = chooser(page);
    await listed(dialog);
    await expect(dialog.getByRole('radio', { name: KEEP })).toBeChecked();
    await expect(dialog.getByRole('radio', { name: EVERYTHING })).not.toBeChecked();
    await expect(dialog).toContainText('Video Studio');
    await expect(dialog.getByRole('region', { name: 'In all' })).toContainText('Medium');
    await expect(dialog.getByRole('button', { name: 'and 4 more files that go with it: Video Studio' })).toBeVisible();
    await confirmButton(dialog).click();

    await expect(moved(page)).toContainText('Moved 1 item to the Trash');
  });

  test('an uninstall asks for the agreement first and goes on after I understand', async ({ page }) => {
    await openApp(page, 'Video Studio', UNACCEPTED);
    await uninstallButton(page).click();
    const sheet = page.getByRole('dialog', { name: 'Before your first cleanup' });
    expect(await preparedCommands(page)).toStrictEqual([]);

    await sheet.getByRole('button', { name: 'I understand' }).click();

    await expect(chooser(page)).toBeVisible();
    expect(await preparedCommands(page)).toStrictEqual(['prepare_uninstall']);
    expect(await acceptedVersions(page)).toStrictEqual([1]);
  });

  test('uninstall everything lists the files in the confirmation', async ({ page }) => {
    await openApp(page, 'Video Studio');
    await uninstallButton(page).click();
    const dialog = chooser(page);

    await dialog.getByRole('radio', { name: EVERYTHING }).click();
    await listed(dialog);

    await expect(dialog.getByRole('region', { name: 'In all' })).toContainText('High');
    await expect(dialog.getByRole('button', { name: /and 8 more files that go with it/ })).toHaveAttribute(
      'aria-expanded',
      'true',
    );
    const files = dialog.getByRole('list', { name: /^The other files that go with/ });
    await expect(files.getByRole('listitem')).toHaveCount(8);
    await expect(files).toContainText('/Library/Preferences/com.example.VideoStudio.plist');
    await expect(files).toContainText('/Library/Application Support/com.example.VideoStudio');
    await expect(files).not.toContainText('Group Containers');
  });

  test('the page lists every file, the kept ones with their reason, and links to the app’s categories', async ({
    page,
  }) => {
    await openApp(page, 'Video Studio');

    const files = page.getByRole('region', { name: 'Its files on your disk' });
    await expect(files.getByRole('region', { name: 'Caches' })).toContainText('Goes with both choices');
    await expect(files.getByRole('region', { name: 'Settings' })).toContainText('Only with everything');
    await expect(files.getByRole('region', { name: 'Files it keeps for you' })).toBeVisible();
    await expect(files).toContainText('Other apps by the same maker may use this folder');
    await page.getByRole('button', { name: 'App caches' }).click();
    await expect(heading(page, 'App caches')).toBeVisible();
  });

  test('the App Management notice asks nothing before macOS refused', async ({ page }) => {
    await openApp(page, 'Video Studio');

    await expect(page.getByText(/macOS may ask you to let Fresher manage apps/)).toBeVisible();
    await expect(page.getByRole('button', { name: 'Open System Settings' })).toHaveCount(0);
  });

  test('the App Management notice offers System Settings once macOS refused', async ({ page }) => {
    await openApp(page, 'Video Studio', SCRIPTS.appsDenied);

    await expect(page.getByText(/macOS did not let Fresher move an app/)).toBeVisible();
    await expect(page.getByRole('button', { name: 'Open System Settings' })).toBeVisible();
  });

  test('an app that needs an administrator offers Show in Finder', async ({ page }) => {
    await openApp(page, 'Disk Tool');

    await expect(page.getByRole('region', { name: 'Why it cannot be uninstalled' })).toContainText(
      'Removing this app needs an administrator',
    );
    await expect(uninstallButton(page)).toHaveCount(0);
    await page.getByRole('button', { name: 'Show in Finder' }).click();

    await expect.poll(() => page.evaluate((key) => (globalThis as never)[key] as number[], REVEALED)).toEqual([4]);
  });

  test('an uninstall comes back by put back from History', async ({ page }) => {
    await openApps(page);
    await page.getByRole('navigation').getByRole('button', { name: 'History' }).click();
    await page.getByRole('tab', { name: 'Cleanups' }).click();
    await page
      .getByRole('list', { name: 'History, newest first' })
      .getByRole('button', { name: /Jan 2, 2025/ })
      .click();

    const item = page.getByRole('list', { name: 'The items of this cleanup' }).getByRole('listitem').first();
    await expect(item).toContainText('Video Studio');
    await expect(item).toContainText('In the Trash.');
    await item.getByRole('button', { name: 'Put back' }).click();

    await expectPutBack(page, 1);
  });

  test('an uninstall of everything goes on after the tick', async ({ page }) => {
    await openApp(page, 'Video Studio');
    await uninstallButton(page).click();
    const dialog = chooser(page);
    await dialog.getByRole('radio', { name: EVERYTHING }).click();
    await listed(dialog);

    await tickHigh(dialog);
    await confirmButton(dialog).click();

    // The core mock refuses a High echo without the tick: the uninstall runs only because it was sent.
    await expect(moved(page)).toContainText('Moved 1 item to the Trash');
  });
});
