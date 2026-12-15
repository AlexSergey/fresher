import type { JSX } from 'react';

import type { HistoryFinding } from '../../ipc/bindings.generated';

import { SectionSeparator } from '../../design/layout/section-separator/section-separator';
import { t } from '../../i18n';
import { FindingTile } from './finding-tile';
import styles from './findings.module.css';

export type FindingsProps = { readonly findings: readonly HistoryFinding[] };

const keyOf = ({ subject }: HistoryFinding): string => (subject.kind === 'category' ? subject.category : subject.name);

// "Look at what keeps growing": a tile per finding, in the core's order; nothing, not even the heading, without one.
export const Findings = ({ findings }: FindingsProps): JSX.Element | null => {
  if (findings.length === 0) {
    return null;
  }

  return (
    <section aria-label={t('ui.screen.history.findings')} className={styles.section}>
      <SectionSeparator label={t('ui.screen.history.findings')} />
      <p className={styles.text}>{t('ui.screen.history.findings.text')}</p>
      {/* eslint-disable-next-line jsx-a11y-x/no-redundant-roles -- WebKit drops the role of a list without markers */}
      <ul className={styles.grid} role="list">
        {findings.map((finding, index) => (
          <li className={styles.cell} key={`${finding.subject.kind}-${keyOf(finding)}-${String(index)}`}>
            <FindingTile finding={finding} />
          </li>
        ))}
      </ul>
    </section>
  );
};
