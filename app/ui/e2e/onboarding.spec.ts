import { expect, type Page, test } from '@playwright/test';

import { COMMANDS } from '../src/ipc';
import { mockCore, SCRIPTS } from './core-mock';
import { navScan, scanButton } from './support/cards';
import { expectNoCspViolation, failOnCspViolation } from './support/csp';
import {
  ASKING,
  firstRunHeading,
  NOT_YET,
  ON,
  openFirstRun,
  toNotYet,
  toOn,
  toWaiting,
  WAITING,
} from './support/first-run';
import { onboardingCalls } from './support/onboarding-mock';

// The first-run screen against the mocked core: when it opens, what each press sends, and that it never scans.

test.beforeEach(async ({ page }) => {
  await failOnCspViolation(page);
});

test.afterEach(async ({ page }) => {
  await expectNoCspViolation(page);
});

// How many times the page sent `command`.
const sent = async (page: Page, command: string): Promise<number> =>
  (await onboardingCalls(page)).filter((call) => call.command === command).length;

// The app on Scan with Scan ready: the screen, not the first-run one, and no scan started.
const onScanReady = async (page: Page): Promise<void> => {
  await expect(page.getByRole('heading', { level: 1, name: 'Clean up' })).toBeVisible();
  await expect(navScan(page)).toHaveAttribute('aria-current', 'page');
  await expect(scanButton(page)).toBeEnabled();
  await expect(firstRunHeading(page, ASKING)).toHaveCount(0);
};

test.describe('negative cases', () => {
  test('an answered world opens on Clean up', async ({ page }) => {
    await mockCore(page, SCRIPTS.denied);
    await page.goto('/');

    await onScanReady(page);
    expect(await onboardingCalls(page)).toStrictEqual([]);
  });

  test('a granted world opens on Clean up', async ({ page }) => {
    await mockCore(page, { ...SCRIPTS.demo, onboarding: 'due' });
    await page.goto('/');

    await onScanReady(page);
    expect(await onboardingCalls(page)).toStrictEqual([]);
  });

  test('the first-run screen starts no scan', async ({ page }) => {
    await openFirstRun(page);
    await toWaiting(page);
    await toNotYet(page);

    expect(await sent(page, COMMANDS.startScan)).toBe(0);

    await page.getByRole('button', { name: 'Skip for now' }).click();
    await onScanReady(page);

    expect(await sent(page, COMMANDS.startScan)).toBe(0);
  });

  test('Escape leaves the screen as it is', async ({ page }) => {
    await openFirstRun(page);

    await page.keyboard.press('Escape');

    await expect(firstRunHeading(page, ASKING)).toBeVisible();
    await expect(page.getByRole('navigation', { name: 'Screens' })).toHaveCount(0);
    expect(await onboardingCalls(page)).toStrictEqual([]);
  });
});

test.describe('positive cases', () => {
  test('Skip for now lands on Scan with Scan ready and answers once', async ({ page }) => {
    await openFirstRun(page);

    await page.getByRole('button', { name: 'Skip for now' }).click();

    await onScanReady(page);
    expect(await sent(page, COMMANDS.answerOnboarding)).toBe(1);
  });

  test('Open System Settings then Check again granted shows On and Continue lands on Clean up', async ({ page }) => {
    await openFirstRun(page, SCRIPTS.firstRunGranted);
    await toWaiting(page);

    await toOn(page);

    await expect(page.getByText('Fresher can see every folder. Nothing is read until you press Scan.')).toBeVisible();
    await expect(page.getByRole('button', { name: 'Skip for now' })).toHaveCount(0);

    await page.getByRole('button', { name: 'Continue' }).click();

    await onScanReady(page);
    expect(await sent(page, COMMANDS.probeSystemAccess)).toBe(1);
    expect(await sent(page, COMMANDS.answerOnboarding)).toBe(2);
  });

  test('Check again denied offers Reopen Fresher', async ({ page }) => {
    await openFirstRun(page);
    await toWaiting(page);

    await toNotYet(page);

    await expect(firstRunHeading(page, WAITING)).toBeVisible();
    await expect(page.getByRole('status')).toHaveText(NOT_YET);
    await expect(firstRunHeading(page, ON)).toHaveCount(0);

    await page.getByRole('button', { name: 'Reopen Fresher' }).click();

    await expect.poll(() => sent(page, COMMANDS.relaunch)).toBe(1);
  });

  test('Open System Settings answers once and opens the all-files pane', async ({ page }) => {
    await openFirstRun(page);

    await toWaiting(page);

    await expect
      .poll(() => onboardingCalls(page))
      .toStrictEqual([
        { args: {}, command: COMMANDS.answerOnboarding },
        { args: { capability: { kind: 'all-files' } }, command: COMMANDS.openAccessSettings },
      ]);
  });
});
