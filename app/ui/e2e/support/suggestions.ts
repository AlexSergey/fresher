import { expect, type Locator, type Page } from '@playwright/test';

import { navSuggestions } from './cards';

// Suggestions: what Fresher found but does not tick, by section. Its sections are regions named by their titles.

// Opens Suggestions from the sidebar: its title shows.
export const openSuggestions = async (page: Page): Promise<void> => {
  await navSuggestions(page).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Suggestions' })).toBeVisible();
};

// The summary card at the top: the ring and its legend, or one row when there is one section.
export const summaryCard = (page: Page): Locator =>
  page.getByRole('region', { exact: true, name: 'Suggestions by section' });

// The sections' tabs, in the core's order.
export const SECTION_TABS = ['Needs a step', 'Your tools', 'Held back', 'Only you', 'Your data'] as const;

export type SectionTab = (typeof SECTION_TABS)[number];

// The sections' titles, by their tabs.
export const SECTIONS: Readonly<Record<SectionTab, string>> = {
  'Held back': 'Held back for now',
  'Needs a step': 'Needs a step from you',
  'Only you': 'Only you can remove',
  'Your data': 'Your data and the system',
  'Your tools': 'Your tools',
};

// The tabs of the sections, "What you can do": none when one section alone has something.
export const sectionTabs = (page: Page): Locator => page.getByRole('tablist', { exact: true, name: 'What you can do' });

// A section's tab: its name, then the count of what is worth a look when there is any.
export const sectionTab = (page: Page, tab: SectionTab): Locator =>
  sectionTabs(page).getByRole('tab', { name: new RegExp(String.raw`^${tab}(?: · \d+)?$`, 'u') });

// A section of Suggestions, in the page while its tab is open.
const section = (page: Page, tab: SectionTab): Locator =>
  page.getByRole('region', { exact: true, name: SECTIONS[tab] });

export const steps = (page: Page): Locator => section(page, 'Needs a step');

export const tools = (page: Page): Locator => section(page, 'Your tools');

export const heldBack = (page: Page): Locator => section(page, 'Held back');

// What the app cannot remove: the section "Only you can remove".
export const cannotRemove = (page: Page): Locator => section(page, 'Only you');

export const holders = (page: Page): Locator => section(page, 'Your data');

// Opens a section by its tab, or finds it in view when it is the only one, and waits for it: what a test then says is
// not in it is said of a section that shows.
export const openSection = async (page: Page, tab: SectionTab): Promise<Locator> => {
  await expect(summaryCard(page)).toBeVisible();
  if ((await sectionTabs(page).count()) > 0) {
    await sectionTab(page, tab).click();
    await expect(sectionTab(page, tab)).toHaveAttribute('aria-selected', 'true');
  }
  const opened = section(page, tab);
  await expect(opened).toBeVisible();

  return opened;
};

// The toggle over a section's folded lines: "Show 1 more · 120 MB", or "Show less" while they show.
export const foldToggle = (opened: Locator): Locator =>
  opened.getByRole('button', { name: /^Show (?:\d+ more|less)/u });

// The way to the setting after the number of small lines a section does not list.
export const smallSetting = (opened: Locator): Locator => opened.getByRole('button', { name: 'Change in Settings' });

// Unfolds a section's lines past the fifth.
export const unfold = async (opened: Locator): Promise<void> => {
  await expect(foldToggle(opened)).toHaveAttribute('aria-expanded', 'false');
  await foldToggle(opened).click();
  await expect(foldToggle(opened)).toHaveAccessibleName('Show less');
};

// A step's tile, by its title: the core's step, or the count's reason when it has none.
export const stepTile = (page: Page, title: string): Locator =>
  steps(page).getByRole('listitem', { exact: true, name: title });

// A line of Held back for now that nothing ticks (items changed lately, counted): its sentence is the toggle that
// unfolds its items.
export const heldLine = (page: Page, sentence: string): Locator =>
  heldBack(page).getByRole('button', { name: sentence });

// Clean up's tile after its groups: how many suggestions there are, or that only small things are left, and Open
// Suggestions.
export const suggestionsTile = (page: Page): Locator =>
  page.getByRole('region', { name: /^(?:\d+ suggestions?|Only small things)$/u });
