import { type JSX, type ReactNode, useId } from 'react';

import type { Segment } from '../../design/data/segment';
import type { Insight } from '../../ipc/bindings.generated';

import { SizeText } from '../../design/data/size-text/size-text';
import { UsageBar } from '../../design/data/usage-bar/usage-bar';
import { Icon } from '../../design/icons/icon';
import { type IconShape } from '../../design/icons/icons';
import { Button } from '../../design/primitives/button/button';
import { t, tText } from '../../i18n';
import { formatBytes } from '../../i18n/format-size';
import styles from './insight-card.module.css';

export type InsightCardProps = {
  // Shown in the foot before Details: a screen's own actions and what they are doing.
  readonly actions?: ReactNode;
  // The figures are being read again: they stay, the bar dimmed, until the new ones come.
  readonly busy?: boolean;
  // Under the figures: the command to run, for example.
  readonly children?: ReactNode;
  // Beside the title, in the section's colour.
  readonly icon?: IconShape;
  readonly insight: Insight;
  readonly onDetails: () => void;
  // The id its title takes, for a control under it that the title names (a command's Copy); its own when not given.
  readonly titleId?: string;
};

// The parts with a size as the bar draws them, in the core's order and sizes, the section's colour and a neutral one
// in turn.
const segmentsOf = (insight: Insight): readonly Segment[] =>
  insight.parts
    .filter(({ size }) => size > 0)
    .map((part, index) => ({
      key: part.label.key,
      label: tText(part.label),
      size: formatBytes(part.size),
      tone: index % 2 === 0 ? 'suggestion-tool' : 'disk-own',
      value: part.size,
    }));

// What a module described and does not offer to clean, as a tile: the icon, the title and the summary, the parts as a
// bar, the figures, what is given under them, then the given actions and Details. It is not a category: no checkbox,
// no danger level, no share.
export const InsightCard = ({
  actions,
  busy = false,
  children,
  icon,
  insight,
  onDetails,
  titleId: givenTitleId,
}: InsightCardProps): JSX.Element => {
  const ownTitleId = useId();
  const titleId = givenTitleId ?? ownTitleId;
  const segments = segmentsOf(insight);
  const total = segments.reduce((sum, { value }) => sum + value, 0);

  return (
    <div className={styles.card} data-busy={busy || undefined}>
      <div className={styles.head}>
        {icon === undefined ? null : (
          <span aria-hidden="true" className={styles.icon}>
            <Icon icon={icon} size={20} />
          </span>
        )}
        <div className={styles.words}>
          <h3 className={styles.title} id={titleId}>
            {tText(insight.title)}
          </h3>
          <p className={styles.summary}>{tText(insight.summary)}</p>
        </div>
      </div>
      {total > 0 ? (
        <div className={styles.dims}>
          <UsageBar label={tText(insight.title)} segments={segments} total={total} />
        </div>
      ) : null}
      {insight.figures.length === 0 ? null : (
        <dl aria-busy={busy || undefined} className={styles.figures}>
          {insight.figures.map(({ label, size }) => (
            <div className={styles.figure} key={label.key}>
              <dt>{tText(label)}</dt>
              <dd>
                <SizeText accessibleText={formatBytes(size)} completeness="complete" text={formatBytes(size)} />
              </dd>
            </div>
          ))}
        </dl>
      )}
      {children === undefined ? null : <div className={styles.under}>{children}</div>}
      <div className={styles.actions}>
        {actions}
        <Button aria-describedby={titleId} onClick={onDetails} size="small" variant="ghost">
          {t('ui.insight-card.details')}
        </Button>
      </div>
    </div>
  );
};
