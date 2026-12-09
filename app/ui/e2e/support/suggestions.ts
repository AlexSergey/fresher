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

// A section of Suggestions, by its title.
export const suggestionSection = (page: Page, title: string): Locator =>
  page.getByRole('region', { exact: true, name: title });

export const steps = (page: Page): Locator => suggestionSection(page, 'Needs a step from you');

export const tools = (page: Page): Locator => suggestionSection(page, 'Your tools');

export const heldBack = (page: Page): Locator => suggestionSection(page, 'Held back for now');

// What the app cannot remove: the section "Only you can remove".
export const cannotRemove = (page: Page): Locator => suggestionSection(page, 'Only you can remove');

export const holders = (page: Page): Locator => suggestionSection(page, 'Your data and the system');

// A step's tile, by its title: the core's step, or the count's reason when it has none.
export const stepTile = (page: Page, title: string): Locator =>
  steps(page).getByRole('listitem', { exact: true, name: title });

// A line of Held back for now that nothing ticks (items changed lately, counted): its sentence is the toggle that
// unfolds its items.
export const heldLine = (page: Page, sentence: string): Locator =>
  heldBack(page).getByRole('button', { name: sentence });

// Clean up's tile after its groups: how many suggestions there are, and Open Suggestions.
export const suggestionsTile = (page: Page): Locator => page.getByRole('region', { name: /^\d+ suggestions?$/u });
