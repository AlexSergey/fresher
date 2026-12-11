import type { JSX } from 'react';

import type { AppInfo, Diagnostics, ModuleInfo } from '../../../ipc/bindings.generated';

import { t } from '../../../i18n';
import { AccessGroup } from './access-group';
import styles from './advanced.module.css';
import { LastScanGroup } from './last-scan-group';
import { ProblemsGroup } from './problems-group';
import { ReportGroup } from './report-group';
import { SessionLogGroup } from './session-log-group';
import { ThisMacGroup } from './this-mac-group';

export type AdvancedViewProps = {
  readonly diagnostics: Diagnostics;
  // `null` until (or unless) the core tells it.
  readonly info: AppInfo | null;
  readonly modules: readonly ModuleInfo[];
  readonly onOpenPermissions: () => void;
  readonly onOpenReport: () => void;
  readonly onRecord: (on: boolean) => void;
  // The session log switch's call is running.
  readonly switching: boolean;
};

// The page's line and its six groups.
export const AdvancedView = ({
  diagnostics,
  info,
  modules,
  onOpenPermissions,
  onOpenReport,
  onRecord,
  switching,
}: AdvancedViewProps): JSX.Element => (
  <div className={styles.page}>
    <p className={styles.about}>{t('ui.screen.settings.advanced.about')}</p>
    <ThisMacGroup diagnostics={diagnostics} info={info} />
    <AccessGroup access={diagnostics.access} modules={modules} onOpenPermissions={onOpenPermissions} />
    <LastScanGroup lastScan={diagnostics.lastScan} />
    <ProblemsGroup recent={diagnostics.problems} />
    <SessionLogGroup log={diagnostics.log} onChange={onRecord} switching={switching} />
    <ReportGroup onOpen={onOpenReport} />
  </div>
);
