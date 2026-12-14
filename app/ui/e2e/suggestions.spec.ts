import { expect, type Locator, type Page, test } from '@playwright/test';

import { COMMANDS } from '../src/ipc';
import { type CoreScript, mockCore, releaseScan, SCRIPTS } from './core-mock';
import { navScan, navSuggestions, scanButton, scanFinished } from './support/cards';
import { tickHigh } from './support/confirm';
import { expectNoCspViolation, failOnCspViolation } from './support/csp';
import { onboardingCalls } from './support/onboarding-mock';
import { settingsPage } from './support/settings';
import {
  cannotRemove,
  foldToggle,
  heldBack,
  holders,
  openSection,
  openSuggestions,
  SECTION_TABS,
  SECTIONS,
  sectionTab,
  sectionTabs,
  steps,
  stepTile,
  suggestionsTile,
  summaryCard,
  tools,
  unfold,
} from './support/suggestions';

// Suggestions in its states (before a scan, nothing to suggest, one section, every section, only small things), its
// tabs and its legend, the small lines folded and the setting that says what is small, Check again of a tool, the way
// back from a tool's details, a held-back item ticked through Review to the Trash, and Clean up's tile that opens the
// screen.

test.beforeEach(async ({ page }) => {
  await failOnCspViolation(page);
});

test.afterEach(async ({ page }) => {
  await expectNoCspViolation(page);
});

const HELD = 'held-build-cache';

const scanned = async (page: Page, script: CoreScript): Promise<void> => {
  await mockCore(page, script);
  await page.goto('/');
  await scanButton(page).click();
  await scanFinished(page);
};

// The held-back rows of the folded script, by what their boxes say.
const heldBox = (page: Page, name: string): Locator =>
  heldBack(page).getByRole('checkbox', { exact: true, name: `Select ${name}` });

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

  test('Scan again keeps nothing of the last scan: no count, no summary and no tab until the new lines come', async ({
    page,
  }) => {
    await mockCore(page, { ...SCRIPTS.suggestions, hold: 1 });
    await page.goto('/');
    await scanButton(page).click();
    await releaseScan(page);
    await scanFinished(page);
    await openSuggestions(page);
    await openSection(page, 'Held back');

    await page.getByRole('button', { exact: true, name: 'Scan again' }).click();

    await expect(page.getByRole('button', { exact: true, name: 'Scan again' })).toHaveCount(0);
    await expect(navSuggestions(page)).toHaveAccessibleName('Suggestions');
    await expect(summaryCard(page)).toHaveCount(0);
    await expect(sectionTabs(page)).toHaveCount(0);
    await expect(page.getByText('Nothing else to do')).toHaveCount(0);

    await releaseScan(page);

    await expect(navSuggestions(page)).toHaveAccessibleName('Suggestions 8 suggestions');
    await expect(sectionTab(page, 'Held back')).toHaveAttribute('aria-selected', 'true');
    await expect(heldBack(page)).toContainText(HELD);
  });

  test('one section shows no ring: its size, title and line on one row', async ({ page }) => {
    await scanned(page, SCRIPTS.docker);
    await openSuggestions(page);

    const summary = summaryCard(page);
    await expect(summary).toContainText('1 thing Fresher found but does not tick');
    await expect(summary.locator('svg')).toHaveCount(0);
    await expect(summary.getByRole('list', { name: 'Sections' })).toHaveCount(0);
    await expect(sectionTabs(page)).toHaveCount(0);
    await expect(tools(page)).toContainText('OrbStack');
  });

  test('nothing on Suggestions is ticked on its own, and only a held-back item has a box', async ({ page }) => {
    await scanned(page, SCRIPTS.suggestions);
    await openSuggestions(page);

    const boxes = page.getByRole('main').getByRole('checkbox');
    for (const [tab, line] of [
      ['Needs a step', 'Quit Slack to free 620 MB'],
      ['Your tools', 'OrbStack'],
      ['Only you', 'Needs an administrator'],
      ['Your data', '42 GB'],
    ] as const) {
      await expect(await openSection(page, tab)).toContainText(line);
      await expect(boxes).toHaveCount(0);
    }
    await expect(await openSection(page, 'Held back')).toContainText(HELD);
    await expect(boxes).toHaveCount(1);
    await expect(heldBack(page).getByRole('checkbox', { name: `Select ${HELD}` })).not.toBeChecked();
    await expect(selectionBar(page)).toHaveCount(0);
  });

  test('only small things left: no count anywhere, and the lines wait behind Show more', async ({ page }) => {
    await scanned(page, SCRIPTS.suggestionsSmall);

    await expect(navSuggestions(page)).toHaveAccessibleName('Suggestions');
    await expect(suggestionsTile(page)).toHaveAccessibleName('Only small things');
    await suggestionsTile(page).getByRole('button', { name: 'Open Suggestions' }).click();
    await expect(summaryCard(page)).toContainText('Only small things');
    await expect(sectionTabs(page).getByRole('tab')).toHaveText(['Needs a step', 'Held back']);

    for (const [tab, toggle, names] of [
      ['Needs a step', /^Show 2 more · 55 MB$/u, ['Quit Editor to free 40 MB', 'Quit Mailer to free 15 MB']],
      ['Held back', /^Show 2 more · 72 MB$/u, ['small-60', 'small-12']],
    ] as const) {
      const section = await openSection(page, tab);
      await expect(section).toContainText('Nothing here takes 100 MB or more.');
      await expect(foldToggle(section)).toHaveAccessibleName(toggle);
      await expect(section.getByRole('listitem')).toHaveCount(0);
      await unfold(section);
      for (const name of names) {
        await expect(section).toContainText(name);
      }
    }
  });
});

