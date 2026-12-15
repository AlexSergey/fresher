import type { CategoryId, CleanupSelection, Finding, FindingId } from '../ipc/bindings.generated';

// A finding the user picked or ticked, as the core sent it: the summary counts it and the review screen lists it with
// no request. Only the findings the user picked or ticked one by one are kept, never a page of them.
export type Picked = Finding;

// What the user brought to Review, and what of it is ticked to go. A category from Scan or a module choice is only
// brought (`toCheck`); a finding the user ticked one by one on a category's details or on Largest comes ticked
// (`findings`), and unticked in Review it stays listed (`brought`). A whole category goes only when ticked in Review
// (`categories`).
// A category ticked whole stands for all its findings minus the ones ticked off inside it (its map of exclusions), so
// ticking a category of 100,000 findings loads none of them. A finding of a category ticked whole is never in
// `findings` or `brought` as well, and a finding is never in both `findings` and `brought`.
// A held-back finding (`hold`) is never part of its category: no category stands for it, ticked whole, to check or
// chosen, so only its own box and `clear` add it or take it away, and it goes only when it is in `findings`.
export type Selection = {
  // Findings picked one by one and unticked in Review: listed there, none goes until ticked again.
  readonly brought: ReadonlyMap<FindingId, Picked>;
  // Categories the user ticked whole in Review.
  readonly categories: ReadonlyMap<CategoryId, ReadonlyMap<FindingId, Picked>>;
  // Findings ticked one by one (on a category's details, on Largest or in Review): they go.
  readonly findings: ReadonlyMap<FindingId, Picked>;
  // The categories brought to Review: none of their findings goes unless it is in `findings` (ticked one by one) or
  // the category is in `categories` (the user ticked all of it in Review). A category here is never in `categories` as
  // well.
  readonly toCheck: ReadonlySet<CategoryId>;
};

export type SelectionAction =
  // A module's choice: its categories (`categories`, those of `within` that hold a finding) are brought to Review, and
  // nothing of the module's other categories (`within`) stays brought or ticked; nothing outside `within` changes.
  | {
      readonly categories: readonly CategoryId[];
      readonly type: 'choose';
      readonly within: readonly CategoryId[];
    }
  // Review's all-checkbox of a category: the user ticks all of it (`tick-all`), or unticks all of it (`untick-all`).
  // Only Review's all-checkbox may send `tick-all`, and only Review's rows `tick-finding`; a row's box on a category's
  // details or on Largest (`toggle-finding`) ticks that one item, and nothing else is ever ticked for the user.
  | { readonly category: CategoryId; readonly type: 'tick-all' }
  | { readonly category: CategoryId; readonly type: 'toggle-category' }
  | { readonly category: CategoryId; readonly type: 'untick-all' }
  | { readonly finding: Finding; readonly type: 'tick-finding' }
  | { readonly finding: Finding; readonly type: 'toggle-finding' }
  | { readonly type: 'clear' };

export const NOTHING_SELECTED: Selection = {
  brought: new Map(),
  categories: new Map(),
  findings: new Map(),
  toCheck: new Set(),
};

// Nothing is brought to Review, and nothing ticked there.
export const isNothingSelected = (selection: Selection): boolean =>
  selection.brought.size === 0 &&
  selection.categories.size === 0 &&
  selection.findings.size === 0 &&
  selection.toCheck.size === 0;

const without = <T>(set: ReadonlySet<T>, value: T): ReadonlySet<T> => new Set([...set].filter((one) => one !== value));

// Held back for now: the core offers it only when it is picked by id, at High, and in none of its category's sums.
export const isHeld = (finding: Finding): boolean => finding.hold !== undefined;

// The picks that are not of `category`; a held-back pick never is.
const outside = (findings: ReadonlyMap<FindingId, Picked>, category: CategoryId): ReadonlyMap<FindingId, Picked> =>
  new Map([...findings].filter(([, picked]) => picked.category !== category || isHeld(picked)));

const withOne = (map: ReadonlyMap<FindingId, Picked>, finding: Finding): ReadonlyMap<FindingId, Picked> =>
  new Map([...map, [finding.id, finding]]);

const withoutOne = (map: ReadonlyMap<FindingId, Picked>, id: FindingId): ReadonlyMap<FindingId, Picked> =>
  new Map([...map].filter(([one]) => one !== id));

// A copy of `map` with `key` removed when it is there, added with `value` when it is not.
const toggled = <K, V>(map: ReadonlyMap<K, V>, key: K, value: V): ReadonlyMap<K, V> => {
  const next = new Map(map);

  if (!next.delete(key)) {
    next.set(key, value);
  }

  return next;
};

// Inside a category ticked whole, a finding is ticked off (or back on) in the category's exclusions; `null` when its
// category is not ticked whole.
const toggleExcluded = (selection: Selection, finding: Finding): null | Selection => {
  const excluded = selection.categories.get(finding.category);

  if (excluded === undefined || isHeld(finding)) {
    return null;
  }
  const categories = new Map(selection.categories);
  categories.set(finding.category, toggled(excluded, finding.id, finding));

  return { ...selection, categories };
};

