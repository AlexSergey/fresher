import { expect, type Locator, type Page, test } from '@playwright/test';

import { PLAN_GONE } from '../src/test/cleanup-plan';
import { type CoreScript, firstRelease, mockCore, SCRIPTS } from './core-mock';
import {
  details,
  navScan,
  navSuggestions,
  openDetails,
  scanButton,
  scanFinished,
  tickAllInReview,
  tickItemsOf,
} from './support/cards';
import { requestQuit } from './support/cleanup-mock';
import { expectNoCspViolation, failOnCspViolation } from './support/csp';
import {
  ASKING,
  firstRunHeading,
  notYetNote,
  ON,
  openFirstRun,
  toNotYet,
  toOn,
  toWaiting,
  WAITING,
} from './support/first-run';
import { motionOff } from './support/motion';
import { settingsPage } from './support/settings';
import {
  foldToggle,
  heldBack,
  holders,
  openSection,
  openSuggestions,
  smallSetting,
  suggestionsTile,
  summaryCard,
  tools,
  unfold,
} from './support/suggestions';

// Every screen in each of its states, motion off, in WebKit.

// An ignored path under the mocked home, longer than any row.
const IGNORED_LONG_PATH =
  '/Users/someone/Projects/archive/2019/a-folder-with-a-long-name/and-another-one-inside-it/photos-of-the-summer.bin';

const open = async (page: Page, script: CoreScript): Promise<void> => {
  await mockCore(page, script);
  await page.goto('/');
  await expect(page.getByRole('heading', { level: 1, name: 'Clean up' })).toBeVisible();
  await expect(scanButton(page)).toBeVisible();
};

// Scans and waits for the overview the core answers at the end and the disk card's sizes after it, then for the
// tiles: the store may ask for them again up to 250 ms after the scan's end, with an empty screen until then.
const scan = async (page: Page): Promise<void> => {
  await scanButton(page).click();
  await scanFinished(page);
  await expect(page.getByText('can be freed', { exact: true })).toBeVisible();
  await expect(page.locator('[data-card]').first()).toBeVisible();
};

const go = async (page: Page, nav: RegExp | string, heading: string): Promise<void> => {
  await page.getByRole('button', { name: nav }).first().click();
  await expect(page.getByRole('heading', { level: 1, name: heading })).toBeFocused();
};

// The Ignored section of Settings on one tab, with the Debug section and a path longer than its row ignored.
const ignoredSection = async (page: Page, tab: string): Promise<Locator> => {
  await page.addInitScript(
    (paths) => {
      sessionStorage.setItem('fresher.mock.ignore', JSON.stringify({ paths }));
    },
    [IGNORED_LONG_PATH],
  );
  await open(page, SCRIPTS.ignoring);
  await go(page, 'Settings', 'General');
  await settingsPage(page, 'Ignored', 'Ignored');
  const section = page.getByRole('region', { exact: true, name: 'Ignored' });
  await section.getByRole('tab', { name: /^Sections/u }).click();
  await page.getByRole('switch', { name: 'Ignore Debug' }).click();
  await section.getByRole('tab', { name: new RegExp(`^${tab}`, 'u') }).click();
  await section.scrollIntoViewIfNeeded();

  return section;
};

// Ticks both categories of the demo scan and opens the review.
const reviewAll = async (page: Page, script: CoreScript): Promise<void> => {
  await open(page, script);
  await scan(page);
  await page.getByRole('checkbox', { name: 'Select Example caches' }).check();
  await page.getByRole('checkbox', { name: 'Select Example downloads' }).check();
  await go(page, /^Review/, 'Review');
  await tickAllInReview(page);
};

// The first cleanup of a world where the agreement was never accepted: the sheet is open.
const agreementSheet = async (page: Page): Promise<Locator> => {
  await reviewAll(page, { ...SCRIPTS.cleaning, agreement: 'not-accepted' });
  await page.getByRole('button', { exact: true, name: 'Move to the Trash' }).click();
  const sheet = page.getByRole('dialog', { name: 'Before your first cleanup' });
  await expect(sheet.getByRole('button', { name: 'Not now' })).toBeFocused();

  return sheet;
};

const confirmation = async (page: Page, script: CoreScript): Promise<Locator> => {
  await reviewAll(page, script);
  await page.getByRole('button', { exact: true, name: 'Move to the Trash' }).click();
  const dialog = page.getByRole('dialog');
  await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();

  return dialog;
};

// A permanent delete confirmed, held part way through its first item.
const longDelete = async (page: Page): Promise<void> => {
  const dialog = await confirmation(page, SCRIPTS.cleaningLong);
  await dialog.getByRole('checkbox', { name: /^Delete permanently instead/ }).check();
  await dialog.getByRole('button', { name: 'Delete permanently' }).click();
};

// Ollama's models ticked on Scan, the review open and the confirmation asked for.
const ollamaConfirmation = async (page: Page): Promise<Locator> => {
  await open(page, SCRIPTS.localAiModelsOllama);
  await scan(page);
  await tickItemsOf(page, 'Ollama models');
  await go(page, /^Review/, 'Review');
  await page.getByRole('button', { exact: true, name: 'Move to the Trash' }).click();
  const dialog = page.getByRole('dialog', { name: 'Move 3 items to the Trash?' });
  await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();

  return dialog;
};

// The downloads scanned on Scan: the Low, Medium and High zones.
const downloadsScanned = async (page: Page): Promise<void> => {
  await mockCore(page, SCRIPTS.downloads);
  await page.goto('/');
  await scanButton(page).click();
  await scanFinished(page);
};

// The installers (Low) and the big untouched file (High) ticked, and the review open: both parts.
const reviewDownloads = async (page: Page): Promise<void> => {
  await downloadsScanned(page);
  await page.getByRole('checkbox', { name: 'Select Old installers' }).check();
  await tickItemsOf(page, 'Big unopened downloads');
  await go(page, /^Review/, 'Review');
  await tickAllInReview(page);
};

