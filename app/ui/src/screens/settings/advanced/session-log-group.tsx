import type { JSX } from 'react';

import type { SessionLogState } from '../../../ipc/bindings.generated';

import { Switch } from '../../../design/primitives/switch/switch';
import { t } from '../../../i18n';
import { AdvancedSection } from './advanced-section';
import styles from './advanced.module.css';

type SessionLogGroupProps = {
  readonly log: SessionLogState;
  readonly onChange: (on: boolean) => void;
  // The switch's call is running: the switch waits for its answer.
  readonly switching: boolean;
};

// The switch that records the log to a file, what it writes, and how many lines the log holds.
export const SessionLogGroup = ({ log, onChange, switching }: SessionLogGroupProps): JSX.Element => (
  <AdvancedSection heading={t('ui.screen.settings.advanced.log.heading')}>
    <div className={styles.switchRow}>
      <Switch
        checked={log.recording}
        disabled={switching}
        label={t('ui.screen.settings.advanced.log.switch')}
        onChange={onChange}
      />
      <p className={styles.quiet}>{t('ui.screen.settings.advanced.log.description')}</p>
      <p className={styles.quiet}>
        {t('ui.screen.settings.advanced.log.lines', { count: { kind: 'count', value: log.lines } })}
      </p>
    </div>
  </AdvancedSection>
);
