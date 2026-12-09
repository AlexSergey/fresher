import { type JSX, useEffect, useId, useState } from 'react';

import type { UiKey } from '../../i18n/types';
import type {
  Finding,
  LeftOutCount,
  LeftOutEntry,
  Removability,
  Sizes,
  UnremovableTotal,
} from '../../ipc/bindings.generated';

import { PathText } from '../../design/data/path-text/path-text';
import { SizeText } from '../../design/data/size-text/size-text';
import { Icon } from '../../design/icons/icon';
import { ChevronRight, FolderSearch, type IconShape, KeyRound, Lock, Shield } from '../../design/icons/icons';
import { IconButton } from '../../design/primitives/icon-button/icon-button';
import { t, tText } from '../../i18n';
import { failureOf, getFindings } from '../../ipc';
import { shortPath } from '../../product/paths/short-path';
import { honestSize } from '../../product/sizes';
import { useCore, useCoreStore } from '../../state/store';
import { useAppInfo } from '../use-app-info';
import { useRowMenu } from '../use-row-menu';
import styles from './cannot-remove.module.css';
import { useShownLeftOut } from './use-shown-left-out';

// Why the app cannot remove an item, in the order the card lists them.
type Why = Exclude<Removability, 'removable'>;

const WHYS: readonly Why[] = ['needs-administrator', 'locked', 'protected-by-system'];

// What the user can do, per reason.
const WHAT_TO_DO: Readonly<Record<Why, UiKey>> = {
  locked: 'ui.cannot-remove.locked',
  'needs-administrator': 'ui.cannot-remove.needs-administrator',
  'protected-by-system': 'ui.cannot-remove.protected-by-system',
};

// The icon of each reason's row.
const ICONS: Readonly<Record<Why, IconShape>> = {
  locked: Lock,
  'needs-administrator': KeyRound,
  'protected-by-system': Shield,
};

// The modules' left-out kinds that mean the same as a finding's removability.
const KIND_OF: Readonly<Partial<Record<LeftOutCount['kind'], Why>>> = {
  locked: 'locked',
  'needs-administrator': 'needs-administrator',
};

// At most this many unremovable findings are listed; the line counts the rest.
const LISTED = 100;

const NO_FINDINGS: readonly Finding[] = [];

const NO_UNREMOVABLE: readonly UnremovableTotal[] = [];

// One reason with something in it: the findings listed and the modules' items, and what they add up to.
export type CannotRemoveLine = {
  readonly entries: readonly LeftOutEntry[];
  readonly findings: readonly Finding[];
  readonly items: number;
  readonly sizes: Sizes;
  readonly why: Why;
};

// The kind of a module's left-out count as a reason the card lists, or `undefined` for any other.
export const blockedKind = (count: LeftOutCount): undefined | Why => KIND_OF[count.kind];

const add = (a: Sizes, b: Sizes): Sizes => ({
  allocated: a.allocated + b.allocated,
  completeness: a.completeness === 'complete' ? b.completeness : a.completeness,
  logical: a.logical + b.logical,
  reclaimable: a.reclaimable + b.reclaimable,
});

const ZERO: Sizes = { allocated: 0, completeness: 'complete', logical: 0, reclaimable: 0 };

// One line per reason with something in it: the findings' and the modules' items summed, in the order of `WHYS`.
const linesOf = (
  counts: readonly LeftOutCount[],
  unremovable: readonly UnremovableTotal[],
  findings: readonly Finding[],
): readonly CannotRemoveLine[] =>
  WHYS.map((why) => {
    const own = counts.filter((count) => blockedKind(count) === why);
    const total = unremovable.find((one) => one.removability === why);

    return {
      entries: own.flatMap((count) => count.shown),
      findings: findings.filter((finding) => finding.removability === why),
      items: own.reduce((sum, count) => sum + count.items, total?.count ?? 0),
      sizes: own.reduce((sum, count) => add(sum, count.sizes), total?.sizes ?? ZERO),
      why,
    };
  }).filter((line) => line.items > 0);

// The findings the app cannot remove, the largest first, asked again whenever the overview's sums of them change;
// none while the answer for the current sums is on its way.
const useUnremovable = (unremovable: readonly UnremovableTotal[]): readonly Finding[] => {
  const store = useCoreStore();
  const signature = JSON.stringify(unremovable);
  const [answer, setAnswer] = useState<null | { readonly findings: readonly Finding[]; readonly signature: string }>(
    null,
  );

  useEffect(() => {
    if (signature === '[]') {
      return;
    }
    let live = true;
    const query = {
      category: null,
      limit: LISTED,
      module: null,
      offset: 0,
      order: 'largest',
      set: 'unremovable',
    } as const;
    getFindings(query)
      .then((page) => {
        if (live) {
          setAnswer({ findings: page.findings, signature });
        }
      })
      .catch((error: unknown) => {
        store.dispatch({ failure: failureOf(error), type: 'command-failed' });
      });

    return (): void => {
      live = false;
    };
  }, [signature, store]);

  return answer?.signature === signature ? answer.findings : NO_FINDINGS;
};

