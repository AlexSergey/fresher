import { type JSX, type ReactNode, useId } from 'react';

import type { SuggestionTotal } from '../../ipc/bindings.generated';

import { SizeText } from '../../design/data/size-text/size-text';
import { Icon } from '../../design/icons/icon';
import { t } from '../../i18n';
import { honestSize } from '../../product/sizes';
import styles from './section.module.css';
import { SECTIONS } from './sections';

export type SectionProps = {
  // The section's lines, as the core draws them.
  readonly children?: ReactNode;
  // What the core counted in the section: its lines and their size.
  readonly total: SuggestionTotal;
};

// One section of Suggestions: its icon in the section's colour, its title, "· its line" and its size at the end, then
// its lines. A section whose lines are all small has no size. The section's colour, tint and border are set for what it holds. A section with no line draws nothing.
export const Section = ({ children, total }: SectionProps): JSX.Element | null => {
  const headingId = useId();

  if (total.lines === 0) {
    return null;
  }

  const look = SECTIONS[total.section];

  return (
    <section aria-labelledby={headingId} className={styles.section} data-section={total.section}>
      <div className={styles.head}>
        <span aria-hidden="true" className={styles.icon}>
          <Icon icon={look.icon} />
        </span>
        <h2 className={styles.title} id={headingId}>
          {t(look.title)}
        </h2>
        <span className={styles.line}>
          {t('ui.screen.scan.group-line', { line: { kind: 'text', value: t(look.line) } })}
        </span>
        {total.notable === 0 ? null : (
          <span className={styles.size}>
            <SizeText {...honestSize(total.sizes)} />
          </span>
        )}
      </div>
      {children}
    </section>
  );
};
