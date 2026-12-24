import { expect, type Locator, type Page, test } from '@playwright/test';

import { BEFORE_A_SCAN } from '../src/test/diagnostics';
import { TEMP_DICTIONARY } from '../src/test/temp-scan';
import { mockCore, SCRIPTS } from './core-mock';
import { scanButton, scanFinished, tickAllInReview } from './support/cards';
import { expectNoCspViolation, failOnCspViolation } from './support/csp';
import { diagnosticsWith } from './support/diagnostics';
import { ASKING, firstRunHeading, notYetNote, ON, openFirstRun, toWaiting, WAITING } from './support/first-run';
import { nextFrames } from './support/frames';
import { motionOff } from './support/motion';
import { onboardingCalls } from './support/onboarding-mock';
import { settingsPage } from './support/settings';
import {
  cannotRemove,
  foldToggle,
  heldBack,
  heldLine,
  openSection,
  openSuggestions,
  SECTION_TABS,
  sectionTab,
  stepTile,
  summaryCard,
  tools,
} from './support/suggestions';

/* eslint-disable playwright/no-conditional-in-test, playwright/no-conditional-expect -- the sweep walks whatever focus stops each story holds */

// The keyboard alone over every story of the gallery and the screens: each focus stop is reached by Tab and shows a
// visible focus ring, a control answers its key, a dialog keeps the focus and gives it back, and a screen change never
// drops the focus on the page.

type Stop = { readonly index: number; readonly role: string };

// The temp module's reason for what changed lately, as its locale file has it.
const RECENT = TEMP_DICTIONARY['temp.left-out.recent'] ?? '';

// The mark of a story's focus stops, numbered in document order.
const STOP = 'data-keyboard-stop';

// Roles whose keyboard activation is a click: Enter for a button or a link, Space for the others.
const ACTIVATED_BY: Readonly<Record<string, 'Enter' | 'Space'>> = {
  button: 'Enter',
  checkbox: 'Space',
  link: 'Enter',
  radio: 'Space',
  switch: 'Space',
};

const openStory = async (page: Page, id: string): Promise<Locator> => {
  const [component = '', state = ''] = id.split('/');
  await page.goto('about:blank');
  await page.goto(`/gallery.html#/${encodeURIComponent(component)}/${encodeURIComponent(state)}`);
  const story = page.locator(`[data-story="${id}"]`);
  await expect(story).toBeVisible();
  await nextFrames(page);

  return story;
};

// Marks every element the Tab key can reach in the story (inside its open modal dialog, when it has one: the rest of
// the page is inert), and returns them in document order.
const markStops = (page: Page, id: string): Promise<readonly Stop[]> =>
  page.evaluate(
    ({ id: storyId, mark }) => {
      const story = document.querySelector(`[data-story="${storyId}"]`);
      const scope = story?.querySelector('dialog[open]') ?? story;
      const candidates = scope?.querySelectorAll<HTMLElement>(
        'a[href], button, input, select, textarea, summary, [tabindex]',
      );

      return [...(candidates ?? [])]
        .filter(
          (element) =>
            element.tabIndex >= 0 &&
            !element.matches(':disabled') &&
            element.closest('[inert]') === null &&
            element.checkVisibility({ visibilityProperty: true }),
        )
        .map((element, index) => {
          element.setAttribute(mark, String(index));
          const role = element.getAttribute('role') ?? '';
          const native =
            element instanceof HTMLButtonElement || element.tagName === 'SUMMARY'
              ? 'button'
              : element instanceof HTMLAnchorElement
                ? 'link'
                : element instanceof HTMLInputElement
                  ? element.type
                  : element.tagName.toLowerCase();

          return { index, role: role === '' ? native : role };
        });
    },
    { id, mark: STOP },
  );

// The focus stop that has the focus, `null` when the focus is not on one of the story's stops.
const focusedStop = (page: Page): Promise<null | number> =>
  page.evaluate((mark) => {
    const index = document.activeElement?.getAttribute(mark);

    return index === undefined || index === null ? null : Number(index);
  }, STOP);

// The focused stop and a margin around it, for its picture: the ring is drawn on or around it.
const aroundFocus = async (stop: Locator): Promise<{ height: number; width: number; x: number; y: number }> => {
  const box = await stop.evaluate((element) => {
    // A visually hidden input draws its look on its label.
    const shown = element.getBoundingClientRect().width < 8 ? (element.parentElement ?? element) : element;
    const { height, width, x, y } = shown.getBoundingClientRect();

    return { height, width, x, y };
  });
  const margin = 12;

  return {
    height: box.height + margin * 2,
    width: box.width + margin * 2,
    x: Math.max(box.x - margin, 0),
    y: Math.max(box.y - margin, 0),
  };
};

// Whether the focus shows: the stop and its surroundings look different focused than blurred. A story that forces
// its focused look (`data-focus`) shows it either way.
const ringShows = async (page: Page, stop: Locator): Promise<boolean> => {
  if ((await stop.evaluate((element) => element.closest('[data-focus]'))) !== null) {
    return true;
  }
  const clip = await aroundFocus(stop);
  const focused = await page.screenshot({ clip });
  await stop.evaluate((element) => {
    element.blur();
  });
  const blurred = await page.screenshot({ clip });
  await stop.evaluate((element) => {
    element.focus();
  });

  return !focused.equals(blurred);
};

