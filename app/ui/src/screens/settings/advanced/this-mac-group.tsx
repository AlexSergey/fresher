import type { JSX } from 'react';

import type { AppInfo, Build, Chip, Diagnostics } from '../../../ipc/bindings.generated';

import { t } from '../../../i18n';
import { AdvancedSection } from './advanced-section';
import styles from './advanced.module.css';
import { Fact } from './fact';

const BUILDS = {
  development: 'ui.screen.settings.advanced.this-mac.build.development',
  release: 'ui.screen.settings.advanced.this-mac.build.release',
  sandbox: 'ui.screen.settings.advanced.this-mac.build.sandbox',
} as const satisfies Record<Build['kind'], string>;

const CHIPS = {
  'apple-silicon': 'ui.screen.settings.advanced.this-mac.chip.apple-silicon',
  intel: 'ui.screen.settings.advanced.this-mac.chip.intel',
} as const satisfies Record<Chip, string>;

// The version and build of Fresher, the macOS version and the chip, and whether the last session ended unexpectedly.
export const ThisMacGroup = ({
  diagnostics,
  info,
}: {
  readonly diagnostics: Diagnostics;
  // `null` until (or unless) the core tells it.
  readonly info: AppInfo | null;
}): JSX.Element => (
  <AdvancedSection heading={t('ui.screen.settings.advanced.this-mac.heading')}>
    {info === null ? null : (
      <Fact name={t('ui.screen.settings.advanced.this-mac.fresher')}>
        {t('ui.app.version', { version: { kind: 'text', value: info.version } })}
        {' · '}
        {t(BUILDS[info.build.kind])}
      </Fact>
    )}
    <Fact name={t('ui.screen.settings.advanced.this-mac.macos')}>
      {diagnostics.macos ?? t('ui.screen.settings.advanced.this-mac.unknown')}
    </Fact>
    <Fact name={t('ui.screen.settings.advanced.this-mac.chip')}>{t(CHIPS[diagnostics.chip])}</Fact>
    {diagnostics.previousExit.kind === 'unexpected' ? (
      <p className={styles.quiet}>{t('ui.screen.settings.advanced.this-mac.unexpected')}</p>
    ) : null}
  </AdvancedSection>
);
