import { type JSX, type ReactNode, useId, useLayoutEffect, useRef, useState } from 'react';

import type { Finding, FindingsPage, LeftOutCount } from '../../ipc/bindings.generated';

import { DangerBadge } from '../../design/data/danger-badge/danger-badge';
import { PathText } from '../../design/data/path-text/path-text';
import { SizeText } from '../../design/data/size-text/size-text';
import { Icon } from '../../design/icons/icon';
import { Info } from '../../design/icons/icons';
import { Button } from '../../design/primitives/button/button';
import { Checkbox } from '../../design/primitives/checkbox/checkbox';
import { Tooltip } from '../../design/primitives/tooltip/tooltip';
import { t, tText } from '../../i18n';
import { levelName } from '../../product/finding-row/texts';
import { LeftOutLines } from '../../product/left-out-lines/left-out-lines';
import { pathOf } from '../../product/paths/path-of';
import { shortPath } from '../../product/paths/short-path';
import { honestSize } from '../../product/sizes';
import { isHeld, type Selection } from '../../state/selection';
import { useCore, useCoreStore } from '../../state/store';
import { useAppInfo } from '../use-app-info';
import { useRowMenu } from '../use-row-menu';
import { foldLines, type SizedLine } from './fold';
import { FoldToggle } from './fold-toggle';
import styles from './held-rows.module.css';
import { SmallNote } from './small-note';
import { useHeldBack } from './use-held-back';
import { useShownLeftOut } from './use-shown-left-out';
import { useSmallSetting } from './use-small-setting';

export type HeldListProps = {
  // The `Recent` left-out counts: folded lines with no box, since a left-out has no id.
  readonly counts: readonly LeftOutCount[];
  // The held-back findings to draw: the ones the core listed, and the ones the user ticked beyond them.
  readonly findings: readonly Finding[];
  // The home folder the core reports: each item's path shows from `~`.
  readonly home: null | string;
  // Whether the user ticked the finding.
  readonly isTicked: (finding: Finding) => boolean;
  // The smallest size listed (`Overview.suggestionsMinSize`).
  readonly minSize: number;
  // How many lines of the section the core counts from that size on.
  readonly notable: number;
  // Show in Finder.
  readonly onReveal: (finding: Finding) => void;
  // Opens the setting that says what is small.
  readonly onSettings: () => void;
  // The user's own click on a row's box.
  readonly onToggle: (finding: Finding) => void;
  // How many held-back findings the core has in all.
  readonly total: number;
};

type RowProps = {
  readonly finding: Finding;
  readonly home: null | string;
  readonly onReveal: (finding: Finding) => void;
  readonly onToggle: (finding: Finding) => void;
  readonly ticked: boolean;
};

// One held-back finding: its box (ticked only by the user), its name over its path from `~`, its level from the core
// (High) with its reason in the tooltip, its size and Show in Finder.
const Row = ({ finding, home, onReveal, onToggle, ticked }: RowProps): JSX.Element => {
  const titleId = useId();
  const reasonId = useId();
  const title = tText(finding.title);
  const reason = tText(finding.reason);
  const path = pathOf(finding);

  return (
    <li aria-labelledby={titleId} className={styles.row} data-ticked={ticked || undefined}>
      <Checkbox
        aria-describedby={reasonId}
        checked={ticked}
        hideLabel
        label={t('ui.finding-list.select', { title: { kind: 'text', value: title } })}
        onChange={() => {
          onToggle(finding);
        }}
      />
      <span className={styles.names}>
        <span className={styles.title} id={titleId}>
          {title}
        </span>
        {path === null ? null : <PathText display={shortPath(path, home)} path={path} />}
        <span hidden id={reasonId}>
          {reason}
        </span>
      </span>
      <Tooltip content={reason} repeatsName>
        {() => <DangerBadge label={levelName(finding.danger)} level={finding.danger} size="small" />}
      </Tooltip>
      <span className={styles.size}>
        <SizeText {...honestSize(finding.sizes)} />
      </span>
      {path === null ? null : (
        <Button
          aria-describedby={titleId}
          onClick={() => {
            onReveal(finding);
          }}
          size="small"
          variant="ghost"
        >
          {t('ui.finding-list.reveal')}
        </Button>
      )}
    </li>
  );
};

