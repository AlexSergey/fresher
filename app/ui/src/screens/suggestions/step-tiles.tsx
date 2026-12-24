import { type JSX, type ReactNode, useId, useState } from 'react';

import type { CategoryIcon, LeftOutCount } from '../../ipc/bindings.generated';

import { SizeText } from '../../design/data/size-text/size-text';
import { Icon } from '../../design/icons/icon';
import { ChevronRight } from '../../design/icons/icons';
import { t, tText } from '../../i18n';
import { CATEGORY_ICONS } from '../../product/category-icon/category-icon';
import { iconOf } from '../../product/category-icon/icon-of';
import { LeftOutItems } from '../../product/left-out-lines/left-out-lines';
import { honestSize } from '../../product/sizes';
import { useCore } from '../../state/store';
import { CoverageNotice } from '../permission/coverage-notice';
import { type CoverageStep, useCoverageSteps } from '../permission/coverage-notices';
import { useAppInfo } from '../use-app-info';
import { useModules } from '../use-modules';
import { foldLines } from './fold';
import { FoldToggle } from './fold-toggle';
import { SmallNote } from './small-note';
import styles from './step-tiles.module.css';
import { useShownLeftOut } from './use-shown-left-out';
import { useSmallSetting } from './use-small-setting';

export type StepTileProps = {
  readonly count: LeftOutCount;
  // The home folder the core reports: each item's path shows from `~`.
  readonly home: null | string;
  // The icon the core names for the count's category.
  readonly icon: CategoryIcon;
  // Whether the items start shown; folded by default.
  readonly open?: boolean;
};

// What the core left out until the user does a step, as one tile: the category's icon in the section's colour, the
// step as the title ("Quit Slack to free 620 MB", the core's words), the reason under it, the size big, and the items
// folded under "2 items". Nothing on it removes anything: a left-out has no id, so no Show in Finder either.
export const StepTile = ({ count, home, icon, open: initiallyOpen = false }: StepTileProps): JSX.Element => {
  const titleId = useId();
  const itemsId = useId();
  const [open, setOpen] = useState(initiallyOpen);
  const items = t('ui.suggestions.step.items', { count: { kind: 'count', value: count.items } });
  const foldable = count.shown.length > 0 || count.items > count.shown.length;

  return (
    <li aria-labelledby={titleId} className={styles.tile}>
      <div className={styles.head}>
        <span aria-hidden="true" className={styles.icon}>
          <Icon icon={CATEGORY_ICONS[icon]} size={20} />
        </span>
        <div className={styles.words}>
          {/* The core gives every step count its step; without one the reason, its only sentence, is the title. */}
          <h3 className={styles.title} id={titleId}>
            {tText(count.step ?? count.reason)}
          </h3>
          {count.step === undefined ? null : <p className={styles.reason}>{tText(count.reason)}</p>}
        </div>
      </div>
      <div className={styles.foot}>
        <span className={styles.size}>
          <SizeText {...honestSize(count.sizes)} size="title-3" />
        </span>
        {foldable ? (
          <button
            aria-controls={itemsId}
            aria-expanded={open}
            className={styles.toggle}
            onClick={() => {
              setOpen(!open);
            }}
            type="button"
          >
            {items}
            <span className={styles.chevron}>
              <Icon icon={ChevronRight} />
            </span>
          </button>
        ) : (
          <span className={styles.count}>{items}</span>
        )}
      </div>
      {foldable ? (
        <div className={styles.items} hidden={!open}>
          <LeftOutItems count={count} hidden={!open} home={home} id={itemsId} />
        </div>
      ) : null}
    </li>
  );
};

// A capability the last scan could not use, as a step across the grid: its notice, titled with the step that grants
// it, with the one action that does (or Scan again once it is granted).
export const CoverageStepTile = ({ current, entry, id }: CoverageStep): JSX.Element => (
  <li
    aria-label={tText({ args: {}, key: `core.access.${id}.${current === 'granted' ? 'name' : 'step'}` })}
    className={styles.coverage}
  >
    <CoverageNotice asStep current={current} entry={entry} id={id} />
  </li>
);

// The steps' grid: two columns, one when the column is narrow.
export const StepGrid = ({ children }: { readonly children: ReactNode }): JSX.Element => (
  <div className={styles.frame}>
    <ul className={styles.grid}>{children}</ul>
  </div>
);

export type StepListProps = {
  // What the core left out until the user does a step.
  readonly counts: readonly LeftOutCount[];
  // The capabilities the last scan could not use.
  readonly coverage: readonly CoverageStep[];
  // The home folder the core reports: each item's path shows from `~`.
  readonly home: null | string;
  // The icon of a category.
  readonly iconFor: (category: LeftOutCount['category']) => CategoryIcon;
  // The smallest size listed (`Overview.suggestionsMinSize`).
  readonly minSize: number;
  // Opens the setting that says what is small.
  readonly onSettings: () => void;
};

// "Needs a step from you": one tile per capability the last scan could not use (the notice that opens it), always in
// view, then one per count, the largest first, those past the fifth folded, the small ones only counted.
export const StepList = ({ counts, coverage, home, iconFor, minSize, onSettings }: StepListProps): JSX.Element => {
  const [open, setOpen] = useState(false);
  const { count, folded, shown, sizes, small } = foldLines(
    counts.map((step) => ({ path: null, pinned: false, sizes: step.sizes, step })),
    minSize,
  );
  const tilesOf = (lines: typeof shown): readonly JSX.Element[] =>
    lines.map(({ step }) => (
      <StepTile
        count={step}
        home={home}
        icon={iconFor(step.category)}
        key={`${step.category}:${step.reason.key}:${step.subject ?? ''}`}
      />
    ));
  const nothingInView = shown.length === 0 && coverage.length === 0;

  return (
    <>
      {nothingInView ? null : (
        <StepGrid>
          {coverage.map(({ current, entry, id }) => (
            <CoverageStepTile current={current} entry={entry} id={id} key={id} />
          ))}
          {tilesOf(shown)}
        </StepGrid>
      )}
      <FoldToggle
        count={count}
        onToggle={() => {
          setOpen(!open);
        }}
        open={open}
        sizes={sizes}
      >
        <StepGrid>{tilesOf(folded)}</StepGrid>
      </FoldToggle>
      <SmallNote count={small} minSize={minSize} nothing={nothingInView} onSettings={onSettings} />
    </>
  );
};

// The steps of the modules and categories the user sees, and of the last scan's coverage: the same lines the core
// counts for the section; the coverage's alone until the counts are known. A count kept for good or held back by time is
// not a step.
export const StepTiles = (): JSX.Element | null => {
  const modules = useModules();
  const home = useAppInfo()?.home ?? null;
  const minSize = useCore((state) => state.overview?.suggestionsMinSize);
  const counts = (useShownLeftOut() ?? []).filter(({ kind }) => kind === 'needs-step');
  const coverage = useCoverageSteps();
  const onSettings = useSmallSetting();

  return minSize === undefined ? null : (
    <StepList
      counts={counts}
      coverage={coverage}
      home={home}
      iconFor={(category) => iconOf(modules, category)}
      minSize={minSize}
      onSettings={onSettings}
    />
  );
};
