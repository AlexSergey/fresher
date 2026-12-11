import { expect, type Page, test } from '@playwright/test';

import { BEFORE_A_SCAN } from '../src/test/diagnostics';
import { mockCore } from './core-mock';
import { expectNoCspViolation, failOnCspViolation } from './support/csp';
import {
  advancedGroup,
  diagnosticsWith,
  exitNotice,
  openAdvanced,
  openReport,
  reportCalls,
  reportDialog,
} from './support/diagnostics';
import { motionOff } from './support/motion';
import { settingsPage } from './support/settings';

// Settings → Advanced and its groups, the session log's switch, the report from the page and from the notice, the
// notice after an unexpected exit, and Clear the scan cache; the page, the dialog and the notice photographed.

const CLEAN = { getPreviousExit: { kind: 'clean' } } as const;

test.beforeEach(async ({ page }) => {
  await motionOff(page);
  await failOnCspViolation(page);
});

// The photograph adds a style element of its own, so a look checks the policy first; every other test, at its end.
const afterEachChecked = (): void => {
  test.afterEach(async ({ page }) => {
    await expectNoCspViolation(page);
  });
};

const looksTheSame = async (page: Page, name: string): Promise<void> => {
  await expectNoCspViolation(page);
  await expect(page).toHaveScreenshot(name);
};

test.describe('negative cases', () => {
  afterEachChecked();

  test('a last session that ended cleanly shows no notice', async ({ page }) => {
    await mockCore(page, diagnosticsWith(CLEAN));
    await page.goto('/');

    await expect(page.getByRole('heading', { level: 1, name: 'Clean up' })).toBeVisible();
    await expect(exitNotice(page)).toHaveCount(0);
  });

  test('before a scan the page says no scan and no problem yet', async ({ page }) => {
    await mockCore(page, diagnosticsWith({ ...CLEAN, getDiagnostics: BEFORE_A_SCAN }));
    await page.goto('/');
    await openAdvanced(page);

    await expect(advancedGroup(page, 'The last scan')).toContainText('No scan yet in this session.');
    await expect(advancedGroup(page, 'Recent problems')).toContainText('No problems in this session.');
    await expect(page.getByRole('switch', { name: 'Record a log file for this session' })).not.toBeChecked();
  });

  test('Cancel closes the report and saves nothing', async ({ page }) => {
    await mockCore(page, diagnosticsWith(CLEAN));
    await page.goto('/');
    await openAdvanced(page);
    const dialog = await openReport(page);

    await dialog.getByRole('button', { name: 'Cancel' }).click();

    await expect(dialog).toBeHidden();
    await expect(page.getByText('Report saved.')).toHaveCount(0);
    expect((await reportCalls(page)).saved).toStrictEqual([]);
  });

  test('Dismiss hides the notice and opens no report', async ({ page }) => {
    await mockCore(page, diagnosticsWith({}));
    await page.goto('/');
    await expect(exitNotice(page)).toBeVisible();

    await page.getByRole('button', { name: 'Dismiss' }).click();

    await expect(exitNotice(page)).toHaveCount(0);
    await expect(reportDialog(page)).toHaveCount(0);
    expect((await reportCalls(page)).paths).toStrictEqual([]);
  });
});

test.describe('positive cases', () => {
  afterEachChecked();

  test('the Advanced page holds its groups, the last scan and the problems', async ({ page }) => {
    await mockCore(page, diagnosticsWith(CLEAN));
    await page.goto('/');
    await openAdvanced(page);

    for (const group of [
      'Fresher and this Mac',
      'Permissions',
      'The last scan',
      'Recent problems',
      'Session log',
      'Report a problem',
    ]) {
      await expect(advancedGroup(page, group)).toBeVisible();
    }
    await expect(advancedGroup(page, 'Fresher and this Mac')).toContainText('macOS');
    await expect(advancedGroup(page, 'The last scan')).toContainText('Full scan');
    await expect(advancedGroup(page, 'Recent problems')).toContainText('The Demo module could not finish.');
  });

  test('the session log switch turns recording on and keeps it on', async ({ page }) => {
    await mockCore(page, diagnosticsWith({ ...CLEAN, getDiagnostics: BEFORE_A_SCAN, recordSessionLog: null }));
    await page.goto('/');
    await openAdvanced(page);
    const record = page.getByRole('switch', { name: 'Record a log file for this session' });
    await expect(record).not.toBeChecked();

    await record.click();

    await expect(record).toBeChecked();
  });

  test('a report from the page: the switch adds the home paths, Save writes it and says so', async ({ page }) => {
    await mockCore(page, diagnosticsWith(CLEAN));
    await page.goto('/');
    await openAdvanced(page);
    const dialog = await openReport(page);
    const text = dialog.getByRole('region', { name: 'The report' });
    await expect(text).not.toContainText('~/Projects/app');

    await dialog.getByRole('switch', { name: 'Include paths in your home folder' }).click();
    await expect(text).toContainText('~/Projects/app');
    await dialog.getByRole('button', { name: 'Save…' }).click();

    await expect(page.getByText('Report saved.')).toBeVisible();
    await expect(dialog).toBeHidden();
    expect(await reportCalls(page)).toStrictEqual({ paths: ['left-out', 'in-home'], saved: [1] });
  });

  test('the notice after an unexpected exit opens the report', async ({ page }) => {
    await mockCore(page, diagnosticsWith({}));
    await page.goto('/');
    await expect(exitNotice(page)).toBeVisible();

    await page.getByRole('button', { name: 'Save a report…' }).click();

    await expect(reportDialog(page)).toBeVisible();
    await expect(reportDialog(page).getByRole('region', { name: 'The report' })).toContainText('# Fresher report');
  });

  test('Clear the scan cache says the cache is empty', async ({ page }) => {
    await mockCore(page, diagnosticsWith(CLEAN));
    await page.goto('/');
    await page.getByRole('navigation').getByRole('button', { name: 'Settings' }).click();
    await settingsPage(page, 'General');
    const row = page.getByText('Clear the scan cache');
    await expect(row).toBeVisible();

    await page.getByRole('button', { exact: true, name: 'Clear' }).click();

    await expect(page.getByText('The scan cache is empty.')).toBeVisible();
  });
});

test.describe('looks', () => {
  test('the Advanced page', async ({ page }) => {
    await mockCore(page, diagnosticsWith(CLEAN));
    await page.goto('/');
    await openAdvanced(page);
    await expect(advancedGroup(page, 'Recent problems')).toContainText('The Demo module could not finish.');
    await page.mouse.move(0, 0);

    await looksTheSame(page, 'advanced.png');
  });

  test('the report dialog', async ({ page }) => {
    await mockCore(page, diagnosticsWith(CLEAN));
    await page.goto('/');
    await openAdvanced(page);
    await openReport(page);
    await expect(reportDialog(page)).toBeVisible();
    await page.mouse.move(0, 0);

    await looksTheSame(page, 'report-dialog.png');
  });

  test('the notice after an unexpected exit', async ({ page }) => {
    await mockCore(page, diagnosticsWith({}));
    await page.goto('/');
    await expect(exitNotice(page)).toBeVisible();
    await page.mouse.move(0, 0);

    await looksTheSame(page, 'exit-notice.png');
  });
});