// One line of the section: a held-back finding or a recent count.
type Line = SizedLine & ({ readonly count: LeftOutCount } | { readonly finding: Finding });

const findingsOf = (lines: readonly Line[]): readonly Finding[] =>
  lines.flatMap((line) => ('finding' in line ? [line.finding] : []));

const countsOf = (lines: readonly Line[]): readonly LeftOutCount[] =>
  lines.flatMap((line) => ('count' in line ? [line.count] : []));

const Counts = ({
  counts,
  home,
}: {
  readonly counts: readonly LeftOutCount[];
  readonly home: null | string;
}): JSX.Element | null =>
  counts.length === 0 ? null : (
    <div className={styles.counts}>
      <LeftOutLines counts={counts} home={home} />
    </div>
  );

// "Held back for now" as one card: a row per held-back finding the user may tick into the selection Review reads,
// then the `Recent` counts as folded lines with nothing to tick, the largest of both in view and the others behind
// the toggle, in the same shape, with how many more large findings the core holds; then how many small lines are left
// out, and last what a ticked line goes through.
// Nothing in it is ticked but by the user's own click; there is no box for all of it. A row the user ticked is never
// folded. While the rest is unfolded no row changes its place under the pointer: a tick moves it when the fold closes.
export const HeldList = ({
  counts,
  findings,
  home,
  isTicked,
  minSize,
  notable,
  onReveal,
  onSettings,
  onToggle,
  total,
}: HeldListProps): JSX.Element | null => {
  const cardRef = useRef<HTMLDivElement>(null);
  const toggleRef = useRef<HTMLButtonElement>(null);
  // Whether the focus was in the card just before the user's press changed what is in view.
  const hadFocusRef = useRef(false);
  // The findings ticked when the rest was unfolded, kept in view until it folds; `null` while it is folded.
  const [unfolded, setUnfolded] = useState<null | ReadonlySet<Finding['id']>>(null);
  const unlisted = total - findings.length;
  const open = unfolded !== null;
  const lines: readonly Line[] = [
    ...findings.map((finding) => ({
      finding,
      path: pathOf(finding),
      pinned: unfolded === null ? isTicked(finding) : unfolded.has(finding.id),
      sizes: finding.sizes,
    })),
    ...counts.map((count) => ({ count, path: null, pinned: false, sizes: count.sizes })),
  ];
  // Of the findings the core did not list, the ones it counts as large; the rest are small.
  const large = lines.filter(({ sizes }) => sizes.allocated >= minSize).length;
  const more = Math.min(Math.max(notable - large, 0), unlisted);
  const fold = foldLines(lines, minSize, more);
  const small = fold.small + unlisted - more;

  // A press may take the focused control out of the page: an unticked row goes back to the fold or, when it is small,
  // off the list, and the toggle leaves when no line is left to fold. The focus then goes to the toggle, to the last
  // row, or to the way to the setting.
  useLayoutEffect(() => {
    const card = cardRef.current;

    if (hadFocusRef.current && card !== null && !card.contains(document.activeElement)) {
      (toggleRef.current ?? [...card.querySelectorAll('input')].at(-1) ?? card.querySelector('button'))?.focus();
    }
    hadFocusRef.current = false;
  });

  const noteFocus = (): void => {
    hadFocusRef.current = cardRef.current?.contains(document.activeElement) === true;
  };

  const rowsOf = (part: readonly Line[]): ReactNode => {
    const rows = findingsOf(part);

    return rows.length === 0 ? null : (
      <ul aria-label={t('ui.suggestions.held-back.items')} className={styles.rows}>
        {rows.map((finding) => (
          <Row
            finding={finding}
            home={home}
            key={finding.id}
            onReveal={onReveal}
            onToggle={(toggled) => {
              noteFocus();
              onToggle(toggled);
            }}
            ticked={isTicked(finding)}
          />
        ))}
      </ul>
    );
  };

  if (fold.shown.length === 0 && fold.count === 0 && small === 0) {
    return null;
  }

  return (
    <div className={styles.card} ref={cardRef}>
      {rowsOf(fold.shown)}
      <Counts counts={countsOf(fold.shown)} home={home} />
      <FoldToggle
        count={fold.count}
        onlyUnlisted={fold.onlyUnlisted}
        onToggle={() => {
          noteFocus();
          setUnfolded(open ? null : new Set(findings.filter(isTicked).map(({ id }) => id)));
        }}
        open={open}
        ref={toggleRef}
        sizes={fold.sizes}
      >
        {rowsOf(fold.folded)}
        {more > 0 ? (
          <p className={styles.more}>{t('ui.left-out-lines.more', { count: { kind: 'count', value: more } })}</p>
        ) : null}
        <Counts counts={countsOf(fold.folded)} home={home} />
      </FoldToggle>
      <SmallNote
        count={small}
        minSize={minSize}
        nothing={fold.shown.length === 0 && fold.count === 0}
        onSettings={onSettings}
      />
      {findingsOf(open ? [...fold.shown, ...fold.folded] : fold.shown).length === 0 ? null : (
        <p className={styles.note}>
          <Icon icon={Info} />
          {t('ui.suggestions.held-back.note')}
        </p>
      )}
    </div>
  );
};