// Presses the stop's key and counts the clicks it gets; the click does nothing else, so the story stays as it is.
const answersItsKey = async (page: Page, stop: Locator, key: 'Enter' | 'Space'): Promise<boolean> => {
  await stop.evaluate((element) => {
    const swallow = (event: Event): void => {
      if (event.target instanceof Node && element.contains(event.target)) {
        element.dataset.keyboardClicks = String(Number(element.dataset.keyboardClicks ?? '0') + 1);
        event.preventDefault();
        event.stopPropagation();
      }
    };

    window.addEventListener('click', swallow, { capture: true, once: true });
  });
  await page.keyboard.press(key);

  return (await stop.getAttribute('data-keyboard-clicks')) === '1';
};

const heading = (page: Page, name: string): Locator => page.getByRole('heading', { level: 1, name });

// Scans the Apps world and opens the Apps screen.
const openApps = async (page: Page): Promise<void> => {
  await mockCore(page, SCRIPTS.apps);
  await page.goto('/');
  await scanButton(page).click();
  await scanFinished(page);
  await page.getByRole('navigation').getByRole('button', { name: 'Apps' }).click();
  await expect(page.getByRole('list', { name: 'Apps, largest first' })).toBeVisible();
};

// Whether the focus is on an element of the page, not dropped on its body.
const focusKept = (page: Page): Promise<boolean> =>
  page.evaluate(() => document.activeElement !== null && document.activeElement !== document.body);

test.beforeEach(async ({ page }) => {
  await motionOff(page);
  await failOnCspViolation(page);
});

test.afterEach(async ({ page }) => {
  await expectNoCspViolation(page);
});

test.describe('negative cases', () => {
  test('Enter on the first-run heading presses no button', async ({ page }) => {
    await openFirstRun(page);

    await page.keyboard.press('Enter');

    await expect(firstRunHeading(page, ASKING)).toBeFocused();
    expect(await onboardingCalls(page)).toStrictEqual([]);
  });

  test('the focus never leaves an open dialog for the page behind', async ({ page }) => {
    await openStory(page, 'Dialog/from-a-button');
    await page.getByRole('button', { name: 'Review…' }).focus();
    await page.keyboard.press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Move 3 items to the Trash?' });
    await expect(dialog.getByRole('button', { name: 'Close' })).toBeFocused();

    for (let press = 0; press < 8; press += 1) {
      await page.keyboard.press('Tab');
      expect(
        await page.evaluate(() => {
          const active = document.activeElement;

          return active === null || active === document.body || active.closest('dialog') !== null;
        }),
      ).toBe(true);
    }
  });

  // The script answers the Largest screen's list. The tiles come with the overview asked for after the scan's end, so
  // the walk waits for them: Back to Scan then always finds the tile it came from.
  test('a screen change never drops the focus', async ({ page }) => {
    await mockCore(page, SCRIPTS.largest);
    await page.goto('/');
    await expect(heading(page, 'Clean up')).toBeVisible();

    const scan = scanButton(page);
    await scan.focus();
    await page.keyboard.press('Enter');
    await expect(page.getByRole('heading', { level: 3, name: 'Example caches' })).toBeVisible();
    expect(await focusKept(page)).toBe(true);

    const caches = page.locator('[data-category="demo.caches"]').getByRole('button', { name: 'Details' });
    await expect(caches).toBeVisible();
    await caches.focus();
    await page.keyboard.press('Enter');
    await expect(heading(page, 'Example caches')).toBeFocused();
    await page.getByRole('button', { name: 'Back to Clean up' }).focus();
    await page.keyboard.press('Enter');
    await expect(caches).toBeFocused();

    for (const [nav, name] of [
      ['Largest', 'Largest files and folders'],
      [/^Review/, 'Review'],
      ['History', 'History'],
      ['Settings', 'General'],
      ['Clean up', 'Clean up'],
    ] as const) {
      await page.getByRole('navigation', { name: 'Screens' }).getByRole('button', { name: nav }).focus();
      await page.keyboard.press('Enter');
      await expect(heading(page, name)).toBeFocused();
    }
  });

  test('stopping a scan by keyboard does not drop the focus', async ({ page }) => {
    await mockCore(page, SCRIPTS.live);
    await page.goto('/');
    await scanButton(page).focus();
    await page.keyboard.press('Enter');
    const stop = page.getByRole('button', { name: 'Stop' });
    await expect(stop).toBeVisible();
    expect(await focusKept(page)).toBe(true);

    await stop.focus();
    await page.keyboard.press('Enter');

    await expect(page.getByText('The scan was stopped', { exact: true })).toBeVisible();
    expect(await focusKept(page)).toBe(true);
  });
});

