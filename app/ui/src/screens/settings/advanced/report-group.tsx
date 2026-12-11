import type { JSX } from 'react';

import { Button } from '../../../design/primitives/button/button';
import { t } from '../../../i18n';
import { AdvancedSection } from './advanced-section';
import styles from './advanced.module.css';

// What a report is and the button that opens it: the report's dialog is the caller's.
export const ReportGroup = ({ onOpen }: { readonly onOpen: () => void }): JSX.Element => (
  <AdvancedSection heading={t('ui.screen.settings.advanced.report.heading')}>
    <div className={styles.switchRow}>
      <p className={styles.quiet}>{t('ui.screen.settings.advanced.report.text')}</p>
      <div>
        <Button onClick={onOpen} size="small" variant="secondary">
          {t('ui.screen.settings.advanced.report.save')}
        </Button>
      </div>
    </div>
  </AdvancedSection>
);
