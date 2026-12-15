import { type JSX, useId } from 'react';

import type { ByteSize, CategoryIcon, CategoryTotal, Timestamp } from '../../ipc/bindings.generated';

import { SizeText } from '../../design/data/size-text/size-text';
import { Ellipsis } from '../../design/icons/icons';
import { Tile } from '../../design/layout/tile/tile';
import { Button } from '../../design/primitives/button/button';
import { Checkbox } from '../../design/primitives/checkbox/checkbox';
import { Menu, type MenuItem } from '../../design/primitives/menu/menu';
import { t, tText } from '../../i18n';
import { CategoryIconBadge } from '../category-icon/category-icon';
import { honestSize } from '../sizes';
import styles from './category-tile.module.css';

// What the core's availability of the category says, in words: `limited` keeps the (partial) size and says what could
// not be seen; `unavailable` has no size and says why. Either way the text is shown on the tile.
export type CardAccess = { readonly kind: 'limited' | 'unavailable'; readonly text: string };

// How much the category grew since an earlier scan and how much of it the user cleaned; either may be zero.
export type CardGrowth = { readonly by: ByteSize; readonly cleaned: ByteSize; readonly since: Timestamp };

export type CategoryTileProps = {
  readonly access?: CardAccess | undefined;
  // Told in one line, but on an unavailable tile or while the scan runs.
  readonly growth?: CardGrowth | undefined;
  // The icon the core names for the category.
  readonly icon: CategoryIcon;
  // The options menu: what the user can do with the category besides cleaning it.
  readonly menu: readonly MenuItem[];
  // The menu open from the start, without taking the focus: for the gallery.
  readonly menuOpen?: boolean | undefined;
  readonly onDetails: () => void;
  // Selects the category whole; absent, the tile has no checkbox.
  readonly onToggle?: (() => void) | undefined;
  // While the scan runs: the tile shows what was found so far, without a checkbox, Details or menu.
  readonly scanning?: boolean | undefined;
  // Whether the whole category is picked for removal; `mixed` when only some of its findings are.
  readonly selected: 'mixed' | boolean;
  readonly total: CategoryTotal;
};

const textOf = (key: string): string => tText({ args: {}, key });

// A size stays whole where the line wraps: its number and its unit are held together.
export const wholeSizes = (text: string): string => text.replaceAll(/(\d) (?=(?:[kMGTP]?B|bytes?)\b)/gu, '$1\u00A0');

// What the growth says in one line; nothing when neither number has anything to tell.
const growthLine = ({ by, cleaned, since }: CardGrowth): null | string => {
  const args = {
    cleaned: { kind: 'size', value: cleaned },
    date: { kind: 'date', value: since },
    size: { kind: 'size', value: by },
  } as const;

  if (by > 0) {
    return cleaned > 0 ? t('ui.category-card.grew-cleaned', args) : t('ui.category-card.grew', args);
  }

  return cleaned > 0 ? t('ui.category-card.cleaned', args) : null;
};

// One category the scan found, on a tile of its level: its icon, its name over its line and what grew, the checkbox;
// then its size, its count, Details and the options menu. An unavailable category has no checkbox and says why.
export const CategoryTile = ({
  access,
  growth,
  icon,
  menu,
  menuOpen,
  onDetails,
  onToggle,
  scanning = false,
  selected,
  total,
}: CategoryTileProps): JSX.Element => {
  const nameId = useId();
  const unavailable = access?.kind === 'unavailable';
  const { category, count, highestDanger: level, sizes } = total;
  const grew = growth === undefined || unavailable || scanning ? null : growthLine(growth);
  const name = textOf(`${category}.name`);
  const line = textOf(`${category}.line`);

  return (
    <div
      className={styles.tile}
      data-card
      data-level={level}
      data-selected={selected === false ? undefined : selected}
      data-unavailable={unavailable ? true : undefined}
    >
      <Tile surface={level === 'medium' ? 'medium' : 'plain'} tone={level}>
        <div className={styles.top}>
          <CategoryIconBadge icon={icon} level={level} />
          <div className={styles.text}>
            <h3 className={styles.name} id={nameId}>
              {name}
            </h3>
            <span className={styles.line} title={line}>
              {line}
            </span>
            {grew === null ? null : <span className={styles.growth}>{wholeSizes(grew)}</span>}
            {access === undefined ? null : <span className={styles.reason}>{access.text}</span>}
          </div>
          {unavailable || scanning || onToggle === undefined ? null : (
            <span className={styles.check}>
              <Checkbox
                checked={selected}
                hideLabel
                label={t('ui.category-card.select', { name: { kind: 'text', value: name } })}
                onChange={onToggle}
              />
            </span>
          )}
        </div>
        <div className={styles.bottom}>
          <span className={styles.size}>
            <SizeText {...honestSize(sizes)} size="title-3" />
          </span>
          <span className={styles.count}>
            {t('ui.category-card.count', { count: { kind: 'count', value: count } })}
          </span>
          {scanning ? null : (
            <>
              <span className={styles.spacer} />
              <span className={styles.details}>
                <Button aria-describedby={nameId} onClick={onDetails} size="small" variant="ghost">
                  {t('ui.category-card.details')}
                </Button>
              </span>
              <Menu
                defaultOpen={menuOpen}
                icon={Ellipsis}
                items={menu}
                label={t('ui.category-card.options', { name: { kind: 'text', value: name } })}
              />
            </>
          )}
        </div>
      </Tile>
    </div>
  );
};
