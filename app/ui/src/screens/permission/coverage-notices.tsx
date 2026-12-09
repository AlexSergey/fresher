import { type JSX, useEffect } from 'react';

import { t, tText } from '../../i18n';
import { accessOf, type NotSeen, notSeen, unexplainedFolders } from '../../state/access';
import { requestSettings } from '../../state/connect';
import { useCoreStore } from '../../state/store';
import { idOf, isOptIn } from './capability-id';
import { CoverageNotice } from './coverage-notice';
import styles from './coverage-notices.module.css';
import { useAccessStatus, useCoverage } from './use-access';

// One capability the last scan could not use, as a notice (or a step on Suggestions) draws it.
export type CoverageStep = {
  // The capability's state now; the scan recorded `entry.access`.
  readonly current: NotSeen['access'];
  readonly entry: NotSeen;
  // The core's id of the capability (`core.access.<id>`).
  readonly id: string;
};

// The capabilities the last scan could not use, in the core's order: every one but a tool's (it has no texts) and one
// the scan recorded as not needed on this Mac, as the core counts Suggestions' steps. None before a scan or while one
// runs. The opt-ins among them ask for the settings, to show whether their switch is on.
export const useCoverageSteps = (): readonly CoverageStep[] => {
  const store = useCoreStore();
  const status = useAccessStatus();
  const coverage = useCoverage();
  const steps = notSeen(coverage).flatMap((entry) => {
    const id = idOf(entry.capability);

    return id === null || entry.access === 'not-applicable'
      ? []
      : [{ current: accessOf(status, entry.capability) ?? entry.access, entry, id }];
  });
  const optIn = steps.some(({ entry }) => isOptIn(entry.capability));

  useEffect(() => {
    if (optIn) {
      requestSettings(store);
    }
  }, [optIn, store]);

  return steps;
};

// "Some folders were not scanned": the notices next to the result a missing permission limits, one per capability the
// scan could not use, then a line for the folders no permission opens. Nothing before a scan or for a complete
// coverage. A polite live region announces what appears after a scan.
export const CoverageNotices = (): JSX.Element => {
  const entries = useCoverageSteps();
  const unexplained = unexplainedFolders(useCoverage());

  return (
    <div aria-live="polite" className={styles.notices}>
      {entries.length > 0 || unexplained > 0 ? <h2 className={styles.title}>{t('ui.coverage.title')}</h2> : null}
      {entries.map(({ current, entry, id }) => (
        <section aria-label={tText({ args: {}, key: `core.access.${id}.name` })} key={id}>
          <CoverageNotice current={current} entry={entry} id={id} />
        </section>
      ))}
      {unexplained > 0 ? (
        <p className={styles.line}>{t('ui.coverage.unexplained', { count: { kind: 'count', value: unexplained } })}</p>
      ) : null}
    </div>
  );
};
