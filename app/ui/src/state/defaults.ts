import type { CategoryTotal, DangerLevel } from '../ipc/bindings.generated';

import { isHeld, NOTHING_SELECTED, type Selection } from './selection';

// What is selected before the user picks anything: nothing. Recorded here so a later "select all Safe" never reaches
// above Safe (docs/rules.md, rule 2; the idea "cleanup preview and safe removal").
export const PRESELECTED: Selection = NOTHING_SELECTED;

export type SelectedByLevel =
  | { readonly kind: 'refused'; readonly level: DangerLevel }
  | { readonly kind: 'selected'; readonly selection: Selection };

// Adds to the selection every category whose highest level is `level`, so none of their findings is above it. Only
// `safe` may be selected this way: any other level is refused, and the user picks those one by one (a "Look before
// removing" category ticked on Scan is only brought to Review, `Selection.toCheck`).
export const selectByLevel = (
  selection: Selection,
  totals: readonly CategoryTotal[],
  level: DangerLevel,
): SelectedByLevel => {
  if (level !== 'safe') {
    return { kind: 'refused', level };
  }

  const categories = new Map(selection.categories);

  for (const total of totals) {
    if (total.highestDanger === 'safe' && !categories.has(total.category)) {
      categories.set(total.category, new Map());
    }
  }

  // A held-back pick stays: no category stands for it.
  const outside = (findings: Selection['findings']): Selection['findings'] =>
    new Map([...findings].filter(([, picked]) => isHeld(picked) || !categories.has(picked.category)));

  return {
    kind: 'selected',
    selection: { ...selection, brought: outside(selection.brought), categories, findings: outside(selection.findings) },
  };
};
