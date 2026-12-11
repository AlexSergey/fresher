import { expect, type Locator, type Page } from '@playwright/test';

import { type CoreScript, SCRIPTS } from '../core-mock';
import { settingsPage } from './settings';

// Diagnostics: the Advanced page of Settings, the report dialog and the notice after an unexpected exit.

// The script of the Advanced page with a changed answer.
export const diagnosticsWith = (answers: NonNullable<CoreScript['answers']>): CoreScript => ({
  ...SCRIPTS.diagnostics,
  answers: { ...SCRIPTS.diagnostics.answers, ...answers },
});

// Settings, then its Advanced page.
export const openAdvanced = async (page: Page): Promise<void> => {
  await page.getByRole('navigation').getByRole('button', { name: 'Settings' }).click();
  await settingsPage(page, 'Advanced', 'Advanced');
};

// A group of the Advanced page, by its heading.
export const advancedGroup = (page: Page, heading: string): Locator =>
  page.getByRole('region', { exact: true, name: heading });

export const reportDialog = (page: Page): Locator => page.getByRole('dialog', { name: 'Your report' });

// Opens the report dialog from the page and waits for its text.
export const openReport = async (page: Page): Promise<Locator> => {
  await page.getByRole('button', { name: 'Save a report…' }).click();
  const dialog = reportDialog(page);

  await expect(dialog.getByRole('region', { name: 'The report' })).toContainText('# Fresher report');

  return dialog;
};

// The notice after an unexpected exit, by its title.
export const exitNotice = (page: Page): Locator => page.getByText('Fresher quit unexpectedly last time.');

// What the mocked core was asked: the paths of each prepared report and the ids saved.
export const reportCalls = (page: Page): Promise<{ paths: unknown[]; saved: unknown[] }> =>
  page.evaluate(() => {
    const world = globalThis as unknown as { __reportPaths: unknown[]; __reportsSaved: unknown[] };

    return { paths: [...world.__reportPaths], saved: [...world.__reportsSaved] };
  });
