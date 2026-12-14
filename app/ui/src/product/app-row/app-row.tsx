import { type JSX, useId, useState } from 'react';

import type { AppSummary } from '../../ipc/bindings.generated';

import { SizeText } from '../../design/data/size-text/size-text';
import { Icon } from '../../design/icons/icon';
import { ChevronDown, ChevronRight, Info } from '../../design/icons/icons';
import { Badge } from '../../design/primitives/badge/badge';
import { Button } from '../../design/primitives/button/button';
import { t, tText } from '../../i18n';
import { honestSize } from '../sizes';
import styles from './app-row.module.css';

export type AppRowProps = {
  // Opens the app's page.
  readonly onOpen: () => void;
  // Opens the app's uninstall; given, every row keeps a column for its button, which an offered row shows.
  readonly onUninstall?: () => void;
  // The "What it takes" breakdown starts open.
  readonly partsOpen?: boolean;
  readonly summary: AppSummary;
};

// One app of the Apps list: its name and version, the core's mark of an app listed more than once (amber on another
// copy, which sits indented under the copy macOS opens), the core's sentence, by how much its data grew, why it is not
// offered when it is not, and on demand what it takes by kind. The name, the lines and the size are the button that
// opens the app's page; after it, an offered row's Uninstall…, outside it.
export const AppRow = ({ onOpen, onUninstall, partsOpen = false, summary }: AppRowProps): JSX.Element => {
  const [open, setOpen] = useState(partsOpen);
  const partsId = useId();
  const { badge, copyOf, grew, name, offer, parts, sizes, version } = summary;

  return (
    <div className={styles.row} data-copy={copyOf === null ? undefined : true} role="listitem">
      <div className={styles.head}>
        <button className={styles.open} onClick={onOpen} type="button">
          <span className={styles.text}>
            <span className={styles.name}>
              {name}
              {version === null ? null : (
                <span className={styles.version}>
                  {t('ui.product.app-row.version', { version: { kind: 'text', value: version } })}
                </span>
              )}
              {badge === null ? null : (
                <span className={styles.badge}>
                  <Badge tone={copyOf === null ? 'neutral' : 'warning'}>{tText(badge)}</Badge>
                </span>
              )}
            </span>
            <span className={styles.line}>{tText(summary.summary)}</span>
            {grew === null ? null : (
              <span className={`${styles.line} ${styles.grew}`}>
                {t('ui.product.app-row.grew', {
                  date: { kind: 'date', value: grew.since },
                  size: { kind: 'size', value: grew.by },
                })}
              </span>
            )}
            {offer.kind === 'not-offered' ? (
              <span className={`${styles.line} ${styles.muted}`}>
                <Icon icon={Info} />
                {tText(offer.text)}
              </span>
            ) : null}
          </span>
          <span className={styles.size}>
            <SizeText {...honestSize(sizes)} />
          </span>
        </button>
        {onUninstall === undefined ? null : (
          <span className={styles.action}>
            {offer.kind === 'offered' ? (
              <Button
                aria-label={t('ui.product.app-row.uninstall-label', { app: { kind: 'text', value: name } })}
                onClick={onUninstall}
                size="small"
              >
                {t('ui.product.app-row.uninstall')}
              </Button>
            ) : null}
          </span>
        )}
      </div>
      <button
        aria-controls={partsId}
        aria-expanded={open}
        className={styles.toggle}
        onClick={() => {
          setOpen(!open);
        }}
        type="button"
      >
        <Icon icon={open ? ChevronDown : ChevronRight} />
        {t('ui.product.app-row.parts')}
      </button>
      {open ? (
        <ul className={styles.parts} id={partsId}>
          {parts.map(({ kind, sizes: partSizes }) => (
            <li className={styles.part} key={kind}>
              <span>{tText({ args: {}, key: `core.apps.part.${kind}` })}</span>
              <SizeText {...honestSize(partSizes)} />
            </li>
          ))}
        </ul>
      ) : null}
    </div>
  );
};