test.describe('positive cases', () => {
  test('after a scan the sidebar counts every line worth a look', async ({ page }) => {
    await scanned(page, SCRIPTS.suggestions);

    await expect(navSuggestions(page)).toHaveAccessibleName('Suggestions 8 suggestions');
  });

  test('every section has a tab with its count, in the core’s order, under the summary of all of them', async ({
    page,
  }) => {
    await scanned(page, SCRIPTS.suggestions);
    await openSuggestions(page);

    const summary = summaryCard(page);
    await expect(summary).toContainText('8 things Fresher found but does not tick');
    await expect(summary.getByRole('list', { name: 'Sections' }).getByRole('listitem')).toHaveText(
      SECTION_TABS.map((tab) => new RegExp(`^${tab}`, 'u')),
    );
    await expect(sectionTabs(page).getByRole('tab')).toHaveText([
      'Needs a step · 1',
      'Your tools · 1',
      'Held back · 2',
      'Only you · 2',
      'Your data · 2',
    ]);
    // The first is open; each opens alone, with its whole title.
    await expect(sectionTab(page, 'Needs a step')).toHaveAttribute('aria-selected', 'true');
    await expect(stepTile(page, 'Quit Slack to free 620 MB')).toContainText('620 MB');
    for (const tab of SECTION_TABS) {
      await openSection(page, tab);
      await expect(page.getByRole('main').getByRole('heading', { level: 2 })).toHaveText([SECTIONS[tab]]);
    }
    await openSection(page, 'Your tools');
    await expect(tools(page)).toContainText('OrbStack');
    await openSection(page, 'Held back');
    await expect(heldBack(page)).toContainText('420 MB');
    await expect(heldBack(page)).toContainText('4,712 items left out (790 MB)');
    await openSection(page, 'Only you');
    await expect(cannotRemove(page)).toContainText('Needs an administrator');
    await openSection(page, 'Your data');
    await expect(holders(page)).toContainText('42 GB');
  });

  test('a row of the legend opens its tab and takes the focus there', async ({ page }) => {
    await scanned(page, SCRIPTS.suggestions);
    await openSuggestions(page);
    const row = (tab: string): Locator => summaryCard(page).getByRole('button', { name: new RegExp(`^${tab} `, 'u') });

    for (const tab of [...SECTION_TABS].reverse()) {
      await row(tab).click();

      await expect(sectionTab(page, tab)).toBeFocused();
      await expect(sectionTab(page, tab)).toHaveAttribute('aria-selected', 'true');
      await expect(page.getByRole('main').getByRole('heading', { level: 2 })).toHaveText([SECTIONS[tab]]);
    }
  });

  test('the five largest are in view, the rest behind Show more, the largest first', async ({ page }) => {
    await scanned(page, SCRIPTS.suggestionsFolded);
    await expect(navSuggestions(page)).toHaveAccessibleName('Suggestions 11 suggestions');
    await openSuggestions(page);

    const step = await openSection(page, 'Needs a step');
    await expect(foldToggle(step)).toHaveAccessibleName('Show 2 more · 55 MB');
    await expect(stepTile(page, 'Quit Slack to free 620 MB')).toBeVisible();
    await expect(stepTile(page, 'Quit Editor to free 40 MB')).toHaveCount(0);
    await unfold(step);
    await expect(stepTile(page, 'Quit Editor to free 40 MB')).toBeVisible();
    await expect(stepTile(page, 'Quit Mailer to free 15 MB')).toBeVisible();

    const held = await openSection(page, 'Held back');
    const rows = held.getByRole('list', { name: 'Items held back for now' }).getByRole('listitem');
    const large = ['large-420', 'large-390', 'large-310', 'large-260', 'large-180'].map(
      (name) => new RegExp(`^Select ${name}`, 'u'),
    );
    await expect(rows).toHaveText(large);
    await expect(foldToggle(held)).toHaveAccessibleName('Show 4 more · 195 MB');
    await expect(held).not.toContainText('2 items left out (3 MB)');
    await unfold(held);
    await expect(rows).toHaveText([...large, /^Select large-120/u, /^Select small-60/u, /^Select small-12/u]);
    await expect(held).toContainText('2 items left out (3 MB)');

    await foldToggle(held).click();

    await expect(rows).toHaveText(large);
    await expect(foldToggle(held)).toHaveAccessibleName('Show 4 more · 195 MB');
  });

  test('a small row ticked stays in view when the rest folds, and goes to Review', async ({ page }) => {
    await scanned(page, SCRIPTS.suggestionsFolded);
    await openSuggestions(page);
    const held = await openSection(page, 'Held back');
    await unfold(held);
    await heldBox(page, 'small-12').check();

    await foldToggle(held).click();

    await expect(heldBox(page, 'small-12')).toBeChecked();
    await expect(heldBox(page, 'small-12')).toBeVisible();
    await expect(heldBox(page, 'small-60')).toHaveCount(0);
    await expect(held.getByRole('checkbox')).toHaveCount(6);
    await expect(foldToggle(held)).toHaveAccessibleName('Show 3 more · 183 MB');
    // It stays ticked and in view on the way to another tab and back.
    await openSection(page, 'Your data');
    await openSection(page, 'Held back');
    await expect(heldBox(page, 'small-12')).toBeChecked();

    await expect(selectionBar(page)).toContainText('1 item to review');
    await selectionBar(page).getByRole('button', { name: 'Review' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Review' })).toBeFocused();
    await expect(page.getByRole('listitem').filter({ hasText: 'small-12' })).toContainText('Changed or read recently');
  });

  test('the smallest suggestion to show, changed in Settings, changes the fold and the count with no scan', async ({
    page,
  }) => {
    await scanned(page, SCRIPTS.suggestionsFolded);
    const scans = async (): Promise<number> =>
      (await onboardingCalls(page)).filter(({ command }) => command === COMMANDS.startScan).length;
    expect(await scans()).toBe(1);
    await openSuggestions(page);
    await expect(foldToggle(await openSection(page, 'Held back'))).toHaveAccessibleName('Show 4 more · 195 MB');

    await page.getByRole('button', { exact: true, name: 'Settings' }).click();
    await settingsPage(page, 'Scan', 'Scan');
    await page.getByRole('combobox', { name: 'Smallest suggestion to show' }).selectOption({ label: '500 MB' });

    await expect(navSuggestions(page)).toHaveAccessibleName('Suggestions 5 suggestions');
    await openSuggestions(page);
    await expect(summaryCard(page)).toContainText('5 things Fresher found but does not tick');
    const held = await openSection(page, 'Held back');
    await expect(held).toContainText('Nothing here takes 500 MB or more.');
    await expect(held.getByRole('checkbox')).toHaveCount(0);
    await expect(foldToggle(held)).toHaveAccessibleName('Show 9 more · 1.8 GB');
    await expect(sectionTab(page, 'Held back')).toHaveText('Held back');
    await openSection(page, 'Needs a step');
    await expect(steps(page).getByRole('listitem', { name: 'Quit Slack to free 620 MB' })).toBeVisible();
    expect(await scans()).toBe(1);
  });

  test('Back from a tool’s Details opens Your tools, the first tab after a visit elsewhere', async ({ page }) => {
    await scanned(page, SCRIPTS.suggestions);
    await openSuggestions(page);
    await openSection(page, 'Your tools');
    await tools(page).getByRole('button', { name: 'Details' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'OrbStack' })).toBeFocused();

    await page.getByRole('button', { name: 'Back' }).click();

    await expect(sectionTab(page, 'Your tools')).toHaveAttribute('aria-selected', 'true');
    await expect(tools(page)).toContainText('OrbStack');
    await navScan(page).click();
    await openSuggestions(page);
    await expect(sectionTab(page, 'Needs a step')).toHaveAttribute('aria-selected', 'true');
  });

  test('Check again dims the card while it asks, then shows what the tool answers', async ({ page }) => {
    await scanned(page, SCRIPTS.suggestions);
    await openSuggestions(page);
    await openSection(page, 'Your tools');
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
    await openSection(page, 'Held back');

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
