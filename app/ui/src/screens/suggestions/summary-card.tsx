import { type CSSProperties, type JSX, useState } from 'react';

import type { Segment } from '../../design/data/segment';
import type { SuggestionSection, SuggestionsTotal, SuggestionTotal } from '../../ipc/bindings.generated';

import { type RingLook, StorageRing } from '../../design/data/storage-ring/storage-ring';
import { t } from '../../i18n';
import { sizeLabel } from '../../product/sizes';
import { SECTIONS } from './sections';
import styles from './summary-card.module.css';

export type SummaryCardProps = {
  // A legend row was pressed: open its section.
  readonly onOpen: (section: SuggestionSection) => void;
  // `Overview.suggestionsTotal`: every section together, as the core adds them.
  readonly total: SuggestionsTotal;
  // `Overview.suggestions`: the sections with a line, in the core's order.
  readonly totals: readonly SuggestionTotal[];
};

// A section's part of the ring and its row in the legend.
type SectionSegment = Segment & { readonly key: SuggestionSection };

// The disk card's ring: a gap of 3 and a least arc of 6 units of its 465-unit circle, square ends, no glow.
const UNIT = 360 / 465;
const LOOK: RingLook = { caps: 'butt', gap: 3 * UNIT, glow: false, minSweep: 6 * UNIT };
const DIAMETER = 176;
const THICKNESS = 16;

// A line with the size in it: the size in its own span so it can be drawn big; a line that does not hold the size as
// written is shown plain.
const WithSize = ({ line, size }: { readonly line: string; readonly size: string }): JSX.Element => {
  const at = line.indexOf(size);

  if (at < 0) {
    return <span className={styles.caption}>{line}</span>;
  }

  return (
    <>
      {at > 0 ? <span className={styles.caption}>{line.slice(0, at).trim()}</span> : null}
      <span className={styles.size} data-numeric style={{ '--count-chars': size.length } as CSSProperties}>
        {size}
      </span>
      {at + size.length < line.length ? (
        <span className={styles.caption}>{line.slice(at + size.length).trim()}</span>
      ) : null}
    </>
  );
};

// The title, how many lines are worth a look or that only small things are left, and the line under it.
const Heading = ({ notable }: { readonly notable: number }): JSX.Element => (
  <div className={styles.heading}>
    <p className={styles.title}>
      {notable === 0
        ? t('ui.screen.suggestions.summary.small')
        : t('ui.screen.suggestions.summary.title', { count: { kind: 'count', value: notable } })}
    </p>
    <p className={styles.text}>{t('ui.screen.suggestions.summary.text')}</p>
  </div>
);

// What Suggestions holds at a glance: a ring split by section with what they take in its centre ("82.8 GB yours to
// decide"), how many lines are worth a look and that none of it is removed on its own, and a legend of the sections
// (colour, its tab's name, size), each row a button that opens its section; a legend row and its arc highlight each
// other, the pointer before the focus. A section whose lines are all small is not in it. One section needs no ring: the
// size, the title and the line on one row; only small things have no size. No section, nothing.
export const SummaryCard = ({ onOpen, total, totals }: SummaryCardProps): JSX.Element | null => {
  const [pointed, setPointed] = useState<null | SuggestionSection>(null);
  const [focused, setFocused] = useState<null | SuggestionSection>(null);
  const highlighted = pointed ?? focused;
  const shown = totals.filter(({ notable }) => notable > 0);
  const size = sizeLabel(total.sizes);

  if (total.lines === 0) {
    return null;
  }

  if (shown.length <= 1) {
    return (
      <section aria-label={t('ui.screen.suggestions.summary.label')} className={styles.card} data-single="">
        {shown.length === 0 ? null : (
          <span className={styles.single} data-numeric>
            {size}
          </span>
        )}
        <Heading notable={total.notable} />
      </section>
    );
  }

  const segments: readonly SectionSegment[] = shown.map(({ section, sizes }) => ({
    key: section,
    label: t(SECTIONS[section].tab),
    size: sizeLabel(sizes),
    tone: SECTIONS[section].tone,
    value: sizes.allocated,
  }));
  const highlight = (key: null | string): void => {
    setPointed(shown.find(({ section }) => section === key)?.section ?? null);
  };

  return (
    <section aria-label={t('ui.screen.suggestions.summary.label')} className={styles.card}>
      <div className={styles.ring} style={{ '--ring-pad': `${String(THICKNESS / 2)}px` } as CSSProperties}>
        <StorageRing
          highlighted={highlighted}
          label={t('ui.screen.suggestions.summary.label')}
          look={LOOK}
          onHighlight={highlight}
          segments={segments}
          size={DIAMETER - THICKNESS}
          state="done"
          thickness={THICKNESS}
          total={total.sizes.allocated}
        >
          <div className={styles.centre}>
            <WithSize
              line={t('ui.screen.suggestions.summary.centre', { size: { kind: 'text', value: size } })}
              size={size}
            />
          </div>
        </StorageRing>
      </div>
      <div className={styles.side}>
        <Heading notable={total.notable} />
        <ul
          aria-label={t('ui.screen.suggestions.summary.legend')}
          className={styles.legend}
          style={{ '--legend-rows': Math.ceil(segments.length / 2) } as CSSProperties}
        >
          {segments.map((segment) => (
            <li key={segment.key}>
              <button
                aria-label={`${segment.label} ${segment.size}`}
                className={styles.row}
                data-highlighted={highlighted === segment.key ? '' : undefined}
                data-key={segment.key}
                onBlur={() => {
                  setFocused(null);
                }}
                onClick={() => {
                  onOpen(segment.key);
                }}
                onFocus={() => {
                  setFocused(segment.key);
                }}
                onPointerEnter={() => {
                  setPointed(segment.key);
                }}
                onPointerLeave={() => {
                  setPointed(null);
                }}
                type="button"
              >
                <span aria-hidden="true" className={styles.swatch} data-tone={segment.tone} />
                <span className={styles.name}>{segment.label}</span>{' '}
                <b className={styles.amount} data-numeric>
                  {segment.size}
                </b>
              </button>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
};
