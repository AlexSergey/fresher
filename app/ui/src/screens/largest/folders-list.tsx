import type { JSX } from 'react';

import type { TextArgs } from '../../i18n/types';
import type { FoldersPage } from '../../ipc/bindings.generated';

import { Surface } from '../../design/layout/surface/surface';
import { Button } from '../../design/primitives/button/button';
import { t } from '../../i18n';
import { FolderRow, folderRowsClass } from '../../product/folder-row/folder-row';
import { useLargestRowMenu } from '../use-largest-row-menu';
import { FoldersSummary } from './folders-summary';
import styles from './largest-screen.module.css';
import { type LargestFolders } from './use-largest-folders';
import { type OwnPick } from './use-own-pick';

export type FoldersListProps = { readonly folders: LargestFolders; readonly pick: OwnPick };

const keyOf = ({ node }: FoldersPage['rows'][number]): string => `${String(node.id.state)}:${String(node.id.index)}`;

// The rule's size and days, both the core's settings.
const ruleArgs = ({ days, minSize }: FoldersPage): TextArgs => ({
  days: { kind: 'count', value: days },
  size: { kind: 'size', value: minSize },
});

// The folders of the home left alone: what to do with them and the rule that lists them, the home's bar, the list's
// tiles, then the rows with their checkbox and menu (Show in Finder, Ignore this item), and Show more while rows
// remain. A ticked folder is picked as a ticked file is, and goes whole after Review.
export const FoldersList = ({ folders: { failed, more, page }, pick }: FoldersListProps): JSX.Element => {
  const menuOf = useLargestRowMenu();

  if (failed) {
    return <p className={styles.state}>{t('ui.screen.largest.unavailable')}</p>;
  }

  if (page === null) {
    return <p className={styles.state}>{t('ui.screen.largest.loading')}</p>;
  }

  if (page.total === 0) {
    return <p className={styles.state}>{t('ui.screen.largest.folders.empty', ruleArgs(page))}</p>;
  }

  return (
    <div className={styles.folders}>
      <div className={styles.lead}>
        <h2 className={styles.heading}>{t('ui.screen.largest.folders.heading')}</h2>
        <p className={styles.note}>{t('ui.screen.largest.folders.rule', ruleArgs(page))}</p>
      </div>
      <FoldersSummary page={page} />
      <Surface elevation={1} padding="none" radius="lg">
        <ul aria-label={t('ui.screen.largest.folders')} className={`${styles.list ?? ''} ${folderRowsClass}`}>
          {page.rows.map((row) => (
            <FolderRow
              checked={pick.ticked(row)}
              key={keyOf(row)}
              menu={menuOf(row.node.id)}
              onToggle={() => {
                pick.toggle(row);
              }}
              row={row}
            />
          ))}
        </ul>
      </Surface>
      {page.rows.length < page.total ? (
        <div className={styles.more}>
          <Button onClick={more}>{t('ui.screen.largest.more')}</Button>
        </div>
      ) : null}
    </div>
  );
};
