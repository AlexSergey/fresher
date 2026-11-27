import type { Page } from '@playwright/test';

import type { Access, AccessStatus, Event, OnboardingView } from '../../src/ipc/bindings.generated';

import { COMMANDS } from '../../src/ipc';
import { CLEANUP_HOOKS } from './cleanup-mock';

// The first-run screen's commands of the mocked core. It states only what the core can produce together: the screen is
// due only in a world that never answered it (`due`) and whose Full Disk Access is denied or unknown at start (a
// status that does not name it, or names it not applicable, is not due); Check again
// (`probe_system_access`) answers the access the script states for Full Disk Access (`denied` by default) and, when
// that changes what the core knew, publishes `access-changed` as the core's probe does. The answer, the pane opened,
// the relaunch and any scan asked for are recorded.
export type OnboardingScript = {
  readonly onboarding?: 'answered' | 'due';
  readonly probe?: 'denied' | 'granted';
};

// The page's name of the hook the mocked core calls for every command.
export const ONBOARDING_HOOK = '__fresherOnboardingInvoke';

// The commands recorded, in the page, in order.
const RECORDED = '__fresherOnboardingCalls';

// A command the page sent, with its arguments.
export type Recorded = { readonly args: Readonly<Record<string, unknown>>; readonly command: string };

type Setup = {
  readonly commands: typeof COMMANDS;
  readonly due: boolean;
  readonly hook: string;
  readonly hooks: typeof CLEANUP_HOOKS;
  // Full Disk Access as Check again finds it, and the status the probe answers with it.
  readonly probe: Access;
  readonly probed: AccessStatus;
  readonly recorded: string;
  // Full Disk Access as the core knew it at start; null when the status does not name it.
  readonly start: Access | null;
};

const ALL_FILES = 'all-files';

const allFilesOf = (status: AccessStatus): Access | null =>
  status.capabilities.find(({ capability }) => capability.kind === ALL_FILES)?.access ?? null;

// The status with Full Disk Access in `access`, every other capability as it was.
const withAllFiles = (status: AccessStatus, access: Access): AccessStatus =>
  allFilesOf(status) === null
    ? { capabilities: [...status.capabilities, { access, capability: { kind: ALL_FILES }, note: null }] }
    : {
        capabilities: status.capabilities.map((state) =>
          state.capability.kind === ALL_FILES ? { ...state, access } : state,
        ),
      };

export const mockOnboarding = async (
  page: Page,
  { onboarding = 'answered', probe = 'denied' }: OnboardingScript,
  start: AccessStatus,
): Promise<void> => {
  const known = allFilesOf(start);

  await page.addInitScript(
    (setup: Setup) => {
      const scope = globalThis as unknown as Record<string, unknown>;
      const recorded: { args: Readonly<Record<string, unknown>>; command: string }[] = [];
      const watched: readonly string[] = [
        setup.commands.answerOnboarding,
        setup.commands.openAccessSettings,
        setup.commands.probeSystemAccess,
        setup.commands.relaunch,
        setup.commands.startScan,
      ];
      let current = setup.start;

      scope[setup.recorded] = recorded;
      scope[setup.hook] = (command: string, args: Readonly<Record<string, unknown>>): Promise<unknown> | undefined => {
        if (watched.includes(command)) {
          recorded.push({ args, command });
        }
        if (command === setup.commands.getOnboarding) {
          return Promise.resolve({ due: setup.due } satisfies OnboardingView);
        }
        if (
          command === setup.commands.answerOnboarding ||
          command === setup.commands.openAccessSettings ||
          command === setup.commands.relaunch
        ) {
          return Promise.resolve(null);
        }
        if (command !== setup.commands.probeSystemAccess) {
          return undefined;
        }
        if (setup.probe !== current) {
          current = setup.probe;
          const answer = scope[setup.hooks.answer] as ((command: string, value: unknown) => void) | undefined;
          const send = scope[setup.hooks.send] as ((events: readonly Event[]) => void) | undefined;

          answer?.(setup.commands.getAccessStatus, setup.probed);
          answer?.(setup.commands.refreshAccess, setup.probed);
          send?.([{ status: setup.probed, type: 'access-changed' }]);
        }

        return Promise.resolve(setup.probed);
      };
    },
    {
      commands: COMMANDS,
      due: onboarding === 'due' && (known === 'denied' || known === 'unknown'),
      hook: ONBOARDING_HOOK,
      hooks: CLEANUP_HOOKS,
      probe,
      probed: withAllFiles(start, probe),
      recorded: RECORDED,
      start: known,
    } satisfies Setup,
  );
};

// The commands the page sent that the first-run screen may send, and `start_scan`, in order.
export const onboardingCalls = (page: Page): Promise<readonly Recorded[]> =>
  page.evaluate((name) => (globalThis as unknown as Record<string, Recorded[]>)[name] ?? [], RECORDED);