// The confirmation of the downloads' High plan, its High tick off.
const highConfirmation = async (page: Page): Promise<Locator> => {
  await reviewDownloads(page);
  await page.getByRole('button', { exact: true, name: 'Move to the Trash' }).click();
  const dialog = page.getByRole('dialog', { name: 'Move 3 items to the Trash?' });
  await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();

  return dialog;
};

const looksTheSame = async (page: Page, name: string): Promise<void> => {
  await expectNoCspViolation(page);
  await expect(page).toHaveScreenshot(name);
};

// Scans `script` and opens the details of `category` from its card.
const detailsAfter = async (
  page: Page,
  script: (typeof SCRIPTS)[keyof typeof SCRIPTS],
  category: string,
): Promise<void> => {
  await mockCore(page, script);
  await page.goto('/');
  await scanButton(page).click();
  await scanFinished(page);
  await openDetails(page, category);
};

const TEMP_PAGE = 'Temporary files';
const LOGS_PAGE = 'Logs and crash reports';

// Settings, with the temporary files module's number field in view.
const tempSettings = async (page: Page): Promise<void> => {
  await mockCore(page, SCRIPTS.temp);
  await page.goto('/');
  await page.getByRole('button', { name: 'Settings' }).first().click();
  await expect(page.getByRole('heading', { level: 1, name: 'General' })).toBeFocused();
  await settingsPage(page, TEMP_PAGE, 'System', TEMP_PAGE);
  const days = page.getByRole('spinbutton', { name: 'Offer temporary files unchanged for' });
  await expect(days).toHaveValue('7');
  await days.scrollIntoViewIfNeeded();
};

// Settings, with the logs module's days field in view.
const logsSettings = async (page: Page): Promise<void> => {
  await mockCore(page, SCRIPTS.logs);
  await page.goto('/');
  await page.getByRole('button', { name: 'Settings' }).first().click();
  await expect(page.getByRole('heading', { level: 1, name: 'General' })).toBeFocused();
  await settingsPage(page, LOGS_PAGE, 'System', LOGS_PAGE);
  const days = page.getByRole('spinbutton', { name: 'Offer logs and crash reports unchanged for' });
  await expect(days).toHaveValue('7');
  await days.scrollIntoViewIfNeeded();
};

// Settings, with the AI assistants module's days field in view.
const aiAssistantsSettings = async (page: Page): Promise<void> => {
  await mockCore(page, SCRIPTS.aiAssistants);
  await page.goto('/');
  await page.getByRole('button', { name: 'Settings' }).first().click();
  await expect(page.getByRole('heading', { level: 1, name: 'General' })).toBeFocused();
  await settingsPage(page, 'AI coding assistants', 'Development', 'AI coding assistants');
  const days = page.getByRole('spinbutton', { name: 'Offer sessions untouched for' });
  await expect(days).toHaveValue('14');
  await days.scrollIntoViewIfNeeded();
};

