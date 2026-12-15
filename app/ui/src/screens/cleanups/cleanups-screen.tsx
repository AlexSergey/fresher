import type { JSX } from 'react';

import { PageHeader } from '../../design/layout/page-header/page-header';
import { Tabs } from '../../design/layout/tabs/tabs';
import { Toolbar } from '../../design/layout/toolbar/toolbar';
import { t } from '../../i18n';
import { RecoveryHelp } from '../../product/recovery-help/recovery-help';
import { type HistoryTab, useHistoryTab, useNavigation } from '../../state/navigation';
import { DiskHistory } from '../history/disk-history';
import { CleanupsList } from './cleanups-list';
import styles from './cleanups-screen.module.css';

// History: how the disk changed over the scans, and what Fresher removed, on two tabs. The tab is in the navigation, so
// Back and the sidebar behave; only the tab shown reads its data.
export const CleanupsScreen = (): JSX.Element => {
  const { navigate } = useNavigation();
  const tab = useHistoryTab();

  return (
    <>
      <Toolbar actions={<RecoveryHelp />} />
      <PageHeader subtitle={t('ui.screen.cleanups.subtitle')} title={t('ui.screen.frame.nav.cleanups')} />
      <div className={styles.tabs}>
        <Tabs<HistoryTab>
          label={t('ui.screen.history.tabs')}
          onChange={(next) => {
            navigate({ kind: 'cleanups', tab: next });
          }}
          tabs={[
            { label: t('ui.screen.history.tab.disk'), value: 'disk' },
            { label: t('ui.screen.history.tab.cleanups'), value: 'cleanups' },
          ]}
          value={tab}
        >
          {tab === 'disk' ? <DiskHistory /> : <CleanupsList />}
        </Tabs>
      </div>
    </>
  );
};
