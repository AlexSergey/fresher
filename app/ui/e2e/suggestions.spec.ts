import { expect, type Locator, type Page, test } from '@playwright/test';

import { type CoreScript, mockCore, SCRIPTS } from './core-mock';
import { navScan, navSuggestions, scanButton, scanFinished } from './support/cards';
import { tickHigh } from './support/confirm';
import { expectNoCspViolation, failOnCspViolation } from './support/csp';
import {
  cannotRemove,
  heldBack,
  holders,
  openSuggestions,
  stepTile,
  suggestionsTile,
  summaryCard,
  tools,
} from './support/suggestions';

// Suggestions in its states (before a scan, nothing to suggest, one section, every section), Check again of a tool,
// a held-back item ticked through Review to the Trash, and Clean up's tile that opens the screen.

test.beforeEach(async ({ page }) => {
  await failOnCspViolation(page);
});

test.afterEach(async ({ page }) => {
  await expectNoCspViolation(page);
});

// The sections' titles, in the core's order.
const SECTIONS = [
  'Needs a step from you',
  'Your tools',
  'Held back for now',
  'Only you can remove',
  'Your data and the system',
] as const;

const HELD = 'held-build-cache';

const scanned = async (page: Page, script: CoreScript): Promise<void> => {
  await mockCore(page, script);
  await page.goto('/');
  await scanButton(page).click();
  await scanFinished(page);
};

const selectionBar = (page: Page): Locator => page.getByRole('region', { name: 'Selection' });

test.describe('negative cases', () => {
  test('before a scan the sidebar counts nothing and Suggestions asks for a scan', async ({ page }) => {
    await mockCore(page, SCRIPTS.suggestions);
    await page.goto('/');

    await expect(navSuggestions(page)).toHaveAccessibleName('Suggestions');
    await openSuggestions(page);
    await expect(page.getByText('what Fresher finds but does not tick shows here')).toBeVisible();
    await expect(summaryCard(page)).toHaveCount(0);
  });

  test('a scan with nothing to suggest shows the calm card, no count and no tile on Clean up', async ({ page }) => {
    await scanned(page, SCRIPTS.xcode);

    await expect(suggestionsTile(page)).toHaveCount(0);
    await expect(page.getByText('Not for Fresher to tick')).toHaveCount(0);
    await expect(navSuggestions(page)).toHaveAccessibleName('Suggestions');
    await openSuggestions(page);
    await expect(page.getByText('Nothing else to do')).toBeVisible();
    await expect(page.getByText('Everything Fresher found is under Clean up.')).toBeVisible();
    await expect(summaryCard(page)).toHaveCount(0);
  });

  test('one section shows no ring: its size, title and line on one row', async ({ page }) => {
    await scanned(page, SCRIPTS.docker);
    await openSuggestions(page);

    const summary = summaryCard(page);
    await expect(summary).toContainText('1 thing Fresher found but does not tick');
    await expect(summary.locator('svg')).toHaveCount(0);
    await expect(summary.getByRole('list', { name: 'Sections' })).toHaveCount(0);
    await expect(tools(page)).toContainText('OrbStack');
  });

  test('nothing on Suggestions is ticked on its own, and only a held-back item has a box', async ({ page }) => {
    await scanned(page, SCRIPTS.suggestions);
    await openSuggestions(page);
    await expect(heldBack(page)).toContainText(HELD);

    const boxes = page.getByRole('main').getByRole('checkbox');
    await expect(boxes).toHaveCount(1);
    await expect(heldBack(page).getByRole('checkbox', { name: `Select ${HELD}` })).not.toBeChecked();
    for (const section of [
      stepTile(page, 'Quit Slack to free 620 MB'),
      tools(page),
      cannotRemove(page),
      holders(page),
    ]) {
      await expect(section.getByRole('checkbox')).toHaveCount(0);
    }
    await expect(selectionBar(page)).toHaveCount(0);
  });
});