const pathOf = (finding: Finding): null | string => (finding.subject.kind === 'path' ? finding.subject.value : null);

// One item: its name over its path from `~`, its size and, for a finding the user can remove by hand, Show in Finder.
const Item = ({
  home,
  onReveal,
  path,
  sizes,
  title,
}: {
  readonly home: null | string;
  readonly onReveal: (() => void) | null;
  readonly path: string;
  readonly sizes: Sizes;
  readonly title: string;
}): JSX.Element => (
  <li className={styles.item}>
    <span className={styles.names}>
      <span className={styles.title}>{title}</span>
      <PathText display={shortPath(path, home)} path={path} />
    </span>
    {onReveal === null ? null : (
      <IconButton icon={FolderSearch} label={t('ui.finding-list.reveal')} onClick={onReveal} size="small" />
    )}
    <span className={styles.size}>
      <SizeText {...honestSize(sizes)} />
    </span>
  </li>
);

type LineProps = {
  readonly home: null | string;
  readonly line: CannotRemoveLine;
  readonly onReveal: (finding: Finding) => void;
};

// One reason as a row: its icon on the section's tint, its name over what the user can do, its size and how many
// items, a toggle that unfolds them.
const Row = ({ home, line, onReveal }: LineProps): JSX.Element => {
  const itemsId = useId();
  const [open, setOpen] = useState(false);
  const listed = line.findings.length + line.entries.length;
  const more = line.items - listed;

  return (
    <li className={styles.line}>
      <button
        aria-controls={itemsId}
        aria-expanded={open}
        className={styles.toggle}
        onClick={() => {
          setOpen(!open);
        }}
        type="button"
      >
        <span aria-hidden="true" className={styles.icon}>
          <Icon icon={ICONS[line.why]} />
        </span>
        <span className={styles.words}>
          <span className={styles.name}>{tText({ args: {}, key: `core.removability.${line.why}.name` })}</span>
          <span className={styles.what}>{t(WHAT_TO_DO[line.why])}</span>
        </span>
        <span className={styles.total}>
          <SizeText {...honestSize(line.sizes)} />
        </span>
        <span className={styles.count}>
          {t('ui.suggestions.step.items', { count: { kind: 'count', value: line.items } })}
          <span className={styles.chevron}>
            <Icon icon={ChevronRight} />
          </span>
        </span>
      </button>
      <ul aria-label={t('ui.cannot-remove.items')} className={styles.items} hidden={!open} id={itemsId}>
        {line.findings.map((finding) => {
          const path = pathOf(finding);

          return path === null ? null : (
            <Item
              home={home}
              key={`finding:${String(finding.id)}`}
              onReveal={
                line.why === 'protected-by-system'
                  ? null
                  : (): void => {
                      onReveal(finding);
                    }
              }
              path={path}
              sizes={finding.sizes}
              title={tText(finding.title)}
            />
          );
        })}
        {line.entries.map((entry) => (
          <Item
            home={home}
            key={`entry:${entry.path}`}
            onReveal={null}
            path={entry.path}
            sizes={entry.sizes}
            title={tText(entry.title)}
          />
        ))}
        {more > 0 ? (
          <li className={styles.more}>{t('ui.left-out-lines.more', { count: { kind: 'count', value: more } })}</li>
        ) : null}
      </ul>
    </li>
  );
};

export type CannotRemoveCardProps = {
  // The home folder the core reports: each item's path shows from `~`.
  readonly home: null | string;
  readonly lines: readonly CannotRemoveLine[];
  // Show in Finder.
  readonly onReveal: (finding: Finding) => void;
};

// "Only you can remove" as one card edged in the section's colour: a row per reason (needs an administrator, locked,
// protected by macOS) with what the user can do, folded over its items by name, path and size, Show in Finder on each
// finding the user may remove by hand. Nothing in it can be ticked. Nothing when there is no line.
export const CannotRemoveCard = ({ home, lines, onReveal }: CannotRemoveCardProps): JSX.Element | null =>
  lines.length === 0 ? null : (
    <ul className={styles.card}>
      {lines.map((line) => (
        <Row home={home} key={line.why} line={line} onReveal={onReveal} />
      ))}
    </ul>
  );

// "Only you can remove": what the scan found that the app cannot remove, the core's findings and the modules'
// left-out items that need an administrator or are locked, of the modules and categories the user sees.
export const CannotRemove = (): JSX.Element | null => {
  const home = useAppInfo()?.home ?? null;
  const { onReveal } = useRowMenu();
  const unremovable = useCore((state) => state.overview?.unremovable ?? NO_UNREMOVABLE);
  const counts = useShownLeftOut().filter((count) => blockedKind(count) !== undefined);
  const findings = useUnremovable(unremovable);

  return <CannotRemoveCard home={home} lines={linesOf(counts, unremovable, findings)} onReveal={onReveal} />;
};
