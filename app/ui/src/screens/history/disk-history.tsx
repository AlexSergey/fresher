import type { JSX } from 'react';

import { EmptyState } from '../../design/feedback/empty-state/empty-state';
import { Notice } from '../../design/feedback/notice/notice';
import { History as HistoryIcon } from '../../design/icons/icons';
import { t } from '../../i18n';
import { CategoryTiles } from './category-tiles';
import { CompareScans } from './compare-scans';
import { DiskCard } from './disk-card';
import styles from './disk-history.module.css';
import { Findings } from './findings';
import { useHistory } from './use-history';

// The tab "Disk over time": the history of scans as the core tells it. A history that cannot be read shows only the
// notice; no scan, only the empty state; each section is absent when it has nothing to say.
export const DiskHistory = (): JSX.Element | null => {
  const { choose, comparing, comparison, history, pair } = useHistory();

  if (history === null) {
    return null;
  }

  if (history.problem !== null) {
    return (
      <Notice title={t('ui.screen.history.problem.title')} tone="warning">
        {t(history.problem === 'newer' ? 'ui.screen.history.problem.newer' : 'ui.screen.history.problem.unreadable')}
      </Notice>
    );
  }

  if (history.scans.length === 0) {
    return (
      <EmptyState
        icon={HistoryIcon}
        text={t('ui.screen.history.empty.text')}
        title={t('ui.screen.history.empty.title')}
      />
    );
  }

  return (
    <div className={styles.content}>
      <DiskCard history={history} />
      <Findings findings={history.findings} />
      <CategoryTiles history={history} />
      {pair === null ? null : (
        <CompareScans busy={comparing} comparison={comparison} onChoose={choose} pair={pair} scans={history.scans} />
      )}
    </div>
  );
};
