import type { Page } from '@playwright/test';

import type {
  AppDetail,
  AppId,
  AppsQuery,
  AppSummary,
  AppsView,
  Event,
  Refusal,
  UnusedFor,
} from '../../src/ipc/bindings.generated';

import { COMMANDS } from '../../src/ipc';
import {
  APP_DETAILS,
  TWIN_CARRIER_DETAIL,
  TWIN_OLDER_DETAIL,
  VIDEO_STUDIO_DENIED_DETAIL,
} from '../../src/test/app-detail';
import { GROWN_APP } from '../../src/test/growth';
import { CLEANUP_HOOKS } from './cleanup-mock';

// The Apps screen's commands of the mocked core: the list under its filter, an app's page and Show in Finder. It states
// only what the core can produce together: the list comes largest first, the filter keeps the apps whose last use is
// known and old enough (counted from the scan's time, never from the clock), and an id of another state is refused.
// `denied` is the world after macOS refused to let Fresher move an app: the page says so. `twins` adds an app installed
// twice: the copy macOS opens and the older copy. `grown` is the world where Video Studio's data grew since an earlier
// scan.

// The scan's time (1 January 2025).
const TAKEN = 1_735_689_600;

const DAY = 86_400;

const DAYS: Readonly<Record<UnusedFor, number>> = { 'a-year': 365, 'six-months': 182, 'three-months': 90 };

const STATE = 1;

// The two copies of one app, listed only in the `twins` world.
const TWIN_DETAILS: readonly AppDetail[] = [TWIN_CARRIER_DETAIL, TWIN_OLDER_DETAIL];

const UNKNOWN_APP = (id: AppId): Refusal => ({
  error: { code: 'unknown-app', id },
  text: { args: {}, key: 'core.error.unknown-app' },
});

const COMMAND_NAMES = [COMMANDS.getApps, COMMANDS.getApp, COMMANDS.revealApp] as const;

type Answer = { readonly answer: unknown } | { readonly refused: Refusal };

// The page's name of the hook the mocked core calls for every command.
export const APPS_HOOK = '__fresherAppsInvoke';

const ANSWER = '__fresherAppsAnswer';

// The apps the mock revealed in Finder, by index, in the page.
export const REVEALED = '__revealedApps';

// The page's name of the function that ends a held measure (`measuring`).
const RELEASE_MEASURE = '__fresherReleaseMeasure';

type Setup = {
  readonly answer: string;
  readonly commands: readonly string[];
  readonly hook: string;
  // The first list is held: it tells `apps-measuring` 0 then 2 of `total`, and answers with `total` of `total` once
  // `releaseMeasure` is called.
  readonly measuring: null | { readonly release: string; readonly send: string; readonly total: number };
  readonly revealed: string;
};

const listOf = (details: readonly AppDetail[], { unused }: AppsQuery): AppsView => {
  const age = unused === null ? 0 : DAYS[unused] * DAY;
  const kept = details
    .map(({ summary }) => summary)
    .filter(({ lastUsed }) => unused === null || (lastUsed !== null && TAKEN - lastUsed >= age));

  const sorted = kept.toSorted((a: AppSummary, b: AppSummary) => b.sizes.allocated - a.sizes.allocated);
  // The copies of one app stay together where the largest stands, the copy macOS opens first (mirrors
  // crates/engine/src/apps/list.rs).
  const group = ({ app, copyOf }: AppSummary): string => {
    const lead = copyOf ?? app;

    return `${String(lead.state)}:${String(lead.index)}`;
  };
  const first = (summary: AppSummary): number => sorted.findIndex((one) => group(one) === group(summary));

  return {
    apps: sorted
      .map((summary, at) => ({ at, summary }))
      .toSorted(
        (a, b) =>
          first(a.summary) - first(b.summary) ||
          Number(a.summary.copyOf !== null) - Number(b.summary.copyOf !== null) ||
          a.at - b.at,
      )
      .map(({ summary }) => summary),
    notice: null,
  };
};