// WebStorm's three categories ticked (its settings, Look before removing, one by one), the review open and the confirmation (it names Medium) asked for.
const jetbrainsConfirmation = async (page: Page): Promise<Locator> => {
  await mockCore(page, SCRIPTS.jetbrains);
  await page.goto('/');
  await scanButton(page).click();
  await scanFinished(page);
  for (const name of ['caches', 'logs']) {
    await page.getByRole('checkbox', { name: new RegExp(`^Select Old JetBrains IDE ${name}`) }).check();
  }
  const settings = await page
    .locator('section[data-level]')
    .getByRole('heading', { level: 3, name: /^Old JetBrains IDE settings/u })
    .textContent();
  await tickItemsOf(page, settings ?? '');
  await page.getByRole('region', { name: 'Selection' }).getByRole('button', { name: 'Review' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Review' })).toBeFocused();
  await tickAllInReview(page);
  await page.getByRole('button', { exact: true, name: 'Move to the Trash' }).click();
  const dialog = page.getByRole('dialog', { name: 'Move 3 items to the Trash?' });
  await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();

  return dialog;
};

// Scans, opens the one card of Suggestions' tools and waits for the insight screen's title to take the focus.
const insightAfter = async (page: Page, script: CoreScript, title: string): Promise<void> => {
  await mockCore(page, script);
  await page.goto('/');
  await scanButton(page).click();
  await scanFinished(page);
  await navSuggestions(page).click();
  await page.getByRole('region', { name: 'Your tools' }).getByRole('button', { name: 'Details' }).click();
  await expect(page.getByRole('heading', { level: 1, name: title })).toBeFocused();
};

// Scans and opens Suggestions, the pointer off every control.
const suggestionsAfter = async (page: Page, script: CoreScript): Promise<void> => {
  await mockCore(page, script);
  await page.goto('/');
  await scanButton(page).click();
  await scanFinished(page);
  await openSuggestions(page);
  await page.mouse.move(0, 0);
};

test.beforeEach(async ({ page }) => {
  await motionOff(page);
  await failOnCspViolation(page);
});

test.describe('positive cases', () => {
  test.describe('first run', () => {
    test('asking', async ({ page }) => {
      await openFirstRun(page);

      await expect(firstRunHeading(page, ASKING)).toBeVisible();

      await looksTheSame(page, 'first-run-asking.png');
    });

    test('waiting', async ({ page }) => {
      await openFirstRun(page);
      await toWaiting(page);

      await expect(firstRunHeading(page, WAITING)).toBeVisible();

      await looksTheSame(page, 'first-run-waiting.png');
    });

    test('not yet', async ({ page }) => {
      await openFirstRun(page);
      await toWaiting(page);
      await toNotYet(page);

      await expect(firstRunHeading(page, WAITING)).toBeVisible();
      await expect(notYetNote(page)).toBeVisible();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'first-run-not-yet.png');
    });

    test('on', async ({ page }) => {
      await openFirstRun(page, SCRIPTS.firstRunGranted);
      await toWaiting(page);
      await toOn(page);

      await expect(firstRunHeading(page, ON)).toBeVisible();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'first-run-on.png');
    });
  });

  test.describe('scan', () => {
    test('before a scan', async ({ page }) => {
      await open(page, SCRIPTS.demo);
      await expect(navScan(page)).toHaveAttribute('aria-current', 'page');

      await looksTheSame(page, 'start-screen.png');
    });

    test('scanning, paused mid-stream', async ({ page }) => {
      await open(page, SCRIPTS.live);
      await scanButton(page).click();
      await expect(page.getByText('2.3 GB').first()).toBeAttached();
      await expect(page.getByRole('progressbar', { name: 'Scanning, 75 percent' })).toBeVisible();
      await expect(page.getByRole('button', { name: 'Details' })).toHaveCount(0);

      await looksTheSame(page, 'scan-scanning.png');
    });

    test('a finished scan', async ({ page }) => {
      await open(page, SCRIPTS.demo);
      await scan(page);
      await expect(page.locator('section[data-level]').getByRole('button', { name: 'Details' })).toHaveCount(2);

      await looksTheSame(page, 'finished-scan.png');
    });

    test('a finished scan while High is withheld', async ({ page }) => {
      await open(page, firstRelease(SCRIPTS.demo));
      await scan(page);
      await expect(page.locator('section[data-level]').getByRole('button', { name: 'Details' })).toHaveCount(2);
      await expect(page.getByRole('navigation').getByRole('button', { name: 'Largest' })).toHaveCount(0);

      await looksTheSame(page, 'finished-scan-withheld.png');
    });

    test('a partial scan', async ({ page }) => {
      await open(page, SCRIPTS.partial);
      await scan(page);
      await expect(page.getByText(/^3 folders could not be read, and no permission opens them\./u)).toBeVisible();

      await looksTheSame(page, 'scan-partial.png');
    });

    test('a failed scan', async ({ page }) => {
      await open(page, SCRIPTS.failed);
      // A failed scan shows no size: its error says the end.
      await scanButton(page).click();
      await expect(
        page.getByText('The demo module stopped with an error, as it was told to.', { exact: true }),
      ).toBeVisible();

      await looksTheSame(page, 'scan-failed.png');
    });

    test('the sandbox banner', async ({ page }) => {
      await open(page, SCRIPTS.sandboxed);
      await expect(page.getByRole('note')).toContainText(
        "Sandbox · /Users/dev/sandboxes/trial · Cleanups move items to the sandbox's Trash: " +
          '/Users/dev/sandboxes/trial/home/.Trash · Simulated: open apps.',
      );

      await looksTheSame(page, 'banner-sandbox.png');
    });

    test('the development banner', async ({ page }) => {
      await open(page, SCRIPTS.development);
      await expect(page.getByRole('note')).toContainText('nothing can be removed outside a sandbox');

      await looksTheSame(page, 'banner-development.png');
    });

    test('Full Disk Access denied', async ({ page }) => {
      await open(page, SCRIPTS.denied);
      await scan(page);
      await expect(page.getByText('Some folders were not scanned. Suggestions says how to open them.')).toBeVisible();

      await looksTheSame(page, 'scan-access-denied.png');
    });
  });

  test.describe("a category's details", () => {
    test('with a finding ticked, and nothing of what was left out', async ({ page }) => {
      await open(page, SCRIPTS.demo);
      await scan(page);
      await page.getByRole('checkbox', { name: 'Select Example downloads' }).check();
      await openDetails(page, 'Example caches');
      await page.getByRole('checkbox', { name: 'Select Example: browser-cache' }).check();
      await expect(page.getByRole('region', { name: 'Selection' })).toContainText('2 items to review');
      await expect(details(page)).not.toContainText('left out');

      await looksTheSame(page, 'category-details.png');
    });

    for (const [script, category, line, file] of [
      ['jetbrains', 'Old JetBrains IDE settings', '2 items left out (600 MB)', 'category-details-jetbrains.png'],
      ['temp', 'Old temporary files', '3 items kept (12 MB)', 'category-details-temp.png'],
      ['logs', 'Old app logs', '1 item left out (3 MB)', 'category-details-logs.png'],
      ['aiAssistants', 'Old AI assistant sessions', '1 item left out (2 MB)', 'category-details-ai-assistants.png'],
      ['devCachesXcodeOpen', "Gradle's caches", '1 item kept (35 MB)', 'category-details-dev-caches.png'],
      ['appCaches', 'App caches', '1 item left out (90 MB)', 'category-details-app-caches.png'],
      ['appCachesBrowsers', 'Browser caches', '1 item left out (30 MB)', 'category-details-app-caches-browsers.png'],
      ['appLeftovers', 'Caches of removed apps', '1 item left out (220 MB)', 'category-details-app-leftovers.png'],
      ['downloads', 'Unfinished downloads', '1 item left out (48 MB)', 'category-details-downloads.png'],
      ['staleProjects', 'Packages of old projects', '2 items left out', 'category-details-stale-projects.png'],
      ['localAiModels', 'Hugging Face models', '1 item kept (300 MB)', 'category-details-local-ai-models.png'],
      ['unusedToolchains', 'Unused Node versions', '1 item kept (110 MB)', 'category-details-unused-toolchains.png'],
    ] as const) {
      test(`of ${category}`, async ({ page }) => {
        await detailsAfter(page, SCRIPTS[script], category);
        // What the category left out is on Suggestions, never here.
        await expect(details(page)).not.toContainText(line);
        await expect(details(page).getByRole('checkbox').first()).toBeVisible();

        await looksTheSame(page, file);
      });
    }

    test('of Web-based app caches', async ({ page }) => {
      await detailsAfter(page, SCRIPTS.appCachesBrowsers, 'Web-based app caches');
      await expect(details(page)).toContainText('Redis Insight: GPUCache');
      await expect(details(page).getByRole('checkbox').first()).toBeVisible();

      await looksTheSame(page, 'category-details-app-caches-web-engine.png');
    });

    test('of the Xcode archives, at the High level', async ({ page }) => {
      await detailsAfter(page, SCRIPTS.xcode, 'Xcode archives');
      await expect(details(page).getByRole('checkbox').first()).toBeVisible();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'category-details-xcode-archives.png');
    });

    test("of Ollama's models", async ({ page }) => {
      await detailsAfter(page, SCRIPTS.localAiModelsOllama, 'Ollama models');
      await expect(details(page).getByRole('checkbox').first()).toBeVisible();

      await looksTheSame(page, 'category-details-ollama.png');
    });

    test('Suggestions with the tools section', async ({ page }) => {
      await mockCore(page, SCRIPTS.docker);
      await page.goto('/');
      await scanButton(page).click();
      await scanFinished(page);
      await navSuggestions(page).click();
      const section = page.getByRole('region', { name: 'Your tools' });
      await expect(section).toContainText('OrbStack');
      await expect(section.getByRole('button', { name: 'Details' })).toBeInViewport();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'suggestions-tools.png');
    });

    test('the insight screen, answered', async ({ page }) => {
      await insightAfter(page, SCRIPTS.docker, 'OrbStack');
      await expect(page.getByRole('button', { name: 'Back' })).toBeVisible();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'insight-answered.png');
    });

    test('the insight screen, stopped', async ({ page }) => {
      await insightAfter(page, SCRIPTS.dockerStopped, 'Docker Desktop');
      await expect(page.getByRole('button', { name: 'Back' })).toBeVisible();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'insight-stopped.png');
    });

    test('Suggestions with a category found but left out', async ({ page }) => {
      await mockCore(page, SCRIPTS.devCachesXcodeOpen);
      await page.goto('/');
      await scanButton(page).click();
      await scanFinished(page);
      // The totals have arrived: Gradle's caches are a card.
      await expect(page.locator('[data-card]').filter({ hasText: "Gradle's caches" })).toBeVisible();
      await openSuggestions(page);
      const leftOut = await openSection(page, 'Needs a step');
      await expect(leftOut).toContainText('4.3 GB');
      // The tile is folded: its items list stays hidden until the toggle is opened.
      await expect(leftOut.getByRole('list', { name: 'The items left out' })).toBeHidden();
      await leftOut.scrollIntoViewIfNeeded();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'suggestions-left-out.png');
    });

    test('Suggestions with every section: the summary, the tabs and the first section', async ({ page }) => {
      await suggestionsAfter(page, SCRIPTS.suggestions);
      await expect(summaryCard(page)).toBeInViewport();

      await looksTheSame(page, 'suggestions-top.png');
    });

    test('Suggestions with every section: your data', async ({ page }) => {
      await suggestionsAfter(page, SCRIPTS.suggestions);
      await openSection(page, 'Your data');
      await holders(page).scrollIntoViewIfNeeded();
      await page.mouse.move(0, 0);
      await expect(holders(page)).toContainText('42 GB');

      await looksTheSame(page, 'suggestions-bottom.png');
    });

    test('Suggestions with nothing to suggest', async ({ page }) => {
      await suggestionsAfter(page, SCRIPTS.xcode);
      await expect(page.getByText('Nothing else to do')).toBeVisible();

      await looksTheSame(page, 'suggestions-nothing.png');
    });

    test('Suggestions while Check again asks a tool', async ({ page }) => {
      await suggestionsAfter(page, SCRIPTS.suggestionsAsking);
      await openSection(page, 'Your tools');
      await tools(page).getByRole('button', { name: 'Check again' }).click();
      await expect(tools(page).getByRole('status')).toHaveText('Asking OrbStack…');
      await tools(page).scrollIntoViewIfNeeded();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'suggestions-asking.png');
    });

    test('Suggestions with a held-back item ticked', async ({ page }) => {
      await suggestionsAfter(page, SCRIPTS.suggestions);
      await openSection(page, 'Held back');
      await heldBack(page).getByRole('checkbox', { name: 'Select held-build-cache' }).check();
      await expect(page.getByRole('region', { name: 'Selection' })).toContainText('1 item to review');
      await heldBack(page).scrollIntoViewIfNeeded();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'suggestions-held-ticked.png');
    });

    test('Suggestions with folded lines', async ({ page }) => {
      await suggestionsAfter(page, SCRIPTS.suggestionsFolded);
      const held = await openSection(page, 'Held back');
      await foldToggle(held).scrollIntoViewIfNeeded();
      await page.mouse.move(0, 0);
      await expect(foldToggle(held)).toBeInViewport();

      await looksTheSame(page, 'suggestions-folded.png');
    });

    test('Suggestions with the folded lines unfolded', async ({ page }) => {
      await suggestionsAfter(page, SCRIPTS.suggestionsFolded);
      const held = await openSection(page, 'Held back');
      await unfold(held);
      await held.getByRole('checkbox', { name: 'Select large-120' }).scrollIntoViewIfNeeded();
      await page.mouse.move(0, 0);
      await expect(held.getByRole('checkbox', { name: 'Select large-120' })).toBeInViewport();

      await looksTheSame(page, 'suggestions-unfolded.png');
    });

    test('Suggestions with only small things', async ({ page }) => {
      await suggestionsAfter(page, SCRIPTS.suggestionsSmall);
      const held = await openSection(page, 'Held back');
      await page.mouse.move(0, 0);
      await expect(smallSetting(held)).toBeVisible();

      await looksTheSame(page, 'suggestions-small.png');
    });

    test('Clean up with the suggestions tile', async ({ page }) => {
      await open(page, SCRIPTS.suggestions);
      await scan(page);
      await suggestionsTile(page).scrollIntoViewIfNeeded();
      await expect(suggestionsTile(page)).toBeInViewport();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'scan-suggestions-tile.png');
    });

    test('the Scan screen with categories the scan could not look at', async ({ page }) => {
      await mockCore(page, SCRIPTS.unusedToolchainsNoDocuments);
      await page.goto('/');
      await scanButton(page).click();
      await scanFinished(page);
      const unseen = page.getByRole('region', { name: 'Not looked at' });
      await expect(unseen).toContainText('Your Documents folder was not looked at.');
      await expect(page.locator('[data-card]').filter({ hasText: 'Unused Rust versions' })).toHaveCount(0);
      await unseen.scrollIntoViewIfNeeded();

      await looksTheSame(page, 'scan-not-looked-at.png');
    });

    test('of a downloads category before Downloads is allowed', async ({ page }) => {
      await detailsAfter(page, SCRIPTS.downloadsUnavailable, 'Unfinished downloads');
      await expect(page.getByRole('button', { name: 'Let Fresher look there' })).toBeVisible();

      await looksTheSame(page, 'category-details-downloads-unavailable.png');
    });

    test('of an unused toolchains category before Documents is allowed', async ({ page }) => {
      await detailsAfter(page, SCRIPTS.unusedToolchainsNoDocuments, 'Unused Rust versions');
      await expect(page.getByRole('button', { name: 'Let Fresher look there' })).toBeVisible();

      await looksTheSame(page, 'category-details-unused-toolchains-unavailable.png');
    });

    test('of the caches of removed apps with Keep settings chosen', async ({ page }) => {
      await detailsAfter(page, SCRIPTS.appLeftovers, 'Caches of removed apps');
      await page.getByRole('button', { name: 'Keep settings' }).click();
      await expect(page.getByRole('region', { name: 'Selection' })).toContainText('2 items to review');

      await looksTheSame(page, 'category-details-app-leftovers-chosen.png');
    });
  });

  test.describe('review', () => {
    test('with a selection', async ({ page }) => {
      await open(page, SCRIPTS.demo);
      await scan(page);
      await page.getByRole('checkbox', { name: 'Select Example downloads' }).check();
      await openDetails(page, 'Example caches');
      await page.getByRole('checkbox', { name: 'Select Example: browser-cache' }).check();
      await page.getByRole('region', { name: 'Selection' }).getByRole('button', { name: 'Review' }).click();
      await expect(page.getByRole('heading', { level: 1, name: 'Review' })).toBeFocused();
      await tickAllInReview(page);
      await expect(page.getByRole('list', { name: 'The items of Example downloads' })).toContainText(
        'Example: installer.dmg',
      );

      await looksTheSame(page, 'review-selection.png');
    });

    test('with a Look tile partly checked', async ({ page }) => {
      await open(page, SCRIPTS.appLeftovers);
      await scan(page);
      await page.getByRole('checkbox', { exact: true, name: 'Select Caches of removed apps' }).check();
      await page.getByRole('checkbox', { exact: true, name: 'Select Settings of removed apps' }).check();
      await page.getByRole('region', { name: 'Selection' }).getByRole('button', { name: 'Review' }).click();
      await expect(page.getByRole('heading', { level: 1, name: 'Review' })).toBeFocused();
      await page.getByRole('checkbox', { exact: true, name: 'All Caches of removed apps' }).check();
      const settings = page.getByRole('article', { name: 'Settings of removed apps' });
      await settings
        .getByRole('checkbox', { name: /^Select /u })
        .first()
        .check();
      await expect(settings).toContainText(/^.*1 of \d+ checked/u);
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'review-look.png');
    });

    test('with nothing selected', async ({ page }) => {
      await open(page, SCRIPTS.demo);
      await scan(page);
      await go(page, /^Review/, 'Review');
      await expect(page.getByText('Nothing is selected')).toBeVisible();

      await looksTheSame(page, 'review-empty.png');
    });
  });

  test.describe('cleanup', () => {
    test('the confirmation', async ({ page }) => {
      const dialog = await confirmation(page, SCRIPTS.cleaning);
      await expect(dialog).toHaveAccessibleName('Move 3 items to the Trash?');

      await looksTheSame(page, 'cleanup-confirm.png');
    });

    test('the agreement before the first cleanup', async ({ page }) => {
      const sheet = await agreementSheet(page);
      await expect(sheet.getByRole('button', { name: 'I understand' })).toBeVisible();

      await looksTheSame(page, 'agreement-sheet.png');
    });

    test('the full licence', async ({ page }) => {
      const sheet = await agreementSheet(page);
      await sheet.getByRole('button', { name: 'Read the full licence' }).click();
      await expect(page.getByRole('dialog', { name: 'Licence' })).toBeVisible();

      await looksTheSame(page, 'licence.png');
    });

    test('the confirmation, permanent', async ({ page }) => {
      const dialog = await confirmation(page, SCRIPTS.cleaning);
      await dialog.getByRole('checkbox', { name: /^Delete permanently instead/ }).check();
      await expect(dialog.getByRole('button', { name: 'Delete permanently' })).toBeVisible();

      await looksTheSame(page, 'cleanup-confirm-permanent.png');
    });

    test('the confirmation with a model that goes with more files', async ({ page }) => {
      const dialog = await ollamaConfirmation(page);
      await dialog.getByRole('button', { name: /^and 3 more files that go with it/ }).click();
      await expect(
        dialog.getByRole('list', { name: 'The other files that go with llama3:8b, llama3:latest' }),
      ).toBeVisible();

      await looksTheSame(page, 'cleanup-confirm-together.png');
    });

    test('the confirmation with an item left out', async ({ page }) => {
      const dialog = await confirmation(page, SCRIPTS.cleaningLeftOut);
      const leftOut = dialog.getByRole('region', { name: 'These will not be removed' });
      await leftOut.scrollIntoViewIfNeeded();
      await expect(leftOut).toContainText('Quit Safari and try again.');

      await looksTheSame(page, 'cleanup-confirm-left-out.png');
    });

    test('the confirmation of a High plan, its tick off', async ({ page }) => {
      const dialog = await highConfirmation(page);
      await expect(dialog.getByRole('button', { name: 'Yes, move to the Trash' })).toBeDisabled();

      await looksTheSame(page, 'cleanup-confirm-high.png');
    });

    test('the confirmation of a High plan, ticked', async ({ page }) => {
      const dialog = await highConfirmation(page);
      await dialog.getByRole('checkbox', { name: 'I understand these may be the only copy of my data' }).check();
      await expect(dialog.getByRole('button', { name: 'Yes, move to the Trash' })).toBeEnabled();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'cleanup-confirm-high-ticked.png');
    });

    test('the confirmation that names Medium', async ({ page }) => {
      const dialog = await jetbrainsConfirmation(page);
      await expect(dialog).toContainText('Medium');

      await looksTheSame(page, 'cleanup-confirm-medium.png');
    });

    test('a refused confirmation', async ({ page }) => {
      const dialog = await confirmation(page, {
        ...SCRIPTS.cleaning,
        refusals: { confirmCleanup: PLAN_GONE },
      });
      await dialog.getByRole('button', { name: 'Yes, move to the Trash' }).click();
      await expect(page.getByRole('alert')).toBeVisible();

      await looksTheSame(page, 'cleanup-refused.png');
    });

    test('the progress', async ({ page }) => {
      const dialog = await confirmation(page, SCRIPTS.cleaningHeld);
      await dialog.getByRole('button', { name: 'Yes, move to the Trash' }).click();
      await expect(page.getByText('Moving 2 of 3 to the Trash…')).toBeVisible();

      await looksTheSame(page, 'cleanup-progress.png');
    });

    test('the progress of an item macOS moves whole', async ({ page }) => {
      const dialog = await confirmation(page, SCRIPTS.cleaningMoving);
      await dialog.getByRole('button', { name: 'Yes, move to the Trash' }).click();
      await expect(page.getByText(/^macOS is moving this item, 42 s so far\./)).toBeVisible();

      await looksTheSame(page, 'cleanup-progress-moving.png');
    });

    test('the progress of a long permanent delete', async ({ page }) => {
      await longDelete(page);
      await expect(page.getByText(/^This item so far: 12,400 of 50,000/)).toBeVisible();

      await looksTheSame(page, 'cleanup-progress-deleting.png');
    });

    test('the result of a permanent delete stopped part way', async ({ page }) => {
      await longDelete(page);
      await expect(page.getByText(/^This item so far: 12,400 of 50,000/)).toBeVisible();
      await page.getByRole('button', { name: 'Stop' }).click();
      await expect(page.getByRole('region', { name: 'Partly deleted permanently' })).toBeVisible();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'cleanup-result-partly-deleted.png');
    });

    test('the quit question', async ({ page }) => {
      const dialog = await confirmation(page, SCRIPTS.cleaningHeld);
      await dialog.getByRole('button', { name: 'Yes, move to the Trash' }).click();
      await expect(page.getByText('Moving 2 of 3 to the Trash…')).toBeVisible();
      await requestQuit(page);
      await expect(page.getByRole('button', { name: 'Keep cleaning' })).toBeFocused();

      await looksTheSame(page, 'cleanup-quit.png');
    });

    test('the result of a move to the Trash', async ({ page }) => {
      const dialog = await confirmation(page, SCRIPTS.cleaning);
      await dialog.getByRole('button', { name: 'Yes, move to the Trash' }).click();
      await expect(page.getByRole('region', { name: 'Moved to the Trash' })).toBeVisible();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'cleanup-result.png');
    });

    test('the scan screen with the Trash line', async ({ page }) => {
      await open(page, SCRIPTS.trash);
      await scan(page);
      await expect(page.getByRole('region', { name: 'The Trash' })).toBeVisible();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'scan-trash.png');
    });

    test('the scan screen with two Trash lines', async ({ page }) => {
      await open(page, SCRIPTS.trashTwo);
      await scan(page);
      await expect(page.getByRole('region', { name: 'The Trash' })).toBeVisible();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'scan-trash-two.png');
    });

    test('the help when something was removed that is needed', async ({ page }) => {
      const dialog = await confirmation(page, SCRIPTS.cleaning);
      await dialog.getByRole('button', { name: 'Yes, move to the Trash' }).click();
      await page.getByRole('button', { name: 'Removed something you need?' }).click();
      await expect(page.getByRole('dialog', { name: 'Removed something you need?' })).toBeVisible();

      await looksTheSame(page, 'recovery-help.png');
    });

    test('the result of a stopped cleanup', async ({ page }) => {
      const dialog = await confirmation(page, SCRIPTS.cleaningHeld);
      await dialog.getByRole('button', { name: 'Yes, move to the Trash' }).click();
      await page.getByRole('button', { name: 'Stop' }).click();
      await expect(page.getByText('Stopped. 2 items were not touched.')).toBeVisible();

      await looksTheSame(page, 'cleanup-result-stopped.png');
    });

    test('the largest files after a scan', async ({ page }) => {
      await open(page, SCRIPTS.largest);
      await scan(page);
      await go(page, 'Largest', 'Largest files and folders');
      await expect(page.getByText('ubuntu-24.04.dmg', { exact: true })).toBeVisible();
      await expect(page.getByRole('region', { name: 'Desktop folder' })).toBeVisible();
      await expect(page.getByText('Photos Library.photoslibrary', { exact: true })).toBeVisible();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'largest.png');
    });

    test('the largest folders after a scan', async ({ page }) => {
      await open(page, SCRIPTS.largest);
      await scan(page);
      await go(page, 'Largest', 'Largest files and folders');
      await page.getByRole('tab', { name: 'Browse' }).click();
      await expect(page.getByRole('list', { name: 'Folders and files, largest first' })).toBeVisible();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'largest-folders.png');
    });

    test('the folders left alone after a scan', async ({ page }) => {
      await open(page, SCRIPTS.largest);
      await scan(page);
      await go(page, 'Largest', 'Largest files and folders');
      await page.getByRole('tab', { name: 'Folders' }).click();
      await expect(page.getByRole('list', { name: 'Folders left alone, largest first' })).toBeVisible();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'largest-left-alone.png');
    });

    test('a picked file in the review, on a tile of the High group', async ({ page }) => {
      await open(page, SCRIPTS.largest);
      await scan(page);
      await go(page, 'Largest', 'Largest files and folders');
      await page.getByRole('checkbox', { name: /^Choose ubuntu-24\.04\.dmg/ }).click();
      await expect(page.getByRole('region', { name: 'Selection' })).toContainText('1 item to review');
      await go(page, /^Review/, 'Review');
      await expect(page.getByRole('article', { name: 'Your own files' })).toBeVisible();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'largest-review.png');
    });

    test('the largest files before a scan', async ({ page }) => {
      await open(page, SCRIPTS.demo);
      await go(page, 'Largest', 'Largest files and folders');
      await expect(page.getByText('Scan first to see your largest files and folders.')).toBeVisible();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'largest-no-scan.png');
    });

    test('the cleanups', async ({ page }) => {
      await open(page, SCRIPTS.cleaning);
      await go(page, 'History', 'History');
      await page.getByRole('tab', { name: 'Cleanups' }).click();
      await expect(page.getByText('Waiting in the Trash from cleanups: 4.1 GB')).toBeVisible();

      await looksTheSame(page, 'cleanups.png');
    });

    test('no cleanup yet', async ({ page }) => {
      await open(page, SCRIPTS.cleanupsEmpty);
      await go(page, 'History', 'History');
      await page.getByRole('tab', { name: 'Cleanups' }).click();
      await expect(page.getByText('Nothing cleaned yet')).toBeVisible();

      await looksTheSame(page, 'cleanups-empty.png');
    });

    test('the disk over time', async ({ page }) => {
      await open(page, SCRIPTS.history);
      await go(page, 'History', 'History');
      await expect(page.getByRole('region', { name: 'Compare two scans' })).toContainText('Video Studio');
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'history-disk.png');
    });

    test('the disk over time with one scan', async ({ page }) => {
      await open(page, SCRIPTS.historyOneScan);
      await go(page, 'History', 'History');
      await expect(page.getByText(/^One scan so far\./u)).toBeVisible();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'history-one-scan.png');
    });

    test('a history that cannot be read', async ({ page }) => {
      await open(page, SCRIPTS.historyNewer);
      await go(page, 'History', 'History');
      await expect(page.getByText('The history of your scans cannot be read')).toBeVisible();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'history-problem.png');
    });

    test('the disk over time in a narrow window', async ({ page }) => {
      await page.setViewportSize({ height: 800, width: 900 });
      await open(page, SCRIPTS.history);
      await go(page, 'History', 'History');
      await expect(page.getByRole('region', { name: 'Compare two scans' })).toContainText('Video Studio');
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'history-narrow.png');
    });

    test('one cleanup', async ({ page }) => {
      await open(page, SCRIPTS.cleaning);
      await go(page, 'History', 'History');
      await page.getByRole('tab', { name: 'Cleanups' }).click();
      await page.getByRole('button', { name: /^Cleanup of Jan 2, 2025/ }).click();
      await expect(page.getByRole('heading', { level: 1, name: 'Cleanup of Jan 2, 2025' })).toBeFocused();
      await expect(page.getByRole('list', { name: 'The items of this cleanup' })).toContainText('editor-cache');

      await looksTheSame(page, 'cleanup-detail.png');
    });

    test('a cleanup Fresher quit during', async ({ page }) => {
      await open(page, SCRIPTS.cleaning);
      await go(page, 'History', 'History');
      await page.getByRole('tab', { name: 'Cleanups' }).click();
      await page.getByRole('button', { name: /^Cleanup of Dec 31, 2024/ }).click();
      await expect(page.getByText(/Items marked Unknown may be in the Trash/)).toBeVisible();

      await looksTheSame(page, 'cleanup-detail-interrupted.png');
    });
  });

  test.describe('apps', () => {
    const appsList = (page: Page): Locator => page.getByRole('list', { name: 'Apps, largest first' });

    const openApps = async (page: Page, script: CoreScript): Promise<void> => {
      await open(page, script);
      await scan(page);
      await go(page, 'Apps', 'Apps');
    };

    const openApp = async (page: Page, script: CoreScript, name: string): Promise<void> => {
      await openApps(page, script);
      await appsList(page)
        .getByRole('listitem')
        .filter({ hasText: name })
        .first()
        .getByRole('button', { name: new RegExp(`^${name}`) })
        .click();
      await expect(page.getByRole('heading', { level: 1, name })).toBeFocused();
    };

    // The uninstall dialog of the row whose lines hold `line`, its list read.
    const rowUninstall = async (page: Page, line: string, title: string): Promise<Locator> => {
      await expect(appsList(page)).toContainText('Disk Tool');
      await appsList(page)
        .getByRole('listitem')
        .filter({ hasText: line })
        .getByRole('button', { exact: true, name: 'Uninstall Editor…' })
        .click();
      const dialog = page.getByRole('dialog', { name: title });
      await expect(dialog.getByRole('region', { name: 'In all' })).toBeVisible();

      return dialog;
    };

    test('the list of apps', async ({ page }) => {
      await openApps(page, SCRIPTS.apps);
      await expect(appsList(page)).toContainText('Disk Tool');
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'apps-list.png');
    });

    test('the list of apps with an app installed twice, each offered row with its Uninstall…', async ({ page }) => {
      await openApps(page, SCRIPTS.appsTwins);
      await expect(appsList(page)).toContainText('An older copy of Editor');
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'apps-uninstall-row.png');
    });

    test('the page of an app that is offered', async ({ page }) => {
      await openApp(page, SCRIPTS.apps, 'Video Studio');
      await expect(page.getByRole('region', { name: 'Its files on your disk' })).toBeVisible();
      await page.getByRole('button', { exact: true, name: 'Uninstall…' }).scrollIntoViewIfNeeded();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'app-page-offered.png');
    });

    test('the page of an app that is not offered', async ({ page }) => {
      await openApp(page, SCRIPTS.apps, 'Terminal Pro');
      await expect(page.locator('code')).toBeVisible();
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'app-page-not-offered.png');
    });

    test('the confirmation of an uninstall with everything', async ({ page }) => {
      await openApp(page, SCRIPTS.apps, 'Video Studio');
      await page.getByRole('button', { exact: true, name: 'Uninstall…' }).click();
      const dialog = page.getByRole('dialog', { name: 'Choose what goes, then confirm' });
      await dialog.getByRole('radio', { name: /everything it left/ }).click();
      await expect(dialog.getByRole('list', { name: /^The other files that go with/ })).toContainText(
        'Application Support',
      );
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'apps-confirmation.png');
    });

    test("the uninstall dialog of the copy macOS opens, with everything and the other copy's bundle", async ({
      page,
    }) => {
      await openApps(page, SCRIPTS.appsTwins);
      const dialog = await rowUninstall(page, 'Version 26.3', 'Choose what goes, then confirm');
      await dialog.getByRole('radio', { name: /everything it left/ }).click();
      await expect(dialog.getByRole('list', { name: /^The other files that go with/ })).toContainText(
        '/Users/someone/Applications/Editor.app',
      );
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'uninstall-dialog-everything.png');
    });

    test('the uninstall dialog of the older copy, its one choice', async ({ page }) => {
      await openApps(page, SCRIPTS.appsTwins);
      const dialog = await rowUninstall(page, 'An older copy of Editor', 'Remove this copy');
      await expect(dialog.getByRole('radio')).toHaveCount(0);
      await page.mouse.move(0, 0);

      await looksTheSame(page, 'uninstall-dialog-this-copy.png');
    });
  });

  test.describe('what grew since an earlier scan', () => {
    // Each part alone, so a change elsewhere on the screen moves none of them.
    test('the card and the tile of a category, on Clean up', async ({ page }) => {
      await open(page, SCRIPTS.grown);
      await scan(page);
      await page.mouse.move(0, 0);

      await expectNoCspViolation(page);
      await expect(page.getByRole('region', { name: /^What grew since/u })).toHaveScreenshot('growth-card.png');
      await expect(page.locator('li[data-category="demo.caches"]')).toHaveScreenshot('growth-tile.png');
    });

    test('the row of an app, on Apps', async ({ page }) => {
      await open(page, SCRIPTS.grown);
      await scan(page);
      await go(page, 'Open Apps', 'Apps');
      await page.mouse.move(0, 0);
      const row = page.getByRole('listitem').filter({ hasText: 'Its data grew' });

      await expectNoCspViolation(page);
      await expect(row).toHaveScreenshot('growth-app-row.png');
    });
  });

  test.describe('settings', () => {
    test('the General page', async ({ page }) => {
      await open(page, SCRIPTS.settings);
      await go(page, 'Settings', 'General');
      await expect(page.getByRole('button', { name: 'Reset all settings…' })).toBeVisible();

      await looksTheSame(page, 'settings.png');
    });

    test('the results of the search', async ({ page }) => {
      await open(page, SCRIPTS.settings);
      await go(page, 'Settings', 'General');
      await page.getByRole('searchbox', { name: 'Search settings' }).fill('days');
      await expect(page.getByRole('heading', { level: 1, name: '1 setting matches “days”' })).toBeVisible();

      await looksTheSame(page, 'settings-search.png');
    });

    test('the page of a module, its switch last', async ({ page }) => {
      await open(page, SCRIPTS.settings);
      await go(page, 'Settings', 'General');
      await settingsPage(page, 'Demo module', 'Debug', 'Demo module');
      await expect(page.getByRole('switch', { name: 'Look for Demo module' })).toBeChecked();

      await looksTheSame(page, 'settings-module.png');
    });

    for (const [agreement, file] of [
      ['accepted', 'settings-about.png'],
      ['not-accepted', 'settings-about-not-accepted.png'],
    ] as const) {
      test(`the About group, agreement ${agreement}`, async ({ page }) => {
        await open(page, { ...SCRIPTS.settings, agreement });
        await go(page, 'Settings', 'General');
        await settingsPage(page, 'About', 'About');
        const about = page.getByRole('region', { name: 'About' });
        await expect(about.getByRole('listitem')).toHaveCount(5);
        await about.scrollIntoViewIfNeeded();

        await expectNoCspViolation(page);
        await expect(about).toHaveScreenshot(file);
      });
    }

    test('the Updates page', async ({ page }) => {
      await open(page, SCRIPTS.settings);
      await go(page, 'Settings', 'General');
      await settingsPage(page, 'Updates', 'Updates');
      const updates = page.getByRole('region', { name: 'Updates' });
      await expect(updates.getByText(/^Fresher \d/u)).toBeVisible();

      await expectNoCspViolation(page);
      await looksTheSame(page, 'settings-updates.png');
    });

    test('the days field of Logs and crash reports', async ({ page }) => {
      await logsSettings(page);
      await expect(page.getByText('From 7 to 90 days')).toBeVisible();

      await looksTheSame(page, 'settings-logs.png');
    });

    test('the days field of AI coding assistants', async ({ page }) => {
      await aiAssistantsSettings(page);
      await expect(page.getByText('From 7 to 3,650 days')).toBeVisible();

      await looksTheSame(page, 'settings-ai-assistants.png');
    });

    test('the number field of Temporary files', async ({ page }) => {
      await tempSettings(page);
      await expect(page.getByText('From 7 to 30 days')).toBeVisible();

      await looksTheSame(page, 'settings-temp.png');
    });

    for (const [tab, file] of [
      ['Sections', 'settings-ignored-groups.png'],
      ['Not looked for', 'settings-ignored-modules.png'],
      ['Items', 'settings-ignored-items.png'],
    ] as const) {
      test(`the Ignored section of Settings, ${tab}`, async ({ page }) => {
        const section = await ignoredSection(page, tab);

        await expectNoCspViolation(page);
        await expect(section).toHaveScreenshot(file);
      });
    }

    test('an ignored path longer than its row is cut to fit, its Restore in view', async ({ page }) => {
      const section = await ignoredSection(page, 'Items');
      const restore = section.getByRole('button', { name: `Restore ${IGNORED_LONG_PATH}` });

      await expect(restore).toHaveText('Restore');
      await expect(restore).toBeInViewport({ ratio: 1 });
    });

    test('a settings file only a newer version can change', async ({ page }) => {
      await open(page, SCRIPTS.readOnly);
      await go(page, 'Settings', 'General');
      await expect(page.getByText('Your settings were saved by a newer version of Fresher')).toBeVisible();
      await settingsPage(page, 'Demo module', 'Debug', 'Demo module');
      await expect(page.getByRole('switch', { name: 'Look for Demo module' })).toBeDisabled();

      await looksTheSame(page, 'settings-read-only.png');
    });
  });
});
