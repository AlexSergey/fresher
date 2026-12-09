import type { CategoryId, CategoryTotal, DangerLevel, Finding, FindingId, Sizes } from '../../ipc/bindings.generated';
import type { Picked, Selection } from '../../state/selection';

import { ZONE_ORDER } from '../../product/danger-zone/zones';
import { isHeld, NOTHING_SELECTED } from '../../state/selection';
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
  | {
      readonly findings: readonly Finding[];
      // Whether its findings are held back: a held pick and an ordinary pick of one category are two tiles.
      readonly held: boolean;
      readonly kind: 'picked';
      readonly ticked: ReadonlyMap<FindingId, Picked>;
    }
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
  held: boolean,
  findings: readonly Finding[],
  ticked: ReadonlyMap<FindingId, Picked>,
  totals: readonly CategoryTotal[],
): null | ReviewGroup => {
  const own = new Map(findings.filter((finding) => ticked.has(finding.id)).map((finding) => [finding.id, finding]));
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
        rows: { findings: findings.toSorted(largestFirst), held, kind: 'picked', ticked: own },
        sizes,
        unchecked: findings.length - own.size,
        whole: all.sizes,
      };
};

const levelIndex = (level: DangerLevel): number => ZONE_ORDER.indexOf(level);

// What is brought to Review by category, each summed with the store's rule (`summarize`), in the groups' order (Safe,
// Low, Medium, High), the largest whole first within one (ticking a row never moves a tile); every one is shown,
// ticked or not, but a category the overview no longer lists. Held-back picks are always a tile of picked findings,
// apart from their category's own tile and shown whether the overview lists their category or not (it never counts
// them): each is listed at its own level, High, with its own reason, and an ordinary pick of the same category keeps a
// tile of its own at its own level.
export const reviewGroups = (selection: Selection, totals: readonly CategoryTotal[]): readonly ReviewGroup[] => {
  const groups: (null | ReviewGroup)[] = [];

  for (const category of selection.toCheck) {
    const ticked = new Map(
      [...selection.findings].filter(([, finding]) => finding.category === category && !isHeld(finding)),
    );
    groups.push(toCheckGroupOf(category, ticked, totals));
  }

  for (const [category, excluded] of selection.categories) {
    groups.push(categoryGroupOf(category, excluded, totals));
  }

  // Picked findings by category and whether they are held back.
  const picked = new Map<string, { category: CategoryId; findings: Finding[]; held: boolean }>();

  // The findings of a category to check are listed in its own group; a held-back pick never is.
  for (const finding of [...selection.findings.values(), ...selection.brought.values()]) {
    const held = isHeld(finding);
    if (selection.toCheck.has(finding.category) && !held) {
      continue;
    }
    const key = `${held ? 'held' : 'picked'}:${finding.category}`;
    const tile = picked.get(key) ?? { category: finding.category, findings: [], held };
    picked.set(key, { ...tile, findings: [...tile.findings, finding] });
  }

  for (const { category, findings, held } of picked.values()) {
    groups.push(pickedGroupOf(category, held, findings, selection.findings, totals));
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
