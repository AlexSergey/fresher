import type { LeftOutCount, SettingValue } from '../../ipc/bindings.generated';

import { useCore } from '../../state/store';

const NONE: readonly string[] = [];

// The ids an ignore list holds; none until the settings are loaded.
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
// Suggestions).
export const useShownLeftOut = (): readonly LeftOutCount[] => {
  const finished = useCore((state) => state.modules);
  const overview = useCore((state) => state.overview);
  const ignored = useCore((state) => state.settings?.values['core.ignore.categories']);
  const hidden = (overview?.hiddenModules ?? []).map(({ module }) => module);

  return shownCounts(finished, hidden, idsOf(ignored));
};
