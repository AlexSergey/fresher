import { expect, type Locator, type Page, test } from '@playwright/test';

import { HISTORY_SCANS } from '../src/test/history';
import { type CoreScript, mockCore, SCRIPTS } from './core-mock';
import { expectNoCspViolation, failOnCspViolation } from './support/csp';

// History's tab Disk over time (plan 010), on the mocked core: the disk over time, a category's tile, two scans
// compared and another pair chosen, and the way to the cleanups and back.

test.beforeEach(async ({ page }) => {
  await failOnCspViolation(page);
});

test.afterEach(async ({ page }) => {
  await expectNoCspViolation(page);
});

// Opens History on `script`: Disk over time is the tab it opens on.
const openHistory = async (page: Page, script: CoreScript): Promise<void> => {
  await mockCore(page, script);
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'History' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'History' })).toBeFocused();
};

const diskCard = (page: Page): Locator => page.getByRole('region', { name: 'Your disk over time' });

const comparison = (page: Page): Locator => page.getByRole('region', { name: 'Compare two scans' });

const scanAt = (index: number): string => String(HISTORY_SCANS[index]?.at ?? 0);

test.describe('negative cases', () => {
  test('with nothing remembered, History says so and draws nothing', async ({ page }) => {
    await openHistory(page, SCRIPTS.demo);

    await expect(page.getByText('No scans remembered yet')).toBeVisible();
    await expect(diskCard(page)).toHaveCount(0);
    await expect(comparison(page)).toHaveCount(0);
  });

  test('a history written by a newer version shows the notice alone', async ({ page }) => {
    await openHistory(page, SCRIPTS.historyNewer);

    await expect(page.getByText('The history of your scans cannot be read')).toBeVisible();
    await expect(page.getByText(/A newer version of Fresher wrote it/u)).toBeVisible();
    await expect(diskCard(page)).toHaveCount(0);
    await expect(comparison(page)).toHaveCount(0);
  });

  test('one scan has its dot and nothing to compare', async ({ page }) => {
    await openHistory(page, SCRIPTS.historyOneScan);

    await expect(diskCard(page).getByRole('img', { name: /: 1 scans?,/u })).toBeVisible();
    await expect(diskCard(page)).toContainText('One scan so far.');
    await expect(comparison(page)).toHaveCount(0);
  });
});

test.describe('positive cases', () => {
  test('Disk over time opens first: the chart with its mark, the tiles and the comparison', async ({ page }) => {
    await openHistory(page, SCRIPTS.history);

    await expect(page.getByRole('tab', { name: 'Disk over time' })).toHaveAttribute('aria-selected', 'true');
    await expect(diskCard(page).getByRole('img', { name: /^Used space at each scan: 6 scans/u })).toBeVisible();
    await expect(diskCard(page)).toContainText('226 GB used of 500 GB');
    await expect(diskCard(page)).toContainText('macOS 27.2');
    await expect(diskCard(page)).toContainText('No scan for more than two weeks');
    const caches = page.getByRole('article', { name: 'Example caches' });
    await expect(caches).toContainText(/4.2\sGB more since Jan 1, 2025/u);
    await expect(caches.getByRole('img')).toBeVisible();

    await expect(comparison(page).getByRole('combobox', { name: 'From' })).toHaveValue(scanAt(3));
    await expect(comparison(page).getByRole('combobox', { name: 'To' })).toHaveValue(scanAt(5));
    await expect(comparison(page)).toContainText('Video Studio');
    await expect(comparison(page)).toContainText('Recordings');
    await expect(comparison(page)).toContainText(/You cleaned 2\sGB with Fresher between these scans\./u);
  });

  test('choosing another From asks for that comparison and shows it', async ({ page }) => {
    await openHistory(page, SCRIPTS.history);
    await expect(comparison(page)).toContainText('Video Studio');

    await comparison(page).getByRole('combobox', { name: 'From' }).selectOption(scanAt(0));

    await expect(comparison(page).getByRole('combobox', { name: 'From' })).toHaveValue(scanAt(0));
    await expect(comparison(page)).toContainText(
      /No app, folder or category Fresher could compare changed by 100\sMB or more\./u,
    );
    await expect(comparison(page)).not.toContainText('Video Studio');
  });

  test('Cleanups lists the cleanups, and Disk over time comes back with its chart', async ({ page }) => {
    await openHistory(page, SCRIPTS.history);
    await expect(diskCard(page)).toBeVisible();

    await page.getByRole('tab', { name: 'Cleanups' }).click();

    await expect(page.getByRole('tab', { name: 'Cleanups' })).toHaveAttribute('aria-selected', 'true');
    await expect(page.getByText('Waiting in the Trash from cleanups: 4.1 GB')).toBeVisible();
    await expect(diskCard(page)).toHaveCount(0);

    await page.getByRole('tab', { name: 'Disk over time' }).click();

    await expect(diskCard(page).getByRole('img', { name: /^Used space at each scan/u })).toBeVisible();
    await expect(comparison(page)).toContainText('Video Studio');
  });
});
