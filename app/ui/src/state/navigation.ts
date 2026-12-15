import { createContext, use, useSyncExternalStore } from 'react';

import type { AppId, CategoryId, CleanupId, LargestScreen, ModuleId, SettingKey } from '../ipc/bindings.generated';

// The tabs of History: the disk over time (without a tab, the one History opens on) and the cleanups.
export type HistoryTab = 'cleanups' | 'disk';

// The tabs of Settings' Ignored section.
export type IgnoredTab = 'groups' | 'items' | 'modules';

export type Navigation = {
  readonly getScreen: () => Screen;
  readonly navigate: (screen: Screen) => void;
  readonly subscribe: (listener: () => void) => () => void;
};

// The screen the app shows; no router: the app frame renders the one that is current. `category` is a category's
// details, opened from its card on Scan; Scan's `from` is the category whose details the user comes back from, so the
// focus returns to that card. `cleanups` is History, on a `tab` (the disk over time without one), `cleanup` one of
// them, `largest` the largest files and folders, `suggestions` what Fresher suggests (`fromInsight`: the tool's card
// to return the focus to, `module/identity`), `apps` the installed apps and `app` one of them.
// Settings opens on a page (General without one); `tab` opens its Ignored page on that tab; `focus` is the setting
// whose control takes the focus.
export type Screen =
  | { readonly app: AppId; readonly kind: 'app' }
  | { readonly category: CategoryId; readonly kind: 'category' }
  | { readonly cleanup: CleanupId; readonly kind: 'cleanup' }
  | { readonly focus?: SettingKey; readonly kind: 'settings'; readonly page?: SettingsPage; readonly tab?: IgnoredTab }
  | { readonly from?: CategoryId; readonly kind: 'scan' }
  | { readonly fromInsight?: string; readonly kind: 'suggestions' }
  | { readonly identity: string; readonly kind: 'insight'; readonly module: ModuleId }
  | { readonly kind: 'apps' }
  | { readonly kind: 'cleanups'; readonly tab?: HistoryTab }
  | { readonly kind: 'largest' }
  | { readonly kind: 'review' };

// A page of Settings: one of the core's, or a module's.
export type SettingsPage =
  | { readonly kind: 'about' | 'advanced' | 'general' | 'ignored' | 'permissions' | 'scan' | 'updates' }
  | { readonly kind: 'module'; readonly module: ModuleId };

const START: Screen = { kind: 'scan' };

export const createNavigation = (): Navigation => {
  let screen: Screen = START;
  const listeners = new Set<() => void>();

  const changed = (): void => {
    for (const listener of listeners) {
      listener();
    }
  };

  return {
    getScreen: () => screen,
    navigate: (next): void => {
      screen = next;
      changed();
    },
    subscribe: (listener): (() => void) => {
      listeners.add(listener);

      return (): void => {
        listeners.delete(listener);
      };
    },
  };
};

// An insight a module described in the last scan.
export type InsightRef = { readonly identity: string; readonly module: ModuleId };

// The screen to show: the details of a category no module the core lists has (`categories`, every listed module's,
// `null` while they are not known yet), an insight the last scan did not describe (`insights`) and Largest unless the
// build shows it (`largest`, `null` while it is not known yet) fall back to Scan.
export const screenToShow = (
  screen: Screen,
  categories: null | readonly CategoryId[],
  insights: readonly InsightRef[] = [],
  largest: LargestScreen | null = null,
): Screen => {
  if (screen.kind === 'largest') {
    return largest === 'shown' ? screen : START;
  }

  if (screen.kind === 'category') {
    return categories !== null && !categories.includes(screen.category) ? START : screen;
  }

  if (screen.kind === 'insight') {
    return insights.some(({ identity, module }) => identity === screen.identity && module === screen.module)
      ? screen
      : START;
  }

  return screen;
};

export const NavigationContext = createContext<Navigation | null>(null);

export const useNavigation = (): Navigation => {
  const navigation = use(NavigationContext);

  if (navigation === null) {
    throw new Error('useScreen needs a NavigationContext around it');
  }

  return navigation;
};

// The current screen, among the categories of the modules the core lists and the insights of the last scan; the
// component renders again when it changes.
export const useScreen = (
  categories: null | readonly CategoryId[],
  insights: readonly InsightRef[] = [],
  largest: LargestScreen | null = null,
): Screen => {
  const navigation = useNavigation();

  return screenToShow(useSyncExternalStore(navigation.subscribe, navigation.getScreen), categories, insights, largest);
};

// The tab History shows: the disk over time unless a tab is asked for. History is open only on `cleanups`.
export const useHistoryTab = (): HistoryTab => {
  const navigation = useNavigation();
  const screen = useSyncExternalStore(navigation.subscribe, navigation.getScreen);

  return screen.kind === 'cleanups' ? (screen.tab ?? 'disk') : 'disk';
};