// The findings to draw: the page's, and after them the ones the user ticked that it does not list, kept in the selection
// as the core sent them, never more than the core counts beyond the page.
const withTicked = ({ findings, total }: FindingsPage, selection: Selection): readonly Finding[] => {
  const listed = new Set(findings.map(({ id }) => id));
  const ticked = [...selection.findings.values(), ...selection.brought.values()].filter(
    (finding) => isHeld(finding) && !listed.has(finding.id),
  );

  return [...findings, ...ticked.slice(0, Math.max(total - findings.length, 0))];
};

// "Held back for now": the held-back findings as rows the user may tick (at High, the core's level), into the same
// selection Review reads, then the `Recent` counts of the modules and categories the user sees. Nothing until the core
// listed the scan's findings and the counts are known: what is in view and the number of the fold depend on both. When it could not, the large counts
// alone, none folded.
export const HeldRows = (): JSX.Element | null => {
  const store = useCoreStore();
  const selection = useCore((state) => state.selection);
  const home = useAppInfo()?.home ?? null;
  const { onReveal } = useRowMenu();
  const onSettings = useSmallSetting();
  const counts = useShownLeftOut()?.filter(({ kind }) => kind === 'recent');
  const minSize = useCore((state) => state.overview?.suggestionsMinSize);
  const notable = useCore(
    (state) => state.overview?.suggestions.find(({ section }) => section === 'held-back')?.notable ?? 0,
  );
  const page = useHeldBack();

  if (page === null || counts === undefined || minSize === undefined) {
    return null;
  }

  if (page === 'failed') {
    const known = counts.filter(({ sizes }) => sizes.allocated >= minSize);

    return known.length === 0 ? null : (
      <div className={styles.card}>
        <Counts counts={known} home={home} />
      </div>
    );
  }

  return (
    <HeldList
      counts={counts}
      findings={withTicked(page, selection)}
      home={home}
      isTicked={(finding) => selection.findings.has(finding.id) || selection.brought.has(finding.id)}
      minSize={minSize}
      notable={notable}
      onReveal={onReveal}
      onSettings={onSettings}
      onToggle={(finding) => {
        store.dispatch({ finding, type: 'toggle-finding' });
      }}
      total={page.total}
    />
  );
};
