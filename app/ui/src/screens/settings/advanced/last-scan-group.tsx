import type { JSX } from 'react';

import type { FullScanReason, LastScan, ScanKind, ScanOutcome, ScanPhases } from '../../../ipc/bindings.generated';

import { UsageBar } from '../../../design/data/usage-bar/usage-bar';
import { Tile } from '../../../design/layout/tile/tile';
import { t, tText } from '../../../i18n';
import { AdvancedSection } from './advanced-section';
import styles from './advanced.module.css';
import { Fact } from './fact';
import { timeText } from './time-text';

const FALLBACKS = {
  'asked-by-user': 'ui.screen.settings.advanced.last-scan.fallback.asked-by-user',
  'broken-cache': 'ui.screen.settings.advanced.last-scan.fallback.broken-cache',
  'check-failed': 'ui.screen.settings.advanced.last-scan.fallback.check-failed',
  'journal-gap': 'ui.screen.settings.advanced.last-scan.fallback.journal-gap',
  'no-cache': 'ui.screen.settings.advanced.last-scan.fallback.no-cache',
  'other-avoid-list': 'ui.screen.settings.advanced.last-scan.fallback.other-avoid-list',
  'other-fingerprint': 'ui.screen.settings.advanced.last-scan.fallback.other-fingerprint',
  'other-roots': 'ui.screen.settings.advanced.last-scan.fallback.other-roots',
  'other-volume': 'ui.screen.settings.advanced.last-scan.fallback.other-volume',
  'too-many-changes': 'ui.screen.settings.advanced.last-scan.fallback.too-many-changes',
} as const;

// The reason's kind only, as a fixed phrase: a reason may carry a path, which the page never shows.
const fallbackText = (reason: FullScanReason): string =>
  t(FALLBACKS[typeof reason === 'string' ? reason : (Object.keys(reason)[0] as keyof typeof FALLBACKS)]);

const outcomeText = (outcome: ScanOutcome): string => {
  switch (outcome.kind) {
    case 'completed':
      return t('ui.screen.settings.advanced.last-scan.outcome.completed');
    case 'failed':
      return t('ui.screen.settings.advanced.last-scan.outcome.failure', {
        reason: { kind: 'text', value: tText(outcome.reason) },
      });
    case 'partial':
      return t('ui.screen.settings.advanced.last-scan.outcome.partial');
    case 'stopped':
      return t('ui.screen.settings.advanced.last-scan.outcome.stopped');
  }
};

const kindText = (kind: ScanKind): string =>
  kind.kind === 'full'
    ? t('ui.screen.settings.advanced.last-scan.kind.full')
    : t('ui.screen.settings.advanced.last-scan.kind.rescan', {
        count: { kind: 'count', value: kind.changedFolders },
      });

const count = (value: number): { readonly kind: 'count'; readonly value: number } => ({ kind: 'count', value });

const secondsText = (milliseconds: number): string =>
  t('ui.screen.settings.advanced.last-scan.seconds', {
    seconds: { kind: 'text', value: (milliseconds / 1000).toFixed(1) },
  });

const PHASES = [
  ['access', 'ui.screen.settings.advanced.last-scan.phase.access'],
  ['walk', 'ui.screen.settings.advanced.last-scan.phase.walk'],
  ['modules', 'ui.screen.settings.advanced.last-scan.phase.modules'],
  ['commit', 'ui.screen.settings.advanced.last-scan.phase.commit'],
  ['total', 'ui.screen.settings.advanced.last-scan.phase.total'],
] as const;

// The phase timings as a row of small tiles with the walk's share of the whole as a thin bar under them.
const PhaseTiles = ({ phases }: { readonly phases: ScanPhases }): JSX.Element => (
  <div className={styles.block}>
    <ul aria-label={t('ui.screen.settings.advanced.last-scan.phases')} className={styles.tiles}>
      {PHASES.map(([phase, name]) => (
        <Tile as="li" key={phase}>
          <span className={styles.tileName}>{t(name)}</span>
          <span className={styles.tileValue}>{secondsText(phases[phase])}</span>
        </Tile>
      ))}
    </ul>
    <UsageBar
      label={t('ui.screen.settings.advanced.last-scan.share')}
      segments={[
        {
          key: 'walk',
          label: t('ui.screen.settings.advanced.last-scan.phase.walk'),
          size: secondsText(phases.walk),
          tone: 'your-folders',
          value: phases.walk,
        },
        {
          key: 'rest',
          label: t('ui.screen.settings.advanced.last-scan.rest'),
          size: secondsText(Math.max(phases.total - phases.walk, 0)),
          tone: 'disk-own',
          value: Math.max(phases.total - phases.walk, 0),
        },
      ]}
      total={phases.total}
    />
  </div>
);

// When the last scan finished, its kind and outcome, what it read and how long each phase took; or that there was
// none in this session.
export const LastScanGroup = ({ lastScan }: { readonly lastScan: LastScan | null }): JSX.Element => (
  <AdvancedSection heading={t('ui.screen.settings.advanced.last-scan.heading')}>
    {lastScan === null ? (
      <p className={styles.quiet}>{t('ui.screen.settings.advanced.last-scan.none')}</p>
    ) : (
      <>
        <Fact name={t('ui.screen.settings.advanced.last-scan.when')}>{timeText(lastScan.finished)}</Fact>
        <Fact name={kindText(lastScan.kind)}>{outcomeText(lastScan.outcome)}</Fact>
        {lastScan.stats.fallback === null ? null : (
          <Fact name={t('ui.screen.settings.advanced.last-scan.fallback')}>
            {fallbackText(lastScan.stats.fallback)}
          </Fact>
        )}
        <Fact name={t('ui.screen.settings.advanced.last-scan.entries')}>
          {t('ui.screen.settings.advanced.last-scan.number', { count: count(lastScan.stats.entries) })}
        </Fact>
        <Fact name={t('ui.screen.settings.advanced.last-scan.unreadable')}>
          {t('ui.screen.settings.advanced.last-scan.number', { count: count(lastScan.stats.unreadable) })}
        </Fact>
        <Fact name={t('ui.screen.settings.advanced.last-scan.findings')}>
          {t('ui.screen.settings.advanced.last-scan.number', { count: count(lastScan.stats.findings) })}
        </Fact>
        <PhaseTiles phases={lastScan.stats.phases} />
      </>
    )}
  </AdvancedSection>
);
