import { expect, type Locator, type Page, test } from '@playwright/test';

import { type CoreScript, mockCore, SCRIPTS } from './core-mock';
import { navScan, scanButton, scanFinished } from './support/cards';
import { expectPutBack } from './support/cleanup-mock';
import { expectNoCspViolation, failOnCspViolation } from './support/csp';

// What grew since an earlier scan (plan 010), on the mocked core: the card on Clean up, a category's tile, an app's
// row, and the sums asked again after a put back.

test.beforeEach(async ({ page }) => {
  await failOnCspViolation(page);
});

test.afterEach(async ({ page }) => {
  await expectNoCspViolation(page);
});

const scanned = async (page: Page, script: CoreScript): Promise<void> => {
  await mockCore(page, script);
  await page.goto('/');
  await scanButton(page).click();
  await scanFinished(page);
};

const card = (page: Page): Locator => page.getByRole('region', { name: 'What grew since Dec 24, 2024' });

const tile = (page: Page, category: string): Locator => page.locator(`li[data-category="${category}"]`);

test.describe('negative cases', () => {
  test('before a scan, and after one with nothing to compare with, nothing is said to have grown', async ({ page }) => {
    await mockCore(page, SCRIPTS.demo);
    await page.goto('/');
    await expect(page.getByText(/grew/iu)).toHaveCount(0);

    await scanButton(page).click();
    await scanFinished(page);

    await expect(tile(page, 'demo.caches')).toBeVisible();
    await expect(page.getByText(/grew/iu)).toHaveCount(0);
  });
});

test.describe('positive cases', () => {
  test('after a scan the card lists what grew the most, the largest first, and a tile says how much its category grew', async ({
    page,
  }) => {
    await scanned(page, SCRIPTS.grown);

    const rows = card(page).getByRole('listitem');
    await expect(rows).toHaveCount(5);
    await expect(rows.nth(0)).toContainText('Recorder');
    await expect(rows.nth(0)).toContainText('+3.1 GB');
    await expect(rows.nth(1)).toContainText('Recordings');
    await expect(card(page)).toContainText('and 2 more');
    await expect(card(page)).toContainText('macOS was updated to 27.2');
    await expect(card(page)).toContainText('You cleaned 4 GB with Fresher since then.');
    await expect(tile(page, 'demo.caches')).toContainText(
      /Grew by 1.2\sGB since Dec 24, 2024, even after you cleaned 3.2\sGB/u,
    );
  });

  test("Open Apps opens Apps, where an app's row says how much its data grew", async ({ page }) => {
    await scanned(page, SCRIPTS.grown);

    await card(page).getByRole('button', { name: 'Open Apps' }).click();

    await expect(page.getByRole('heading', { level: 1, name: 'Apps' })).toBeFocused();
    const rows = page.getByRole('list', { name: 'Apps, largest first' }).getByRole('listitem');
    await expect(rows.filter({ hasText: 'Video Studio' })).toContainText('Its data grew by 940 MB since Dec 24, 2024');
    await expect(rows.filter({ hasText: 'Its data grew' })).toHaveCount(1);
  });

  test('a put back from History asks for the overview again: less counts as cleaned', async ({ page }) => {
    await scanned(page, SCRIPTS.grown);
    await page.getByRole('navigation').getByRole('button', { name: 'History' }).click();
    await page.getByRole('tab', { name: 'Cleanups' }).click();
    await page
      .getByRole('list', { name: 'History, newest first' })
      .getByRole('button', { name: /Jan 2, 2025/u })
      .click();
    const items = page.getByRole('list', { name: 'The items of this cleanup' });

    await items
      .getByRole('listitem')
      .filter({ hasText: 'editor-cache' })
      .getByRole('button', { name: 'Put back' })
      .click();
    await expectPutBack(page, 1);
    await navScan(page).click();

    await expect(card(page)).toContainText('You cleaned 800 MB with Fresher since then.');
    await expect(tile(page, 'demo.caches')).toContainText(/Grew by 1.2\sGB since Dec 24, 2024/u);
    await expect(tile(page, 'demo.caches')).not.toContainText('even after you cleaned');
  });
});
