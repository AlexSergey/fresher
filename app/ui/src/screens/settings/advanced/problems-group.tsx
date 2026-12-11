import type { JSX } from 'react';

import type { ProblemKind, RecentProblem, RecentProblems } from '../../../ipc/bindings.generated';

import { t } from '../../../i18n';
import { ProblemText } from '../../../product/problem-text/problem-text';
import { AdvancedSection } from './advanced-section';
import styles from './advanced.module.css';
import { timeText } from './time-text';

// The problem's code, written as the report writes it.
const codeOf = (kind: ProblemKind): string => {
  switch (kind.kind) {
    case 'cleanup-failed':
      return `cleanup-failed (${kind.failure}, ${kind.count} ${kind.count === 1 ? 'item' : 'items'})`;
    case 'module-failed':
      return `module-failed (${kind.module})`;
    case 'scan-stopped':
      return 'scan-stopped';
  }
};

// Each problem with a key of its time and code, numbered when two of the same code come in the same second.
const keyed = (
  problems: readonly RecentProblem[],
): readonly { readonly key: string; readonly problem: RecentProblem }[] => {
  const seen = new Map<string, number>();

  return problems.map((problem) => {
    const base = `${problem.at}/${codeOf(problem.kind)}`;
    const count = (seen.get(base) ?? 0) + 1;
    seen.set(base, count);

    return { key: `${base}/${count}`, problem };
  });
};

const Problem = ({ problem }: { readonly problem: RecentProblem }): JSX.Element => (
  <li className={styles.problem}>
    <span className={styles.problemTime}>{timeText(problem.at)}</span>
    <ProblemText text={problem.text} />
    <code className={styles.code}>{codeOf(problem.kind)}</code>
  </li>
);

// The problems of this session, each with its time, its text and its code; the line for none, and for the older
// ones that are not shown.
export const ProblemsGroup = ({ recent }: { readonly recent: RecentProblems }): JSX.Element => (
  <AdvancedSection heading={t('ui.screen.settings.advanced.problems.heading')}>
    {recent.problems.length === 0 ? (
      <p className={styles.quiet}>{t('ui.screen.settings.advanced.problems.none')}</p>
    ) : (
      <ul className={styles.problems}>
        {keyed(recent.problems).map(({ key, problem }) => (
          <Problem key={key} problem={problem} />
        ))}
      </ul>
    )}
    {recent.dropped === 0 ? null : (
      <p className={styles.quiet}>
        {t('ui.screen.settings.advanced.problems.dropped', { count: { kind: 'count', value: recent.dropped } })}
      </p>
    )}
  </AdvancedSection>
);