test.describe('positive cases', () => {
  test("Tab walks the first-run screen's buttons in order, and Enter presses the focused one", async ({ page }) => {
    await openFirstRun(page);

    for (const name of ['Open System Settings', 'Skip for now']) {
      await page.keyboard.press('Tab');
      await expect(page.getByRole('button', { name })).toBeFocused();
    }
    await page.keyboard.press('Shift+Tab');
    await page.keyboard.press('Enter');
    await expect(firstRunHeading(page, WAITING)).toBeVisible();

    await firstRunHeading(page, WAITING).focus();
    for (const name of ['Check again', 'Open System Settings', 'Skip for now']) {
      await page.keyboard.press('Tab');
      await expect(page.getByRole('button', { name })).toBeFocused();
    }
  });

  test('Check again keeps the focus into Not yet', async ({ page }) => {
    await openFirstRun(page);
    await toWaiting(page);
    const checkAgain = page.getByRole('button', { name: 'Check again' });
    await checkAgain.focus();

    await page.keyboard.press('Enter');

    await expect(notYetNote(page)).toBeVisible();
    await expect(checkAgain).toBeFocused();
  });

  test('Check again that finds the permission on gives the focus to the heading of On', async ({ page }) => {
    await openFirstRun(page, SCRIPTS.firstRunGranted);
    await toWaiting(page);
    await page.getByRole('button', { name: 'Check again' }).focus();

    await page.keyboard.press('Enter');

    await expect(firstRunHeading(page, ON)).toBeFocused();
  });

  test('the heading a screen change focuses shows no ring, the control focused next does', async ({ page }) => {
    await mockCore(page, SCRIPTS.cleaning);
    await page.goto('/');
    await expect(heading(page, 'Clean up')).toBeVisible();
    const ringOf = (target: Locator): Promise<[boolean, string]> =>
      target.evaluate((element) => [element.matches(':focus-visible'), getComputedStyle(element).boxShadow]);

    await page.getByRole('navigation', { name: 'Screens' }).getByRole('button', { name: 'History' }).focus();
    await page.keyboard.press('Enter');
    const cleanups = heading(page, 'History');
    await expect(cleanups).toBeFocused();

    expect(await ringOf(cleanups)).toEqual([true, 'none']);
    await page.keyboard.press('Tab');
    const next = page.locator(':focus');
    const [visible, shadow] = await ringOf(next);
    expect(visible).toBe(true);
    expect(shadow).not.toBe('none');
  });

  test("Tab reaches a held-back line's toggle, named by its sentence, and Enter unfolds its items", async ({
    page,
  }) => {
    await mockCore(page, SCRIPTS.suggestions);
    await page.goto('/');
    await scanButton(page).click();
    await scanFinished(page);
    await openSuggestions(page);
    await openSection(page, 'Held back');
    // What a category held back by time is a line of Held back for now on Suggestions, never in its card or details.
    const toggle = heldLine(page, `4,712 items left out (790 MB): ${RECENT}`);
    const items = heldBack(page).getByRole('list', { name: 'The items left out' });
    await expect(toggle).toHaveAttribute('aria-expanded', 'false');
    await expect(items).toBeHidden();

    // From Scan again, Tab walks the screen's controls down to the line.
    await page.getByRole('button', { exact: true, name: 'Scan again' }).focus();
    for (let stop = 0; stop < 80 && !(await toggle.evaluate((element) => element === document.activeElement)); stop++) {
      await page.keyboard.press('Tab');
    }
    await expect(toggle).toBeFocused();
    await page.keyboard.press('Enter');

    await expect(toggle).toHaveAttribute('aria-expanded', 'true');
    await expect(items).toContainText('item-1');
    await page.keyboard.press('Space');
    await expect(items).toBeHidden();
  });

  test('Tab walks Suggestions: the legend, the tabs, then the open section, and the arrows open the next one', async ({
    page,
  }) => {
    await mockCore(page, SCRIPTS.suggestions);
    await page.goto('/');
    await scanButton(page).click();
    await scanFinished(page);
    await openSuggestions(page);
    const stopsOf: Readonly<Record<(typeof SECTION_TABS)[number], readonly Locator[]>> = {
      'Held back': [
        heldBack(page).getByRole('checkbox', { name: 'Select held-build-cache' }),
        heldLine(page, `4,712 items left out (790 MB): ${RECENT}`),
      ],
      'Needs a step': [stepTile(page, 'Quit Slack to free 620 MB').getByRole('button', { name: '1 item' })],
      'Only you': [cannotRemove(page).getByRole('button', { name: /^Needs an administrator/u })],
      'Your data': [],
      'Your tools': [
        tools(page).getByRole('button', { name: 'Check again' }),
        tools(page).getByRole('button', { name: 'Details' }),
      ],
    };

    // From Scan again: each row of the legend, then the open tab alone.
    await page.getByRole('button', { exact: true, name: 'Scan again' }).focus();
    const legend = summaryCard(page).getByRole('button');
    await expect(legend).toHaveCount(SECTION_TABS.length);
    for (const row of await legend.all()) {
      await page.keyboard.press('Tab');
      await expect(row).toBeFocused();
    }
    await page.keyboard.press('Tab');

    for (const [at, tab] of SECTION_TABS.entries()) {
      if (at > 0) {
        await page.keyboard.press('ArrowRight');
      }
      await expect(sectionTab(page, tab)).toBeFocused();
      await expect(sectionTab(page, tab)).toHaveAttribute('aria-selected', 'true');
      const stops = stopsOf[tab];
      for (const [index, stop] of stops.entries()) {
        await stop.evaluate((element, order) => {
          element.setAttribute('data-order', String(order));
        }, index);
      }

      // From the tab to the end of its section, every stop is reached once, in order.
      const reached: string[] = [];
      for (let press = 0; press < 20 && reached.length < stops.length; press++) {
        await page.keyboard.press('Tab');
        const order = await page.evaluate(() => document.activeElement?.getAttribute('data-order') ?? null);
        if (order !== null) {
          reached.push(order);
        }
      }
      expect(reached, tab).toStrictEqual(stops.map((_, index) => String(index)));
      await sectionTab(page, tab).focus();
    }

    await page.keyboard.press('Home');
    await expect(sectionTab(page, 'Needs a step')).toBeFocused();
    await page.keyboard.press('End');
    await expect(sectionTab(page, 'Your data')).toBeFocused();
  });

  test('Enter on a legend row opens its tab, and the folded lines unfold, tick and fold by the keys', async ({
    page,
  }) => {
    await mockCore(page, SCRIPTS.suggestionsFolded);
    await page.goto('/');
    await scanButton(page).click();
    await scanFinished(page);
    await openSuggestions(page);
    const toggle = foldToggle(heldBack(page));
    const folded = heldBack(page).getByRole('checkbox', { name: 'Select large-120' });
    const tabTo = async (target: Locator, key: string): Promise<void> => {
      for (let press = 0; press < 30; press++) {
        if (await target.evaluate((element) => element === document.activeElement)) {
          return;
        }
        await page.keyboard.press(key);
      }
      await expect(target).toBeFocused();
    };

    await summaryCard(page)
      .getByRole('button', { name: /^Held back/u })
      .focus();
    await page.keyboard.press('Enter');
    await expect(sectionTab(page, 'Held back')).toBeFocused();
    await expect(toggle).toHaveAttribute('aria-expanded', 'false');

    await tabTo(toggle, 'Tab');
    await page.keyboard.press('Enter');
    await expect(toggle).toHaveAttribute('aria-expanded', 'true');
    await expect(toggle).toBeFocused();

    await tabTo(folded, 'Tab');
    await page.keyboard.press('Space');
    await expect(folded).toBeChecked();
    await tabTo(toggle, 'Shift+Tab');
    await page.keyboard.press('Enter');

    // Nothing is left to fold: the toggle goes, and the focus stays on the last row.
    await expect(toggle).toHaveCount(0);
    await expect(folded).toBeChecked();
    await expect(folded).toBeFocused();
  });

  test("Tab reaches each row menu of Largest's Folders in order", async ({ page }) => {
    await mockCore(page, SCRIPTS.largest);
    await page.goto('/');
    await scanButton(page).click();
    await scanFinished(page);
    await page.getByRole('navigation').getByRole('button', { name: 'Largest' }).click();
    await page.getByRole('tab', { name: 'Folders' }).click();
    const list = page.getByRole('list', { name: 'Folders left alone, largest first' });
    await expect(list).toBeVisible();
    const reveals = list.getByRole('button', { name: /^Options for / });
    const names = await reveals.evaluateAll((buttons) => buttons.map((button) => button.getAttribute('aria-label')));
    expect(names).toStrictEqual([
      'Options for Archive',
      'Options for old-app',
      'Options for Renders',
      'Options for datasets',
      'Options for old-export',
    ]);

    // From the tab, Tab walks down to the first row's button; then each Tab is the next row's.
    await page.getByRole('tab', { name: 'Folders' }).focus();
    const first = reveals.first();
    for (let stop = 0; stop < 20 && !(await first.evaluate((element) => element === document.activeElement)); stop++) {
      await page.keyboard.press('Tab');
    }
    await expect(first).toBeFocused();
    for (const name of names.slice(1)) {
      await page.keyboard.press('Tab');
      await expect(list.getByRole('button', { name: name ?? '' })).toBeFocused();
    }
    await expect(page.getByRole('list', { name: 'Folders and files, largest first' })).toHaveCount(0);
  });

  test('a dialog opened by keyboard gives the focus back to its opener', async ({ page }) => {
    await openStory(page, 'Dialog/from-a-button');
    const opener = page.getByRole('button', { name: 'Review…' });
    await opener.focus();

    await page.keyboard.press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Move 3 items to the Trash?' });
    await expect(dialog.getByRole('button', { name: 'Close' })).toBeFocused();
    await page.keyboard.press('Tab');
    await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();
    await page.keyboard.press('Escape');

    await expect(dialog).toHaveCount(0);
    await expect(opener).toBeFocused();
  });

  test('the confirmation opened by keyboard starts on Cancel and gives the focus back', async ({ page }) => {
    await mockCore(page, SCRIPTS.cleaning);
    await page.goto('/');
    await scanButton(page).click();
    await page.getByRole('checkbox', { name: 'Select Example caches' }).check();
    await page
      .getByRole('navigation')
      .getByRole('button', { name: /^Review/ })
      .click();
    await tickAllInReview(page);
    const remove = page.getByRole('button', { exact: true, name: 'Move to the Trash' });
    await remove.focus();

    await page.keyboard.press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Move 2 items to the Trash?' });
    await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();
    await page.keyboard.press('Enter');

    await expect(dialog).toHaveCount(0);
    await expect(remove).toBeFocused();
  });

  test('Tab reaches Open Apps on the card of what grew, its only stop, and Enter opens Apps', async ({ page }) => {
    await mockCore(page, SCRIPTS.grown);
    await page.goto('/');
    await scanButton(page).click();
    await scanFinished(page);
    const card = page.getByRole('region', { name: /^What grew since/u });
    const toApps = card.getByRole('button', { name: 'Open Apps' });
    await expect(card.getByRole('button')).toHaveCount(1);
    await expect(card.locator('[tabindex]')).toHaveCount(0);

    for (let stop = 0; stop < 40 && !(await toApps.evaluate((element) => element === document.activeElement)); stop++) {
      await page.keyboard.press('Tab');
    }
    await expect(toApps).toBeFocused();
    await page.keyboard.press('Enter');

    await expect(heading(page, 'Apps')).toBeFocused();
  });

  test('Down and Up move the focus in the sidebar and in the sections of Settings, and Enter opens', async ({
    page,
  }) => {
    await mockCore(page, SCRIPTS.settings);
    await page.goto('/');
    const item = (name: string): Locator => page.getByRole('navigation').getByRole('button', { exact: true, name });

    await item('Clean up').focus();
    await page.keyboard.press('ArrowDown');
    await expect(item('Suggestions')).toBeFocused();
    await expect(item('Clean up')).toHaveAttribute('aria-current', 'page');
    await page.keyboard.press('Enter');
    await expect(heading(page, 'Suggestions')).toBeFocused();

    await item('Settings').focus();
    await page.keyboard.press('Enter');
    await expect(heading(page, 'General')).toBeFocused();
    await item('General').focus();
    await page.keyboard.press('ArrowDown');
    await expect(item('Scan')).toBeFocused();
    await page.keyboard.press('ArrowUp');
    await expect(item('General')).toBeFocused();
  });

  test('the arrows move the tabs after a click, as after Tab', async ({ page }) => {
    await mockCore(page, SCRIPTS.history);
    await page.goto('/');
    await page.getByRole('navigation').getByRole('button', { name: 'History' }).click();
    const disk = page.getByRole('tab', { name: 'Disk over time' });
    const cleanups = page.getByRole('tab', { name: 'Cleanups' });

    await cleanups.click();
    await expect(cleanups).toBeFocused();
    await page.keyboard.press('ArrowLeft');
    await expect(disk).toBeFocused();
    await expect(disk).toHaveAttribute('aria-selected', 'true');
    await disk.click();
    await page.keyboard.press('ArrowRight');
    await expect(cleanups).toHaveAttribute('aria-selected', 'true');
  });

  test("History's tabs are one tab stop the arrows move, and Tab goes on to From and To", async ({ page }) => {
    await mockCore(page, SCRIPTS.history);
    await page.goto('/');
    await page.getByRole('navigation').getByRole('button', { name: 'History' }).focus();
    await page.keyboard.press('Enter');
    await expect(heading(page, 'History')).toBeFocused();
    const disk = page.getByRole('tab', { name: 'Disk over time' });
    const cleanups = page.getByRole('tab', { name: 'Cleanups' });
    const from = page.getByRole('combobox', { name: 'From' });
    await expect(from).toBeVisible();
    await expect(cleanups).toHaveAttribute('tabindex', '-1');

    await disk.focus();
    await page.keyboard.press('ArrowRight');
    await expect(cleanups).toBeFocused();
    await expect(cleanups).toHaveAttribute('aria-selected', 'true');
    await expect(page.getByText('Waiting in the Trash from cleanups: 4.1 GB')).toBeVisible();
    await page.keyboard.press('ArrowLeft');
    await expect(disk).toBeFocused();
    await expect(disk).toHaveAttribute('aria-selected', 'true');

    for (let stop = 0; stop < 40 && !(await from.evaluate((element) => element === document.activeElement)); stop++) {
      await page.keyboard.press('Tab');
    }
    await expect(from).toBeFocused();
    await page.keyboard.press('Tab');
    await expect(page.getByRole('combobox', { name: 'To' })).toBeFocused();
  });

  test('Tab from the disk card reaches the comparison without stopping on a finding', async ({ page }) => {
    await mockCore(page, SCRIPTS.history);
    await page.goto('/');
    await page.getByRole('navigation').getByRole('button', { name: 'History' }).focus();
    await page.keyboard.press('Enter');
    await expect(heading(page, 'History')).toBeFocused();
    const section = page.getByRole('region', { name: 'Look at what keeps growing' });
    await expect(section.getByRole('article')).toHaveCount(3);
    const from = page.getByRole('combobox', { name: 'From' });
    await expect(from).toBeVisible();

    await page.getByRole('tab', { name: 'Disk over time' }).focus();
    for (let stop = 0; stop < 40 && !(await from.evaluate((element) => element === document.activeElement)); stop++) {
      await page.keyboard.press('Tab');
      expect(await section.evaluate((element) => element.contains(document.activeElement))).toBe(false);
    }

    await expect(from).toBeFocused();
  });

  test("Tab reaches a row's Uninstall… after its open action, and Cancel gives the focus back to it", async ({
    page,
  }) => {
    await openApps(page);
    const row = page
      .getByRole('list', { name: 'Apps, largest first' })
      .getByRole('listitem')
      .filter({ hasText: 'Video Studio' });
    const uninstall = row.getByRole('button', { exact: true, name: 'Uninstall Video Studio…' });
    await row.getByRole('button', { name: /^Video Studio/ }).focus();

    await page.keyboard.press('Tab');
    await expect(uninstall).toBeFocused();
    await page.keyboard.press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Choose what goes, then confirm' });
    await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();
    await expect(dialog.getByRole('region', { name: 'In all' })).toBeVisible();
    await page.keyboard.press('Enter');

    await expect(dialog).toHaveCount(0);
    await expect(uninstall).toBeFocused();
  });

  test("the uninstall dialog's choice is reached and switched by keys, and Escape cancels it", async ({ page }) => {
    await openApps(page);
    const uninstall = page.getByRole('button', { exact: true, name: 'Uninstall Video Studio…' });
    await uninstall.focus();
    await page.keyboard.press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Choose what goes, then confirm' });
    const keep = dialog.getByRole('radio', { name: /keep its settings and data/ });
    const everything = dialog.getByRole('radio', { name: /everything it left/ });
    await expect(dialog.getByRole('region', { name: 'In all' })).toBeVisible();

    // From Cancel, the focus walks back to the chosen segment: the choice is one tab stop.
    for (let stop = 0; stop < 20 && !(await keep.evaluate((element) => element === document.activeElement)); stop++) {
      await page.keyboard.press('Shift+Tab');
    }
    await expect(keep).toBeFocused();
    await expect(everything).toHaveAttribute('tabindex', '-1');
    await page.keyboard.press('ArrowRight');

    await expect(everything).toBeFocused();
    await expect(everything).toBeChecked();
    await expect(dialog.getByRole('checkbox', { name: /only copy of my data/ })).toBeVisible();
    await page.keyboard.press('ArrowLeft');
    await expect(keep).toBeChecked();
    await expect(dialog.getByRole('region', { name: 'In all' })).toBeVisible();
    await page.keyboard.press('Escape');

    await expect(dialog).toHaveCount(0);
    await expect(uninstall).toBeFocused();
  });

  test("the page's Uninstall… opens the dialog by keyboard and Cancel gives the focus back to it", async ({ page }) => {
    await openApps(page);
    await page.getByRole('button', { name: /^Video Studio/ }).click();
    await expect(heading(page, 'Video Studio')).toBeFocused();
    const uninstall = page.getByRole('button', { exact: true, name: 'Uninstall…' });
    await uninstall.focus();

    await page.keyboard.press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Choose what goes, then confirm' });
    await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();
    await page.keyboard.press('Enter');

    await expect(dialog).toHaveCount(0);
    await expect(uninstall).toBeFocused();
  });

  test("Space on a Review tile's focused row unticks it, and its pill follows", async ({ page }) => {
    await mockCore(page, SCRIPTS.cleaning);
    await page.goto('/');
    await scanButton(page).click();
    await page.getByRole('checkbox', { name: 'Select Example caches' }).check();
    await page
      .getByRole('navigation')
      .getByRole('button', { name: /^Review/ })
      .click();
    await tickAllInReview(page);
    const caches = page.getByRole('article', { name: 'Example caches' });
    await expect(caches).toContainText('2 of 2 checked');

    await caches.getByRole('listitem').first().focus();
    await page.keyboard.press('Space');

    await expect(caches).toContainText('1 of 2 checked');
    await expect(caches.getByRole('checkbox', { name: 'All Example caches' })).toBeChecked({ indeterminate: true });
  });

  test('a hint shows on keyboard focus: an icon button and a number', async ({ page }) => {
    await mockCore(page, SCRIPTS.cleaning);
    await page.goto('/');
    await scanButton(page).click();
    await page.getByRole('checkbox', { name: 'Select Example caches' }).check();

    await page.getByRole('button', { name: 'Options for Example caches' }).first().focus();
    await expect(page.getByRole('tooltip')).toHaveText('Options for Example caches');

    await page.getByRole('region', { name: 'Selection' }).locator('[data-numeric]').focus();
    await expect(page.getByRole('tooltip')).toHaveText('The space on the disk that everything to review takes.');

    await page.getByRole('checkbox', { name: 'Select all' }).first().focus();
    await expect(page.getByRole('tooltip')).toHaveText(
      'Ticks every category in this group. Nothing is removed until you confirm it in Review.',
    );
  });

  test('a hint shows on keyboard focus: a filter of Largest', async ({ page }) => {
    await mockCore(page, SCRIPTS.largest);
    await page.goto('/');
    await scanButton(page).click();
    await page.getByRole('navigation').getByRole('button', { name: 'Largest' }).click();
    await page.getByRole('combobox', { name: 'Kind' }).focus();
    await expect(page.getByRole('tooltip')).toHaveText('Lists only items of one kind, such as videos or archives.');
  });

  test('a hint shows on keyboard focus: the filter of Apps', async ({ page }) => {
    await mockCore(page, SCRIPTS.apps);
    await page.goto('/');
    await scanButton(page).click();
    await page.getByRole('navigation').getByRole('button', { name: 'Apps' }).click();
    await page.getByRole('radio', { checked: true }).focus();
    await expect(page.getByRole('tooltip')).toHaveText('Lists only apps you have not opened for at least this long.');
  });

  test('the Ignored tabs are one tab stop, the arrow keys move between them and Space turns a switch', async ({
    page,
  }) => {
    await mockCore(page, SCRIPTS.ignoring);
    await page.goto('/');
    await page.getByRole('navigation').getByRole('button', { name: 'Settings' }).focus();
    await page.keyboard.press('Enter');
    await expect(heading(page, 'General')).toBeFocused();
    await settingsPage(page, 'Ignored', 'Ignored');
    const groups = page.getByRole('tab', { name: /^Sections/ });
    const modules = page.getByRole('tab', { name: /^Not looked for/ });
    await groups.focus();

    await page.keyboard.press('ArrowRight');
    await expect(modules).toBeFocused();
    await expect(modules).toHaveAttribute('aria-selected', 'true');
    await page.keyboard.press('ArrowLeft');
    await expect(groups).toBeFocused();
    await expect(groups).toHaveAttribute('aria-selected', 'true');
    await expect(modules).toHaveAttribute('tabindex', '-1');

    const ignoreGroup = page.getByRole('switch', { name: 'Ignore Debug' });
    await ignoreGroup.focus();
    await page.keyboard.press('Space');
    await expect(ignoreGroup).toBeChecked();
    await expect(page.getByRole('tab', { name: 'Sections · 1' })).toBeVisible();
    await page.keyboard.press('Space');
    await expect(ignoreGroup).not.toBeChecked();
  });

  test('the tree of Settings: a group opens with Enter and a module opens its page', async ({ page }) => {
    await mockCore(page, SCRIPTS.settings);
    await page.goto('/');
    await page.getByRole('navigation').getByRole('button', { name: 'Settings' }).focus();
    await page.keyboard.press('Enter');
    await expect(heading(page, 'General')).toBeFocused();
    const tree = page.getByRole('navigation', { name: 'Settings sections' });
    const group = tree.getByRole('button', { name: 'Debug' });
    await expect(group).toHaveAttribute('aria-expanded', 'false');

    await group.focus();
    await page.keyboard.press('Enter');

    await expect(group).toHaveAttribute('aria-expanded', 'true');
    await page.keyboard.press('Tab');
    await expect(tree.getByRole('button', { name: 'Demo module' })).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(heading(page, 'Demo module')).toBeVisible();
    await expect(tree.getByRole('button', { name: 'Demo module' })).toHaveAttribute('aria-current', 'page');
    await settingsPage(page, 'Demo module');
  });

  test('the Advanced page: Space turns the log switch, Enter opens the report, Esc closes it and gives the focus back', async ({
    page,
  }) => {
    await mockCore(
      page,
      diagnosticsWith({ getDiagnostics: BEFORE_A_SCAN, getPreviousExit: { kind: 'clean' }, recordSessionLog: null }),
    );
    await page.goto('/');
    await page.getByRole('navigation').getByRole('button', { name: 'Settings' }).focus();
    await page.keyboard.press('Enter');
    await expect(heading(page, 'General')).toBeFocused();
    await settingsPage(page, 'Advanced', 'Advanced');
    const record = page.getByRole('switch', { name: 'Record a log file for this session' });
    await record.focus();

    await page.keyboard.press('Space');
    await expect(record).toBeChecked();
    const open = page.getByRole('button', { name: 'Save a report…' });
    await open.focus();
    await page.keyboard.press('Enter');

    const dialog = page.getByRole('dialog', { name: 'Your report' });
    await expect(dialog.getByRole('button', { name: 'Close' })).toBeFocused();
    await page.keyboard.press('Tab');
    await expect(dialog.getByRole('switch', { name: 'Include paths in your home folder' })).toBeFocused();
    await page.keyboard.press('Space');
    await expect(dialog.getByRole('switch', { name: 'Include paths in your home folder' })).toBeChecked();
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(open).toBeFocused();
  });

  test('the notice after an unexpected exit is reached by Tab and its buttons answer Enter', async ({ page }) => {
    await mockCore(page, diagnosticsWith({}));
    await page.goto('/');
    const save = page.getByRole('button', { name: 'Save a report…' });
    await expect(save).toBeVisible();

    await save.focus();
    await page.keyboard.press('Enter');
    await expect(page.getByRole('dialog', { name: 'Your report' })).toBeVisible();
    await page.keyboard.press('Escape');
    await page.getByRole('button', { name: 'Dismiss' }).focus();
    await page.keyboard.press('Enter');

    await expect(page.getByText('Fresher quit unexpectedly last time.')).toHaveCount(0);
  });

  test('the search of Settings: Enter opens the first hit with its setting focused, Esc clears', async ({ page }) => {
    await mockCore(page, SCRIPTS.settings);
    await page.goto('/');
    await page.getByRole('navigation').getByRole('button', { name: 'Settings' }).focus();
    await page.keyboard.press('Enter');
    await expect(heading(page, 'General')).toBeFocused();
    const field = page.getByRole('searchbox', { name: 'Search settings' });

    await field.focus();
    await page.keyboard.type('days');
    await expect(heading(page, '1 setting matches “days”')).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(field).toHaveValue('');
    await expect(field).toBeFocused();
    await page.keyboard.type('days');
    await page.keyboard.press('Enter');

    await expect(heading(page, 'Scan')).toBeVisible();
    await expect(page.getByRole('slider', { name: 'Stale after, days' })).toBeFocused();
  });

  // The stories are shared among this many tests, which run in parallel.
  const PARTS = 8;

  for (let part = 0; part < PARTS; part += 1) {
    test(`every story, part ${String(part + 1)}: Tab reaches each focus stop, its ring shows and a control answers its key`, async ({
      browserName,
      page,
    }) => {
      test.setTimeout(240_000);
      await page.goto('/gallery.html');
      const all = await page.evaluate(() => (window as { __stories__?: readonly string[] }).__stories__ ?? []);
      // Each part takes whole components, so each component's focused look is photographed once: at the first focus
      // stop of its stories.
      const components = [...new Set(all.map((id) => id.split('/')[0] ?? ''))];
      const mine = new Set(components.filter((_, index) => index % PARTS === part));
      const photographed = new Set<string>();

      expect(all.length).toBeGreaterThan(0);

      for (const id of all.filter((story) => mine.has(story.split('/')[0] ?? ''))) {
        await test.step(id, async () => {
          await openStory(page, id);
          // Checked before the pictures: a screenshot adds a style of its own.
          await expectNoCspViolation(page);
          const stops = await markStops(page, id);
          const reached: number[] = [];
          const noRing: number[] = [];
          const noAnswer: number[] = [];
          // Stops gone from the page after their visit: the focus could not come back to them.
          const lost: number[] = [];
          const [component = ''] = id.split('/');
          const refocus = async (index: number): Promise<void> => {
            const back = await page.evaluate(
              ({ at, mark }) => {
                const element = document.querySelector<HTMLElement>(`[${mark}="${at}"]`);
                element?.focus();

                return element !== null;
              },
              { at: String(index), mark: STOP },
            );
            if (!back) {
              lost.push(index);
            }
          };

          const visit = async (index: number): Promise<void> => {
            reached.push(index);
            const stop = page.locator(`[${STOP}="${String(index)}"]`);

            if (!(await ringShows(page, stop))) {
              noRing.push(index);
            }
            if (browserName === 'webkit' && !photographed.has(component)) {
              photographed.add(component);
              await expect.soft(page).toHaveScreenshot([component, 'focus.png'], { clip: await aroundFocus(stop) });
            }
            const key = ACTIVATED_BY[stops[index]?.role ?? ''];
            if (key !== undefined && !(await answersItsKey(page, stop, key))) {
              noAnswer.push(index);
            }
            await refocus(index);
          };

          // Forwards from where the story puts the focus (a dialog focuses a control when it opens), then backwards
          // from the first stop reached: a modal dialog does not loop the focus.
          const initial = await focusedStop(page);
          if (initial !== null) {
            await visit(initial);
          }
          for (const key of ['Tab', 'Shift+Tab']) {
            const first = reached[0];
            if (key === 'Shift+Tab' && first !== undefined) {
              await refocus(first);
            }
            for (let press = 0; press <= stops.length; press += 1) {
              await page.keyboard.press(key);
              const current = await focusedStop(page);
              if (current === null || reached.includes(current)) {
                break;
              }
              await visit(current);
            }
          }

          const unreached = stops
            .filter(({ index }) => !reached.includes(index))
            .map(({ index, role }) => `${String(index)}: ${role}`);
          expect
            .soft({ lost, noAnswer, noRing, unreached }, id)
            .toStrictEqual({ lost: [], noAnswer: [], noRing: [], unreached: [] });
        });
      }
      // A new document: the last story's pictures added styles the policy check after each test would count.
      await page.goto('about:blank');
    });
  }
});
