import { type JSX, useState } from 'react';

import { ErrorState } from '../../../design/feedback/error-state/error-state';
import { t } from '../../../i18n';
import { useAppInfo } from '../../use-app-info';
import { useModules } from '../../use-modules';
import { AdvancedView } from './advanced-view';
import styles from './advanced.module.css';
import { ReportDialog } from './report-dialog';
import { useDiagnostics } from './use-diagnostics';

type AdvancedGroupProps = {
  readonly onOpenPermissions: () => void;
};

// Settings → Advanced: what Fresher knows about itself, read from the core when the page opens and after the switch.
// The core answers from memory, so opening the page reads no disk.
export const AdvancedGroup = ({ onOpenPermissions }: AdvancedGroupProps): JSX.Element => {
  const { reload, setRecording, state, switching } = useDiagnostics();
  const info = useAppInfo();
  const modules = useModules();
  const [reportOpen, setReportOpen] = useState(false);

  if (state.kind === 'loading') {
    return <p className={styles.about}>{t('ui.screen.settings.advanced.about')}</p>;
  }

  if (state.kind === 'failed') {
    return (
      <ErrorState
        action={{ label: t('ui.screen.settings.advanced.error.retry'), onClick: reload }}
        text={t('ui.screen.settings.advanced.error.text')}
        title={t('ui.screen.settings.advanced.error.title')}
      />
    );
  }

  return (
    <>
      <AdvancedView
        diagnostics={state.diagnostics}
        info={info}
        modules={modules ?? []}
        onOpenPermissions={onOpenPermissions}
        onOpenReport={() => {
          setReportOpen(true);
        }}
        onRecord={setRecording}
        switching={switching}
      />
      <ReportDialog
        onClose={() => {
          setReportOpen(false);
        }}
        open={reportOpen}
      />
    </>
  );
};
