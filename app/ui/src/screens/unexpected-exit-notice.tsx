import { type JSX, useEffect, useState } from 'react';

import { Notice } from '../design/feedback/notice/notice';
import { Button } from '../design/primitives/button/button';
import { t } from '../i18n';
import { getPreviousExit } from '../ipc';
import styles from './app-frame.module.css';
import { ReportDialog } from './settings/advanced/report-dialog';

type ExitNoticeViewProps = { readonly onDismiss: () => void; readonly onSave: () => void };

// The sentence with its two buttons.
export const ExitNoticeView = ({ onDismiss, onSave }: ExitNoticeViewProps): JSX.Element => (
  <div className={styles.exitNotice}>
    <Notice title={t('ui.screen.frame.exit.title')} tone="info">
      {t('ui.screen.frame.exit.text')}
      <div className={styles.exitActions}>
        <Button onClick={onSave} size="small" variant="secondary">
          {t('ui.screen.frame.exit.save')}
        </Button>
        <Button onClick={onDismiss} size="small" variant="ghost">
          {t('ui.screen.frame.exit.dismiss')}
        </Button>
      </div>
    </Notice>
  </div>
);

// After an unexpected exit: asked once when the frame appears (the core answers from what it read at its start, so no
// disk is read), shown above the first screen until dismissed. Nothing is written for it.
export const UnexpectedExitNotice = (): JSX.Element => {
  const [unexpected, setUnexpected] = useState(false);
  const [dismissed, setDismissed] = useState(false);
  const [reportOpen, setReportOpen] = useState(false);

  useEffect(() => {
    let current = true;

    getPreviousExit().then(
      (exit) => {
        if (current) {
          setUnexpected(exit.kind === 'unexpected');
        }
      },
      () => undefined,
    );

    return (): void => {
      current = false;
    };
  }, []);

  return (
    <>
      {unexpected && !dismissed ? (
        <ExitNoticeView
          onDismiss={() => {
            setDismissed(true);
          }}
          onSave={() => {
            setReportOpen(true);
          }}
        />
      ) : null}
      <ReportDialog
        onClose={() => {
          setReportOpen(false);
        }}
        open={reportOpen}
      />
    </>
  );
};
