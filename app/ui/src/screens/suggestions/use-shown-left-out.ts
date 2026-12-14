import { useEffect } from 'react';

import type { LeftOutCount, SettingValue } from '../../ipc/bindings.generated';

import { requestSettings } from '../../state/connect';
import { useCore, useCoreStore } from '../../state/store';

const NONE: readonly string[] = [];

// The ids an ignore list holds.
const idsOf = (value: SettingValue | undefined): readonly string[] => (value?.kind === 'ids' ? value.value : NONE);

// The left-out counts of the last scan the user sees: a hidden module's and an ignored category's, kept from the scan's
// events, leave with their findings.
const shownCounts = (
  finished: readonly { readonly leftOut: readonly LeftOutCount[]; readonly module: string }[],
  hidden: readonly string[],
  ignored: readonly string[],
): readonly LeftOutCount[] =>
  finished
    .filter(({ module }) => !hidden.includes(module))
    .flatMap(({ leftOut }) => leftOut)
    .filter((count) => !ignored.includes(count.category));

// The left-out counts of the last scan, without the hidden modules' and the ignored categories' (as the core counts
// Suggestions). The overview says how many categories are ignored but not which: when there are some, the settings are
// asked for, and the counts are `null` until they answer, so no line the core leaves out shows for a moment.
export const useShownLeftOut = (): null | readonly LeftOutCount[] => {
  const store = useCoreStore();
  const finished = useCore((state) => state.modules);
  const overview = useCore((state) => state.overview);
  const settings = useCore((state) => state.settings);
  const unknown = settings === null && (overview?.ignored.categories ?? 0) > 0;
  const hidden = (overview?.hiddenModules ?? []).map(({ module }) => module);

  useEffect(() => {
    if (unknown) {
      requestSettings(store);
    }
  }, [store, unknown]);

  return unknown ? null : shownCounts(finished, hidden, idsOf(settings?.values['core.ignore.categories']));
};