test.describe('positive cases', () => {
  test('after a scan the sidebar counts every line', async ({ page }) => {
    await scanned(page, SCRIPTS.suggestions);

    await expect(navSuggestions(page)).toHaveAccessibleName('Suggestions 8 suggestions');
  });

  test('every section shows in the core’s order, under the summary of all of them', async ({ page }) => {
    await scanned(page, SCRIPTS.suggestions);
    await openSuggestions(page);

    const summary = summaryCard(page);
    await expect(summary).toContainText('8 things Fresher found but does not tick');
    await expect(summary.getByRole('list', { name: 'Sections' }).getByRole('listitem')).toHaveText(
      SECTIONS.map((title) => new RegExp(`^${title}`, 'u')),
    );
    await expect(page.getByRole('main').getByRole('heading', { level: 2 })).toHaveText([...SECTIONS]);
    await expect(stepTile(page, 'Quit Slack to free 620 MB')).toContainText('620 MB');
    await expect(tools(page)).toContainText('OrbStack');
    await expect(heldBack(page)).toContainText('420 MB');
    await expect(heldBack(page)).toContainText('4,712 items left out (790 MB)');
    await expect(cannotRemove(page)).toContainText('Needs an administrator');
    await expect(holders(page)).toContainText('42 GB');
  });

  test('Check again dims the card while it asks, then shows what the tool answers', async ({ page }) => {
    await scanned(page, SCRIPTS.suggestions);
    await openSuggestions(page);
    const card = tools(page).locator('[data-insight="docker/orbstack"]');
    await expect(card).toContainText('Used inside3.6 GB');

    await card.getByRole('button', { name: 'Check again' }).click();

    await expect(card.getByRole('status')).toHaveText('Asking OrbStack…');
    await expect(card.locator('[data-busy]')).toBeVisible();
    await expect(card.getByRole('button', { name: 'Check again' })).toBeDisabled();
    await expect(card).toContainText('Used inside3.1 GB');
    await expect(card.getByRole('status')).toHaveText('');
    await expect(card.locator('[data-busy]')).toHaveCount(0);
    await expect(card.getByRole('button', { name: 'Check again' })).toBeEnabled();
  });

  test('a held-back item ticked goes to Review with its reason, asks the High tick and moves to the Trash', async ({
    page,
  }) => {
    await scanned(page, SCRIPTS.suggestions);
    await openSuggestions(page);

    await heldBack(page)
      .getByRole('checkbox', { name: `Select ${HELD}` })
      .check();
    await expect(selectionBar(page)).toContainText('1 item to review');
    await selectionBar(page).getByRole('button', { name: 'Review' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Review' })).toBeFocused();

    const item = page.getByRole('listitem').filter({ hasText: HELD });
    await expect(item).toContainText('Changed or read recently');
    // Review opens with nothing ticked: the user ticks the item there too.
    await page.getByRole('checkbox', { name: `Select ${HELD}` }).check();
    await page.getByRole('button', { exact: true, name: 'Move to the Trash' }).click();

    const dialog = page.getByRole('dialog', { name: 'Move 1 item to the Trash?' });
    await expect(dialog).toContainText('High');
    const confirm = dialog.getByRole('button', { name: 'Yes, move to the Trash' });
    await expect(confirm).toBeDisabled();
    await tickHigh(dialog);
    await confirm.click();

    await expect(page.getByRole('region', { name: 'Moved to the Trash' })).toBeVisible();
  });

  test('Clean up’s tile counts the suggestions and opens Suggestions', async ({ page }) => {
    await scanned(page, SCRIPTS.suggestions);

    await expect(page.getByText('Not for Fresher to tick')).toBeVisible();
    const tile = suggestionsTile(page);
    await expect(tile).toHaveAccessibleName('8 suggestions');
    await tile.getByRole('button', { name: 'Open Suggestions' }).click();

    await expect(page.getByRole('heading', { level: 1, name: 'Suggestions' })).toBeVisible();
    await navScan(page).click();
    await expect(suggestionsTile(page)).toBeVisible();
  });
});
