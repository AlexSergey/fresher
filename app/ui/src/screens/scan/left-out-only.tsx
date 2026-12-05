import { type JSX, useId } from 'react';

import type { CategoryId, LeftOutCount, SettingValue } from '../../ipc/bindings.generated';

import { Tile } from '../../design/layout/tile/tile';
import { Button } from '../../design/primitives/button/button';
import { t, tText } from '../../i18n';
import { LeftOutLines } from '../../product/left-out-lines/left-out-lines';
import { useNavigation } from '../../state/navigation';
import { useCore } from '../../state/store';
import { useAppInfo } from '../use-app-info';
import { blockedKind, CannotRemove } from './cannot-remove';
import styles from './left-out-only.module.css';

type Row = { readonly category: CategoryId; readonly counts: readonly LeftOutCount[] };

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

// Every category with something left out for its own reasons, whether it has a card or not: a card holds only what can
// be cleaned, so what cannot is listed here, held back for now and kept for good alike. What needs an administrator or
// is locked is in the block above them instead.
const rowsOf = (counts: readonly LeftOutCount[]): readonly Row[] => {
  const rows = new Map<CategoryId, LeftOutCount[]>();

  for (const count of counts) {
    rows.set(count.category, [...(rows.get(count.category) ?? []), count]);
  }

  return [...rows].map(([category, held]) => ({ category, counts: held }));
};

const LeftOutRow = ({ category, counts }: Row): JSX.Element => {
  const navigation = useNavigation();
  const nameId = useId();
  const home = useAppInfo()?.home ?? null;

  return (
    <li aria-labelledby={nameId} className={styles.row}>
      <Tile>
        <div className={styles.head}>
          <h3 className={styles.name} id={nameId}>
            {tText({ args: {}, key: `${category}.name` })}
          </h3>
          <span className={styles.details}>
            <Button
              aria-describedby={nameId}
              onClick={() => {
                navigation.navigate({ category, kind: 'category' });
              }}
              size="small"
              variant="ghost"
            >
              {t('ui.category-card.details')}
            </Button>
          </span>
        </div>
        <LeftOutLines counts={counts} home={home} />
      </Tile>
    </li>
  );
};

// What the last scan found but does not offer, under the groups: a heading like theirs, then one tile per category,
// with its lines, each folded over its items held back (name, path, size), and Details.
// First, standing out, what the app cannot remove, from every module. Nothing before a scan, during one, or when
// nothing was left out.
export const LeftOutOnly = (): JSX.Element | null => {
  const headingId = useId();
  const scanning = useCore((state) => state.status.state === 'scanning');
  const finished = useCore((state) => state.modules);
  const overview = useCore((state) => state.overview);
  const ignored = useCore((state) => state.settings?.values['core.ignore.categories']);
  const hidden = (overview?.hiddenModules ?? []).map(({ module }) => module);
  const counts = shownCounts(finished, hidden, idsOf(ignored));
  const blocked = counts.filter((count) => blockedKind(count) !== undefined);
  const rows = rowsOf(counts.filter((count) => blockedKind(count) === undefined));
  const unremovable = overview?.unremovable ?? [];

  if (scanning || (rows.length === 0 && blocked.length === 0 && unremovable.length === 0)) {
    return null;
  }

  return (
    <section aria-labelledby={headingId} className={styles.section}>
      <div className={styles.heading}>
        <h2 className={styles.title} id={headingId}>
          {t('ui.screen.scan.left-out.title')}
        </h2>
        <p className={styles.text}>
          {t('ui.screen.scan.group-line', { line: { kind: 'text', value: t('ui.screen.scan.left-out.text') } })}
        </p>
      </div>
      <CannotRemove counts={blocked} unremovable={unremovable} />
      {rows.length === 0 ? null : (
        <ul className={styles.rows}>
          {rows.map((row) => (
            <LeftOutRow category={row.category} counts={row.counts} key={row.category} />
          ))}
        </ul>
      )}
    </section>
  );
};