// A row's box on a category's details or on Largest: a finding brought to Review leaves it (ticked there or not); any
// other comes to Review ticked, since the user picked that very item.
const toggleFinding = (selection: Selection, finding: Finding): Selection => {
  const excluded = toggleExcluded(selection, finding);

  if (excluded !== null) {
    return excluded;
  }

  if (selection.brought.has(finding.id) || selection.findings.has(finding.id)) {
    return {
      ...selection,
      brought: withoutOne(selection.brought, finding.id),
      findings: withoutOne(selection.findings, finding.id),
    };
  }

  return { ...selection, findings: withOne(selection.findings, finding) };
};

// A row's box in Review: ticked, the finding goes; unticked, it stays listed (brought, or in its category to check).
const tickFinding = (selection: Selection, finding: Finding): Selection => {
  const excluded = toggleExcluded(selection, finding);

  if (excluded !== null) {
    return excluded;
  }

  if (selection.findings.has(finding.id)) {
    return {
      ...selection,
      brought:
        selection.toCheck.has(finding.category) && !isHeld(finding)
          ? selection.brought
          : withOne(selection.brought, finding),
      findings: withoutOne(selection.findings, finding.id),
    };
  }

  return {
    ...selection,
    brought: withoutOne(selection.brought, finding.id),
    findings: withOne(selection.findings, finding),
  };
};

// The category now stands for its findings: the ones brought or ticked one by one are part of it, and it is no longer
// to check.
const tickAll = (selection: Selection, category: CategoryId): Selection => ({
  brought: outside(selection.brought, category),
  categories: new Map([...selection.categories, [category, new Map()]]),
  findings: outside(selection.findings, category),
  toCheck: without(selection.toCheck, category),
});

// Nothing of the category goes; it stays to check in Review.
const untickAll = (selection: Selection, category: CategoryId): Selection => {
  const categories = new Map(selection.categories);
  categories.delete(category);

  return {
    brought: outside(selection.brought, category),
    categories,
    findings: outside(selection.findings, category),
    toCheck: new Set([...selection.toCheck, category]),
  };
};

// A category is brought to Review with nothing of it ticked (its findings picked one by one stay as they are); toggled
// again, everything of it leaves Review.
const toggleCategory = (selection: Selection, category: CategoryId): Selection => {
  if (selection.toCheck.has(category) || selection.categories.has(category)) {
    const categories = new Map(selection.categories);
    categories.delete(category);

    return {
      brought: outside(selection.brought, category),
      categories,
      findings: outside(selection.findings, category),
      toCheck: without(selection.toCheck, category),
    };
  }

  return { ...selection, toCheck: new Set([...selection.toCheck, category]) };
};

const choose = (selection: Selection, categories: readonly CategoryId[], within: readonly CategoryId[]): Selection => ({
  brought: new Map([...selection.brought].filter(([, picked]) => isHeld(picked) || !within.includes(picked.category))),
  categories: new Map([...selection.categories].filter(([category]) => !within.includes(category))),
  findings: new Map(
    [...selection.findings].filter(([, picked]) => isHeld(picked) || !within.includes(picked.category)),
  ),
  toCheck: new Set([...[...selection.toCheck].filter((category) => !within.includes(category)), ...categories]),
});

// Findings that went with an uninstall leave every part of the selection: the ticked, the brought and the exclusions
// inside a category ticked whole (that category stays ticked). Ids the selection does not hold change nothing.
export const withoutRemoved = (selection: Selection, removed: readonly FindingId[]): Selection => {
  const gone = new Set(removed);
  const kept = (map: ReadonlyMap<FindingId, Picked>): ReadonlyMap<FindingId, Picked> =>
    [...map.keys()].some((id) => gone.has(id)) ? new Map([...map].filter(([id]) => !gone.has(id))) : map;

  return {
    ...selection,
    brought: kept(selection.brought),
    categories: new Map([...selection.categories].map(([category, except]) => [category, kept(except)])),
    findings: kept(selection.findings),
  };
};

export const reduceSelection = (selection: Selection, action: SelectionAction): Selection => {
  switch (action.type) {
    case 'choose':
      return choose(selection, action.categories, action.within);
    case 'clear':
      return NOTHING_SELECTED;
    case 'tick-all':
      return tickAll(selection, action.category);
    case 'tick-finding':
      return tickFinding(selection, action.finding);
    case 'toggle-category':
      return toggleCategory(selection, action.category);
    case 'toggle-finding':
      return toggleFinding(selection, action.finding);
    case 'untick-all':
      return untickAll(selection, action.category);
  }
};

// A category's checkbox: checked when the category is ticked whole, mixed when only some of its findings are (brought
// or ticked one by one, or ticked off inside the category ticked whole). A category to check reads checked (it is
// brought to Review), mixed once some of its findings are ticked. A held-back pick is not its category's.
export const checkedOf = (selection: Selection, category: CategoryId): 'mixed' | boolean => {
  const excluded = selection.categories.get(category);

  if (excluded !== undefined) {
    return excluded.size === 0 ? true : 'mixed';
  }

  const ofIt = (one: Picked): boolean => one.category === category && !isHeld(one);
  const ticked = [...selection.findings.values()].some(ofIt);

  if (selection.toCheck.has(category)) {
    return ticked ? 'mixed' : true;
  }

  return ticked || [...selection.brought.values()].some(ofIt) ? 'mixed' : false;
};

// The selection as the core takes it: ids only, never a path. Only what is ticked in Review goes: a category to check
// and a finding brought add nothing.
export const cleanupSelectionOf = (selection: Selection): CleanupSelection => ({
  categories: [...selection.categories].map(([category, except]) => ({ category, except: [...except.keys()] })),
  findings: [...selection.findings.keys()],
});
