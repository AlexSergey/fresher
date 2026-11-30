import type { JSX } from 'react';

import type { VirtualRowProps } from '../../design/data/virtual-list/virtual-list';
import type { Forced } from '../../design/primitives/forced';
import type { MenuItem } from '../../design/primitives/menu/menu';
import type { FolderRow as FolderRowData, LeftFor } from '../../ipc/bindings.generated';

import { ListRow } from '../../design/data/list-row/list-row';
import { SizeText } from '../../design/data/size-text/size-text';
import { Settings } from '../../design/icons/icons';
import { Badge } from '../../design/primitives/badge/badge';
import { Checkbox } from '../../design/primitives/checkbox/checkbox';
import { Menu } from '../../design/primitives/menu/menu';
import { t, tText } from '../../i18n';
import { MiddlePath } from '../middle-path/middle-path';
import { honestSize } from '../sizes';
import styles from './folder-row.module.css';

export type FolderRowProps = Forced &
  Partial<VirtualRowProps> & {
    // Whether the row is ticked.
    readonly checked?: boolean;
    // The row's menu: Show in Finder, Ignore this item.
    readonly menu: readonly MenuItem[];
    // Ticks or unticks an offered row; without it the row has no checkbox.
    readonly onToggle?: () => void;
    readonly row: FolderRowData;
  };

// The class of a frame of these rows: their height, for the lines under the name.
export const folderRowsClass = styles.rows ?? '';

const leftForKey = {
  months: 'ui.folder-row.months',
  years: 'ui.folder-row.years',
} as const satisfies Record<LeftFor['unit'], string>;

// One folder left alone: its name over where it is and how long nothing in it changed (or why it cannot be chosen),
// then the size and the row's menu. The checkbox, in the place Files has it, stands only on a row the core offers; a
// withheld row keeps its place empty, so the names of the list line up.
export const FolderRow = ({ checked = false, menu, onToggle, row, ...forced }: FolderRowProps): JSX.Element => {
  const { leftFor, node, offer, place, project } = row;
  const size = honestSize(node.sizes);
  const offered = offer.kind === 'offered';

  return (
    <ListRow
      {...forced}
      leading={
        offered && onToggle !== undefined ? (
          <Checkbox
            checked={checked}
            hideLabel
            label={t('ui.own-item-row.select', {
              name: { kind: 'text', value: node.name },
              size: { kind: 'text', value: size.accessibleText },
            })}
            onChange={onToggle}
            tabIndex={-1}
          />
        ) : (
          <span aria-hidden="true" className={styles.noCheckbox} />
        )
      }
      selected={offered && checked}
      subtitle={
        <>
          <span className={styles.line}>
            <MiddlePath path={place} />
            {project ? <Badge>{t('ui.folder-row.project')}</Badge> : null}
          </span>
          <span className={styles.line}>
            {offered
              ? t(leftForKey[leftFor.unit], { count: { kind: 'count', value: leftFor.count } })
              : tText({ args: {}, key: `core.largest.withheld.${offer.reason}` })}
          </span>
        </>
      }
      title={node.name}
      trailing={
        <>
          <span className={styles.value}>
            <SizeText {...size} />
          </span>
          <Menu
            icon={Settings}
            items={menu}
            label={t('ui.finding-list.options', { title: { kind: 'text', value: node.name } })}
          />
        </>
      }
    />
  );
};