// The summary of `detail` while High is withheld (mirrors crates/engine/src/apps/list.rs): no part of a kind whose
// items are at High, and its size and sentence without their bytes.
const withheldSummary = ({ items, summary }: AppDetail): AppSummary => {
  // The engine asks `kind.danger()`; the mock takes High from the items' danger, the same for today's fixtures.
  const high = new Set(items.filter(({ danger }) => danger === 'high').map(({ kind }) => kind));
  const gone = summary.parts
    .filter(({ kind }) => high.has(kind))
    .reduce(
      (sum, { sizes }) => ({
        allocated: sum.allocated + sizes.allocated,
        logical: sum.logical + sizes.logical,
        reclaimable: sum.reclaimable + sizes.reclaimable,
      }),
      { allocated: 0, logical: 0, reclaimable: 0 },
    );
  const sizes = {
    ...summary.sizes,
    allocated: summary.sizes.allocated - gone.allocated,
    logical: summary.sizes.logical - gone.logical,
    reclaimable: summary.sizes.reclaimable - gone.reclaimable,
  };
  const size = summary.summary.args.size;

  return {
    ...summary,
    parts: summary.parts.filter(({ kind }) => !high.has(kind)),
    sizes,
    summary:
      size?.kind === 'size'
        ? { ...summary.summary, args: { ...summary.summary.args, size: { kind: 'size', value: sizes.allocated } } }
        : summary.summary,
  };
};

// Adds the Apps commands to the mocked core of `core-mock.ts`, which calls the hook for every command.
// `withheld` is the world of a core that withholds High: no page offers Everything or lists an item at High, and no
// row of the list shows a part at High or counts its bytes.
// `measuring` holds the first list as a slow measure of the bundles does, telling how far it got, until
// `releaseMeasure`. `twins` lists the two copies of one app too.
export const mockApps = async (
  page: Page,
  {
    denied = false,
    grown = false,
    measuring = false,
    twins = false,
    withheld = false,
  }: {
    readonly denied?: boolean;
    readonly grown?: boolean;
    readonly measuring?: boolean;
    readonly twins?: boolean;
    readonly withheld?: boolean;
  } = {},
): Promise<void> => {
  const details = [...APP_DETAILS, ...(twins ? TWIN_DETAILS : [])]
    .map((detail) => (denied && detail.summary.app.index === 0 ? VIDEO_STUDIO_DENIED_DETAIL : detail))
    .map((detail) =>
      grown && detail.summary.app.index === GROWN_APP.app.index ? { ...detail, summary: GROWN_APP } : detail,
    )
    .map((detail) =>
      withheld
        ? {
            ...detail,
            choices: detail.choices.filter(({ choice }) => choice !== 'everything'),
            items: detail.items.filter(({ danger }) => danger !== 'high'),
            summary: withheldSummary(detail),
          }
        : detail,
    );

  await page.exposeFunction(ANSWER, (command: string, args: Record<string, unknown>): Answer => {
    if (command === COMMANDS.getApps) {
      return { answer: listOf(details, args.query as AppsQuery) };
    }
    const app = args.app as AppId;
    const detail = app.state === STATE ? details.find(({ summary }) => summary.app.index === app.index) : undefined;

    if (detail === undefined) {
      return { refused: UNKNOWN_APP(app) };
    }

    return { answer: command === COMMANDS.getApp ? detail : null };
  });
  await page.addInitScript(
    (setup: Setup) => {
      const scope = globalThis as unknown as Record<string, unknown>;
      const revealed: number[] = [];

      let held = setup.measuring;

      scope[setup.revealed] = revealed;
      scope[setup.hook] = (command: string, args: Record<string, unknown>): Promise<unknown> | undefined => {
        if (!setup.commands.includes(command)) {
          return undefined;
        }
        const answer = scope[setup.answer] as (command: string, args: Record<string, unknown>) => Promise<Answer>;
        const measured = new Promise<void>((resolve) => {
          if (command !== 'get_apps' || held === null) {
            resolve();

            return;
          }
          const { release, send, total } = held;
          const tell = scope[send] as (events: readonly Event[]) => void;

          held = null;
          tell([
            { done: 0, total, type: 'apps-measuring' },
            { done: 2, total, type: 'apps-measuring' },
          ]);
          scope[release] = (): void => {
            tell([{ done: total, total, type: 'apps-measuring' }]);
            resolve();
          };
        });

        return measured
          .then(() => answer(command, args))
          .then((result) => {
            if ('refused' in result) {
              // eslint-disable-next-line @typescript-eslint/only-throw-error -- the core rejects with a plain object
              throw result.refused;
            }
            if (command === 'reveal_app') {
              revealed.push((args.app as { readonly index: number }).index);
            }

            return result.answer;
          });
      };
    },
    {
      answer: ANSWER,
      commands: COMMAND_NAMES,
      hook: APPS_HOOK,
      measuring: measuring ? { release: RELEASE_MEASURE, send: CLEANUP_HOOKS.send, total: details.length } : null,
      revealed: REVEALED,
    } satisfies Setup,
  );
};

// Ends the measure `measuring` held: it tells every bundle measured, and the list answers.
export const releaseMeasure = async (page: Page): Promise<void> => {
  await page.evaluate((release) => {
    (globalThis as unknown as Record<string, () => void>)[release]?.();
  }, RELEASE_MEASURE);
};
