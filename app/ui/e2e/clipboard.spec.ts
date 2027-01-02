import { expect, test } from '@playwright/test';

import { DOCKER_DICTIONARY } from '../src/test/docker-scan';
import { mockCore, SCRIPTS } from './core-mock';
import { navSuggestions, scanButton, scanFinished } from './support/cards';
import { expectNoCspViolation, failOnCspViolation } from './support/csp';

// What only Chromium can check: WebKit does not grant reading the clipboard. Every other spec runs in WebKit, the
// engine the app has on macOS; `flows.spec.ts` checks there what Copy says.

test.beforeEach(async ({ page }) => {
  await failOnCspViolation(page);
});

test.afterEach(async ({ page }) => {
  await expectNoCspViolation(page);
});

test.describe('positive cases', () => {
  test('Copy puts the command line on the clipboard and says Copied', async ({ context, page }) => {
    await context.grantPermissions(['clipboard-read', 'clipboard-write']);
    await mockCore(page, SCRIPTS.docker);
    await page.goto('/');
    await scanButton(page).click();
    await scanFinished(page);
    await navSuggestions(page).click();
    await page.getByRole('region', { name: 'Your tools' }).getByRole('button', { name: 'Details' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'OrbStack' })).toBeFocused();
    const part = page
      .locator('[data-screen^="insight:"]:not([aria-hidden])')
      .getByRole('listitem')
      .filter({ hasText: DOCKER_DICTIONARY['docker.part.build-cache.label'] ?? '' });

    await part.getByRole('button', { name: 'Copy' }).click();

    await expect(part).toContainText('Copied.');
    expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(
      'docker --context orbstack builder prune --all',
    );
  });
});
