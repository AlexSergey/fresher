import { expect, type Page, test } from '@playwright/test';

import { GROWTH_OF_A_FOLDER } from '../src/test/growth';
import { type CoreScript, mockCore, SCRIPTS } from './core-mock';
import { scanButton, scanFinished } from './support/cards';
import { expectNoCspViolation, failOnCspViolation } from './support/csp';
import { motionOff } from './support/motion';
import { settingsPage } from './support/settings';

// The modal dialog and the sidebar in the real engines: what a unit test's DOM cannot do (the inert page, the focus
// trap, the scroll of a short window).

const openStory = async (page: Page, id: string): Promise<void> => {
  await page.goto(`/gallery.html#/${id}`);
  await expect(page.locator(`[data-story="${id}"]`)).toBeVisible();
};

test.beforeEach(async ({ page }) => {
  await motionOff(page);
  await failOnCspViolation(page);
});

test.afterEach(async ({ page }) => {
  await expectNoCspViolation(page);
});

// What a category's tile measures in its column: the text under its name, and where its size row is.
type TileBox = {
  readonly column: { readonly left: number; readonly top: number; readonly width: number };
  // How many pixels of the text are hidden, below or beside it.
  readonly hidden: number;
  readonly line: string;
  readonly sizeBottom: number;
  // How far the last button of the tile's foot passes its edge.
  readonly spill: number;
  readonly width: number;
};

// Old projects of which one category grew: its tile has a line more than the one beside it.
const { scanned: PROJECTS } = SCRIPTS.staleProjects;
const GROWN_PROJECTS: CoreScript = {
  ...SCRIPTS.staleProjects,
  scanned: {
    ...PROJECTS,
    growth: {
      ...GROWTH_OF_A_FOLDER,
      categories: [{ by: 1_200_000_000, category: 'stale-projects.build-output', cleaned: 0 }],
    },
  },
};

// The tiles of old projects, which have the longest text of any module's category, in a window 900 px wide.
const tilesOfProjects = async (page: Page): Promise<readonly TileBox[]> => {
  await mockCore(page, GROWN_PROJECTS);
  await page.setViewportSize({ height: 600, width: 900 });
  await page.goto('/');
  await scanButton(page).click();
  await scanFinished(page);
  const cards = page.locator('li[data-category] [data-card]');

  await expect(cards).toHaveCount(PROJECTS.totals.length);

  return cards.evaluateAll((tiles) =>
    tiles.map((tile) => {
      const own = tile.getBoundingClientRect();
      const line = tile.querySelector<HTMLElement>('h3 + [title]');
      const size = tile.querySelector('[data-numeric][data-size]');

      const column = tile.closest('li')?.getBoundingClientRect();

      if (column === undefined || line === null || size === null) {
        throw new Error('a tile has no column, no text or no size');
      }

      return {
        column: { left: column.left, top: column.top, width: column.width },
        hidden: Math.max(line.scrollHeight - line.clientHeight, line.scrollWidth - line.clientWidth),
        line: line.title,
        sizeBottom: size.getBoundingClientRect().bottom,
        spill:
          Math.max(...[...tile.querySelectorAll('button')].map((node) => node.getBoundingClientRect().right)) -
          own.right,
        width: own.width,
      };
    }),
  );
};

const NAV_ITEMS = ['Clean up', 'Suggestions', 'Largest', 'Apps', 'Review', 'History', 'Settings'] as const;

test.describe('negative cases', () => {
  test("at the window's minimum, 900 × 600, no sidebar item is hidden", async ({ page }) => {
    await mockCore(page, SCRIPTS.demo);
    await page.setViewportSize({ height: 600, width: 900 });
    await page.goto('/');
    const sidebar = page.getByRole('navigation', { name: 'Screens' });

    for (const name of NAV_ITEMS) {
      await expect(sidebar.getByRole('button', { name: new RegExp(`^${name}`, 'u') })).toBeInViewport({ ratio: 1 });
    }
  });

  test("at 900 px no category's tile is wider than its column and no text of it is cut", async ({ page }) => {
    const tiles = await tilesOfProjects(page);

    expect(tiles.map(({ line }) => line)).toContain('Build files of Rust projects you have not touched');
    for (const { column, hidden, line, spill, width } of tiles) {
      expect(Math.abs(width - column.width), line).toBeLessThan(0.5);
      expect(spill, line).toBeLessThan(0.5);
      expect(hidden, line).toBe(0);
    }
  });

  test('the page behind is inert while the dialog is open', async ({ page }) => {
    await openStory(page, 'Dialog/short-body');
    const behind = page.getByRole('button', { includeHidden: true, name: 'Open the Trash' });

    for (let press = 0; press < 6; press += 1) {
      await page.keyboard.press('Tab');
      await expect(behind).not.toBeFocused();
    }

    expect(await behind.evaluate((element) => element.matches(':focus'))).toBe(false);
  });
});

