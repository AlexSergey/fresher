import { type JSX, type ReactNode, type Ref, useId, useRef } from 'react';

import type { Sizes } from '../../ipc/bindings.generated';

import { SizeText, type SizeTextProps } from '../../design/data/size-text/size-text';
import { Icon } from '../../design/icons/icon';
import { ChevronRight } from '../../design/icons/icons';
import { t } from '../../i18n';
import { honestSize } from '../../product/sizes';
import styles from './fold-toggle.module.css';

export type FoldToggleProps = {
  // The folded lines, in the section's own shape; in the page only while unfolded.
  readonly children: ReactNode;
  // How many lines are folded.
  readonly count: number;
  // The threshold the core used, told when no line of the section is in view; `null` when one is.
  readonly nothingFrom: null | number;
  // The size is a lower bound only because some folded lines are not listed: no other reason is given for it.
  readonly onlyUnlisted?: boolean;
  readonly onToggle: () => void;
  readonly open: boolean;
  readonly ref?: Ref<HTMLButtonElement>;
  // What the folded lines take together. Not told when no byte is known to add, as when a line in view holds them all.
  readonly sizes: Sizes;
};

// The size on the row. The core's reason of a lower bound is that files could not be read: it is left out when the size
// is one only because some lines are not listed.
const sizeOf = (sizes: Sizes, onlyUnlisted: boolean): SizeTextProps => {
  const size = honestSize(sizes);

  return onlyUnlisted && size.completeness === 'partial'
    ? { accessibleText: size.accessibleText, completeness: 'partial', text: size.text }
    : size;
};

// The small lines of a section, and those past the fifth, behind one row: "Show 12 more · 340 MB", then "Show less"
// with the lines under it. Over it, when no line is in view, that nothing in the section is large. Nothing when no
// line is folded. Folding the focused line moves the focus to the row.
export const FoldToggle = ({
  children,
  count,
  nothingFrom,
  onlyUnlisted = false,
  onToggle,
  open,
  ref,
  sizes,
}: FoldToggleProps): JSX.Element | null => {
  const linesId = useId();
  const linesRef = useRef<HTMLDivElement>(null);

  if (count === 0) {
    return null;
  }

  return (
    <div className={styles.fold}>
      {nothingFrom === null ? null : (
        <p className={styles.none}>{t('ui.suggestions.fold.none', { size: { kind: 'size', value: nothingFrom } })}</p>
      )}
      <button
        aria-controls={linesId}
        aria-expanded={open}
        className={styles.toggle}
        onClick={(event) => {
          if (linesRef.current?.contains(document.activeElement) === true) {
            event.currentTarget.focus();
          }
          onToggle();
        }}
        ref={ref}
        type="button"
      >
        <span className={styles.chevron}>
          <Icon icon={ChevronRight} />
        </span>
        {open ? (
          t('ui.suggestions.fold.less')
        ) : (
          <span>
            {t('ui.suggestions.fold.more', { count: { kind: 'count', value: count } })}
            {sizes.allocated === 0 ? null : (
              <>
                {' · '}
                <SizeText {...sizeOf(sizes, onlyUnlisted)} />
              </>
            )}
          </span>
        )}
      </button>
      <div className={styles.lines} hidden={!open} id={linesId} ref={linesRef}>
        {open ? children : null}
      </div>
    </div>
  );
};
