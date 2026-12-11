import { type JSX, useState } from 'react';

import type { ReportPaths, ReportPreview } from '../../../ipc/bindings.generated';

import { useToasts } from '../../../design/feedback/toast/toaster';
import { Dialog } from '../../../design/layout/dialog/dialog';
import { Button } from '../../../design/primitives/button/button';
import { Switch } from '../../../design/primitives/switch/switch';
import { t } from '../../../i18n';
import { failureOf, isReportGone, saveReport } from '../../../ipc';
import styles from './advanced.module.css';
import { useReportPreview } from './use-report-preview';

type ReportDialogViewProps = {
  readonly error: null | string;
  readonly onClose: () => void;
  readonly onPaths: (paths: ReportPaths) => void;
  readonly onSave: () => void;
  readonly open: boolean;
  readonly paths: ReportPaths;
  // `null` while the text is being prepared.
  readonly preview: null | ReportPreview;
  readonly saving: boolean;
};

// The dialog itself: the switch, a failure line and the text in a scrolling monospace block.
export const ReportDialogView = ({
  error,
  onClose,
  onPaths,
  onSave,
  open,
  paths,
  preview,
  saving,
}: ReportDialogViewProps): JSX.Element => (
  <Dialog
    closeLabel={t('ui.screen.frame.close')}
    footer={
      <>
        <Button onClick={onClose} variant="secondary">
          {t('ui.confirm.cancel')}
        </Button>
        <Button disabled={preview === null || saving} onClick={onSave} variant="primary">
          {t('ui.screen.settings.advanced.report.dialog.save')}
        </Button>
      </>
    }
    onClose={onClose}
    open={open}
    size="large"
    title={t('ui.screen.settings.advanced.report.dialog.title')}
  >
    <div className={styles.reportBody}>
      <div className={styles.switchRow}>
        <Switch
          checked={paths === 'in-home'}
          label={t('ui.screen.settings.advanced.report.dialog.paths')}
          onChange={(on) => {
            onPaths(on ? 'in-home' : 'left-out');
          }}
        />
        <p className={styles.quiet}>{t('ui.screen.settings.advanced.report.dialog.paths-hint')}</p>
      </div>
      {error === null ? null : (
        <p className={styles.reportError} role="alert">
          {error}
        </p>
      )}
      <pre
        aria-label={t('ui.screen.settings.advanced.report.dialog.text')}
        className={styles.reportText}
        role="region"
        // eslint-disable-next-line jsx-a11y-x/no-noninteractive-tabindex -- a long text is scrolled with the keyboard
        tabIndex={0}
      >
        {preview === null ? t('ui.screen.settings.advanced.report.dialog.preparing') : preview.text}
      </pre>
    </div>
  </Dialog>
);

type ReportDialogProps = {
  readonly onClose: () => void;
  readonly open: boolean;
};

// "Your report": the whole text the user would send, with the switch that adds the paths of their home folder. The
// text is the core's; Save asks the core to write the text of the id on screen, after the user picks where.
const ReportSession = ({ onClose, open }: ReportDialogProps): JSX.Element => {
  const { choose, error, fail, paths, preview, refresh } = useReportPreview(open);
  const { show } = useToasts();
  const [saving, setSaving] = useState(false);

  const save = (): void => {
    if (preview === null) {
      return;
    }

    setSaving(true);
    saveReport(preview.id)
      .then(
        (saved) => {
          if (saved === 'saved') {
            show({ text: t('ui.screen.settings.advanced.report.saved'), tone: 'success' });
            onClose();
          }
        },
        (failed: unknown) => {
          fail(failed);

          const failure = failureOf(failed);

          if (failure.kind === 'refused' && isReportGone(failure.refusal)) {
            refresh();
          }
        },
      )
      .finally(() => {
        setSaving(false);
      });
  };

  return (
    <ReportDialogView
      error={error}
      onClose={onClose}
      onPaths={choose}
      onSave={save}
      open={open}
      paths={paths}
      preview={preview}
      saving={saving}
    />
  );
};

// Each opening starts a session of its own, so the dialog never shows the text of the one before.
export const ReportDialog = ({ onClose, open }: ReportDialogProps): JSX.Element => {
  const [openings, setOpenings] = useState(0);
  const [wasOpen, setWasOpen] = useState(false);

  if (open !== wasOpen) {
    setWasOpen(open);

    if (open) {
      setOpenings(openings + 1);
    }
  }

  return <ReportSession key={openings} onClose={onClose} open={open} />;
};
