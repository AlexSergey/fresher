import type { CategoryId, CategoryTotal, DangerLevel, Finding, FindingId, Sizes } from '../../ipc/bindings.generated';
import type { Picked, Selection } from '../../state/selection';

import { ZONE_ORDER } from '../../product/danger-zone/zones';
import { NOTHING_SELECTED } from '../../state/selection';
import { summarize } from '../../state/selection-summary';

// One category brought to Review as the review screen shows it: what of it goes, how many of its listed items are not
// ticked, and where its rows come from.
export type ReviewGroup = {
  readonly category: CategoryId;
  // How many of its items go.
  readonly count: number;
  readonly highest: DangerLevel;
  // The part of the selection it stands for: the summary sums each danger group's from these with the store's rule.
  readonly part: Selection;
  readonly rows: ReviewRows;
  readonly sizes: Sizes;
  // How many of its listed items do not go: those not ticked yet, or ticked off inside a category ticked whole.
  readonly unchecked: number;
  // All the tile stands for, ticked or not: its category's total, or what was picked.
  readonly whole: Sizes;
};

// One danger group of the summary: what of it goes, and how many of its items do not.
export type ReviewLevel = {
  readonly level: DangerLevel;
  readonly sizes: Sizes;
  readonly unchecked: number;
};

// A category ticked whole lists all its findings (the core pages them), the ones ticked off inside it unticked;
// findings picked one by one are listed as the selection keeps them, the ones ticked in Review ticked. A category to
// check lists all its findings too, only the ones ticked one by one ticked.
type ReviewRows =
  | { readonly excluded: ReadonlyMap<FindingId, Picked>; readonly kind: 'category'; readonly listed: number }
  | { readonly findings: readonly Finding[]; readonly kind: 'picked'; readonly ticked: ReadonlyMap<FindingId, Picked> }
  | { readonly kind: 'to-check'; readonly listed: number; readonly ticked: ReadonlyMap<FindingId, Picked> };

const categoryGroupOf = (
  category: CategoryId,
  excluded: ReadonlyMap<FindingId, Picked>,
  totals: readonly CategoryTotal[],
): null | ReviewGroup => {
  const total = totals.find((one) => one.category === category);

  if (total === undefined) {
    return null;
  }
  const part = { ...NOTHING_SELECTED, categories: new Map([[category, excluded]]) };
  const { count, sizes } = summarize(part, totals);
  const rows = { excluded, kind: 'category', listed: total.count } as const;

  return {
    category,
    count,
    highest: total.highestDanger,
    part,
    rows,
    sizes,
    unchecked: excluded.size,
    whole: total.sizes,
  };
};

const largestFirst = (a: Finding, b: Finding): number => b.sizes.allocated - a.sizes.allocated || a.id - b.id;

// A category to check: what of it is ticked, summed with the store's rule, at its total's level; shown even with
// nothing ticked (it sums to nothing then). A category the overview no longer lists is not shown.
const toCheckGroupOf = (
  category: CategoryId,
  ticked: ReadonlyMap<FindingId, Picked>,
  totals: readonly CategoryTotal[],
): null | ReviewGroup => {
  const total = totals.find((one) => one.category === category);

  if (total === undefined) {
    return null;
  }
  const part = { ...NOTHING_SELECTED, findings: ticked };
  const { count, sizes } = summarize(part, totals);

  return {
    category,
    count,
    highest: total.highestDanger,
    part,
    rows: { kind: 'to-check', listed: total.count, ticked },
    sizes,
    unchecked: Math.max(total.count - ticked.size, 0),
    whole: total.sizes,
  };
};

// Findings picked one by one, shown even with none of them ticked: what of them is ticked goes, summed with the
// store's rule; the tile is at the highest level of all of them.
const pickedGroupOf = (
  category: CategoryId,
  findings: readonly Finding[],
  ticked: ReadonlyMap<FindingId, Picked>,
  totals: readonly CategoryTotal[],
): null | ReviewGroup => {
  const own = new Map([...ticked].filter(([, finding]) => finding.category === category));
  const part = { ...NOTHING_SELECTED, findings: own };
  const { count, sizes } = summarize(part, totals);
  const all = summarize({ ...NOTHING_SELECTED, findings: new Map(findings.map((one) => [one.id, one])) }, totals);

  return all.highest === null
    ? null
    : {
        category,
        count,
        highest: all.highest,
        part,
        rows: { findings: findings.toSorted(largestFirst), kind: 'picked', ticked: own },
        sizes,
        unchecked: findings.length - own.size,
        whole: all.sizes,
      };
};

const levelIndex = (level: DangerLevel): number => ZONE_ORDER.indexOf(level);

// What is brought to Review by category, each summed with the store's rule (`summarize`), in the groups' order (Safe,
// Low, Medium, High), the largest whole first within one (ticking a row never moves a tile); every one is shown,
// ticked or not, but a category the overview no longer lists.
export const reviewGroups = (selection: Selection, totals: readonly CategoryTotal[]): readonly ReviewGroup[] => {
  const groups: (null | ReviewGroup)[] = [];

  for (const category of selection.toCheck) {
    const ticked = new Map([...selection.findings].filter(([, finding]) => finding.category === category));
    groups.push(toCheckGroupOf(category, ticked, totals));
  }

  for (const [category, excluded] of selection.categories) {
    groups.push(categoryGroupOf(category, excluded, totals));
  }

  const picked = new Map<CategoryId, Finding[]>();

  // The findings of a category to check are listed in its own group.
  for (const finding of [...selection.findings.values(), ...selection.brought.values()]) {
    if (selection.toCheck.has(finding.category)) {
      continue;
    }
    picked.set(finding.category, [...(picked.get(finding.category) ?? []), finding]);
  }

  for (const [category, findings] of picked) {
    groups.push(pickedGroupOf(category, findings, selection.findings, totals));
  }

  return groups
    .filter((group) => group !== null)
    .toSorted(
      (a, b) =>
        levelIndex(a.highest) - levelIndex(b.highest) ||
        b.whole.allocated - a.whole.allocated ||
        a.category.localeCompare(b.category),
    );
};

// The parts of some groups as one selection.
const together = (groups: readonly ReviewGroup[]): Selection => ({
  brought: new Map(),
  categories: new Map(groups.flatMap((group) => [...group.part.categories])),
  findings: new Map(groups.flatMap((group) => [...group.part.findings])),
  toCheck: new Set(),
});

// The danger groups present, the safest first: each sums what of its categories goes with the store's rule
// (`summarize`), and counts how many of their listed items do not go.
export const reviewLevels = (
  groups: readonly ReviewGroup[],
  totals: readonly CategoryTotal[],
): readonly ReviewLevel[] =>
  ZONE_ORDER.flatMap((level) => {
    const inLevel = groups.filter((group) => group.highest === level);

    return inLevel.length === 0
      ? []
      : [
          {
            level,
            sizes: summarize(together(inLevel), totals).sizes,
            unchecked: inLevel.reduce((sum, group) => sum + group.unchecked, 0),
          },
        ];
  });
