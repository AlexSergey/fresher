import type { CategoryId, CategoryTotal, DangerLevel, FindingId, Sizes } from '../ipc/bindings.generated';
import type { Picked, Selection } from './selection';

import { BY_HAND } from '../product/danger-zone/zones';
import { isHeld } from './selection';

// What the selection adds up to: what goes (Review), or what is brought to Review (the selection bar). The
// confirmation shows only what the core's cleanup plan says (plan 008).
export type SelectionSummary = {
  readonly count: number;
  // The highest danger level of what is selected; `null` when nothing is.
  readonly highest: DangerLevel | null;
  readonly sizes: Sizes;
  // The categories brought to Review to check (`Selection.toCheck`), and how many of their findings are not ticked
  // yet; none of them counts in `count` or `sizes` until ticked.
  readonly toCheck: { readonly categories: number; readonly unticked: number };
};

// The largest byte count the UI holds exactly (2^53 - 1 bytes, 9 PB): a sum past it stays there, as the core's sums
// stay at their largest size.
export const LARGEST_SIZE = Number.MAX_SAFE_INTEGER;

const DANGER_ORDER: readonly DangerLevel[] = ['safe', 'low', 'medium', 'high'];

const COMPLETENESS_ORDER: readonly Sizes['completeness'][] = ['complete', 'partial', 'unknown'];

const NOTHING: Sizes = { allocated: 0, completeness: 'complete', logical: 0, reclaimable: 0 };

const weakest = (a: Sizes['completeness'], b: Sizes['completeness']): Sizes['completeness'] =>
  COMPLETENESS_ORDER.indexOf(a) >= COMPLETENESS_ORDER.indexOf(b) ? a : b;

const higher = (a: DangerLevel | null, b: DangerLevel): DangerLevel =>
  a !== null && DANGER_ORDER.indexOf(a) >= DANGER_ORDER.indexOf(b) ? a : b;

// The core's rule: the bytes add up and stay at the largest size; the weakest completeness wins.
const add = (a: Sizes, b: Sizes): Sizes => ({
  allocated: Math.min(a.allocated + b.allocated, LARGEST_SIZE),
  completeness: weakest(a.completeness, b.completeness),
  logical: Math.min(a.logical + b.logical, LARGEST_SIZE),
  reclaimable: Math.min(a.reclaimable + b.reclaimable, LARGEST_SIZE),
});

// A category's total without the findings ticked off inside it; its completeness stays the category's.
const without = (total: Sizes, excluded: Sizes): Sizes => ({
  allocated: Math.max(total.allocated - excluded.allocated, 0),
  completeness: total.completeness,
  logical: Math.max(total.logical - excluded.logical, 0),
  reclaimable: Math.max(total.reclaimable - excluded.reclaimable, 0),
});

const sumOf = (picked: Iterable<Picked>): Sizes => [...picked].reduce((sum, one) => add(sum, one.sizes), NOTHING);

// What is to check: each category to check the overview lists, with its total's count minus its findings ticked one
// by one.
const toCheckOf = (selection: Selection, totals: readonly CategoryTotal[]): SelectionSummary['toCheck'] => {
  let toCheck = { categories: 0, unticked: 0 };

  for (const category of selection.toCheck) {
    const total = totals.find((one) => one.category === category);

    if (total !== undefined) {
      const ticked = [...selection.findings.values()].filter(
        (picked) => picked.category === category && !isHeld(picked),
      ).length;
      toCheck = { categories: toCheck.categories + 1, unticked: toCheck.unticked + Math.max(total.count - ticked, 0) };
    }
  }

  return toCheck;
};

const pathOf = ({ subject }: Picked): readonly string[] => (subject.kind === 'path' ? [subject.value] : []);

// The picked item lies inside another picked folder: it goes with that folder, so its bytes are the folder's (the
// core's plan leaves it out the same way).
const insideAnother = (picked: Picked, paths: readonly string[]): boolean =>
  pathOf(picked).some((path) => paths.some((folder) => path.startsWith(`${folder}/`)));

// The selection summed from the overview's totals: a selected category counts its total minus its exclusions, a
// finding its own sizes (none for one inside another picked finding's folder). The highest level of a category is its total's (an exclusion does not lower it: the total
// does not say which finding holds that level). A category the overview no longer lists counts nothing. Only what
// goes is counted: a category to check adds nothing but its findings ticked one by one.
export const summarize = (selection: Selection, totals: readonly CategoryTotal[]): SelectionSummary => {
  let summary: SelectionSummary = {
    count: 0,
    highest: null,
    sizes: NOTHING,
    toCheck: toCheckOf(selection, totals),
  };

  for (const [category, excluded] of selection.categories) {
    const total = totals.find((one) => one.category === category);

    if (total !== undefined) {
      summary = {
        ...summary,
        count: summary.count + Math.max(total.count - excluded.size, 0),
        highest: higher(summary.highest, total.highestDanger),
        sizes: add(summary.sizes, without(total.sizes, sumOf(excluded.values()))),
      };
    }
  }

  const paths = [...selection.findings.values()].flatMap(pathOf);

  for (const picked of selection.findings.values()) {
    summary = {
      ...summary,
      count: summary.count + 1,
      highest: higher(summary.highest, picked.danger),
      sizes: insideAnother(picked, paths) ? summary.sizes : add(summary.sizes, picked.sizes),
    };
  }

  return summary;
};

// A level the overview does not tell counts as "Look before removing".
const byHand = (totals: readonly CategoryTotal[], category: CategoryId): boolean => {
  const level = totals.find((one) => one.category === category)?.highestDanger;

  return level === undefined || BY_HAND.has(level);
};

// What is brought to Review, as the selection bar and the sidebar tell it: a Safe or Low category brought counts whole
// (less what is ticked off in it), a finding brought one by one counts as one, and a "Look before removing" category
// is to check, counting only what of it is ticked. Nothing of it goes until it is ticked in Review (`summarize`). A
// held-back pick counts as one: no category stands for it.
export const summarizeBrought = (selection: Selection, totals: readonly CategoryTotal[]): SelectionSummary => {
  const whole = [...selection.toCheck].filter((category) => !byHand(totals, category));
  const categories = new Map([
    ...selection.categories,
    ...whole.map((category): [CategoryId, ReadonlyMap<FindingId, Picked>] => [category, new Map()]),
  ]);
  const findings = new Map(
    [...selection.findings, ...selection.brought].filter(
      ([, picked]) => isHeld(picked) || !categories.has(picked.category),
    ),
  );

  return summarize(
    {
      brought: new Map(),
      categories,
      findings,
      toCheck: new Set([...selection.toCheck].filter((category) => !whole.includes(category))),
    },
    totals,
  );
};