test.describe('positive cases', () => {
  test('at 900 px two tiles side by side keep their sizes in line, whatever lines they have', async ({ page }) => {
    const tiles = await tilesOfProjects(page);
    const pairs = tiles.flatMap((tile) =>
      tiles
        .filter(({ column }) => column.top === tile.column.top && column.left > tile.column.left)
        .map((beside) => [tile, beside] as const),
    );

    expect(pairs.length).toBeGreaterThan(0);
    for (const [left, right] of pairs) {
      expect(Math.abs(left.sizeBottom - right.sizeBottom), `${left.line} / ${right.line}`).toBeLessThan(0.5);
    }
  });

  // A long plan (a virtual list), a mid-size one (30 items listed as they are) and one of several categories (with
  // the High tick): whatever the plan, the method and the buttons stay in view and one region scrolls.
  for (const [story, ticks] of [
    ['long-list', 1],
    ['mid-list', 1],
    ['several-categories', 2],
  ] as const) {
    test(`the plan ${story} at 900 × 600 keeps the method and the buttons in view and scrolls one region`, async ({
      page,
    }) => {
      await page.setViewportSize({ height: 600, width: 900 });
      await openStory(page, `ConfirmDialog/${story}`);
      const dialog = page.getByRole('dialog');

      await expect(dialog.getByRole('checkbox', { name: /Delete permanently/u })).toBeInViewport({ ratio: 1 });
      await expect(dialog.getByRole('button', { name: 'Yes, move to the Trash' })).toBeInViewport({ ratio: 1 });

      // Every tick, the High one of a High plan with it.
      await expect(dialog.getByRole('checkbox')).toHaveCount(ticks);

      for (const tick of await dialog.getByRole('checkbox').all()) {
        await expect(tick).toBeInViewport({ ratio: 1 });
      }

      const scrolling = await dialog.evaluate(
        (element) =>
          [element, ...element.querySelectorAll('*')].filter((node) => {
            const { overflowY } = getComputedStyle(node);

            return (overflowY === 'auto' || overflowY === 'scroll') && node.scrollHeight > node.clientHeight;
          }).length,
      );

      expect(scrolling).toBe(1);
    });
  }

  test('the keyboard moves through the dialog from its first control', async ({ page }) => {
    await openStory(page, 'Dialog/short-body');
    const dialog = page.getByRole('dialog', { name: 'Move 3 items to the Trash?' });

    await expect(dialog.getByRole('button', { name: 'Close' })).toBeFocused();
    await page.keyboard.press('Tab');
    await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();
    await page.keyboard.press('Tab');
    await expect(dialog.getByRole('button', { name: 'Move to Trash' })).toBeFocused();
  });

  for (const [name, script] of [
    ['General', SCRIPTS.settings],
    ['Scan', SCRIPTS.suggestionsFolded],
  ] as const) {
    test(`at the smallest window no control on ${name} squeezes its setting's text or passes its row`, async ({
      page,
    }) => {
      await mockCore(page, script);
      await page.setViewportSize({ height: 600, width: 900 });
      await page.goto('/');
      await page.getByRole('button', { exact: true, name: 'Settings' }).click();
      await settingsPage(page, name, name);
      const rows = page.locator('[data-setting]');
      await expect(rows.first()).toBeVisible();

      const boxes = await rows.evaluateAll((all) =>
        all.map((row) => ({
          setting: row.getAttribute('data-setting') ?? '',
          spill: row.scrollWidth - row.clientWidth,
          text: row.querySelector('p')?.getBoundingClientRect().width ?? 0,
        })),
      );

      for (const { setting, spill, text } of boxes) {
        expect.soft(text, `the text of ${setting}`).toBeGreaterThanOrEqual(200);
        expect.soft(spill, `the row of ${setting}`).toBeLessThanOrEqual(0);
      }
    });
  }

  test('in a short frame the sidebar scrolls and Settings can be reached and opened by keyboard', async ({ page }) => {
    await mockCore(page, SCRIPTS.demo);
    await page.setViewportSize({ height: 420, width: 900 });
    await page.goto('/');
    const sidebar = page.getByRole('navigation', { name: 'Screens' });
    const settings = sidebar.getByRole('button', { name: 'Settings' });

    await sidebar.getByRole('button', { exact: true, name: 'Clean up' }).focus();
    for (let press = 0; press < NAV_ITEMS.length - 1; press += 1) {
      await page.keyboard.press('Tab');
    }

    await expect(settings).toBeFocused();
    await expect(settings).toBeInViewport({ ratio: 1 });

    await page.keyboard.press('Enter');

    await expect(page.getByRole('heading', { level: 1, name: 'General' })).toBeVisible();
  });
});
