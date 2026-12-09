import { type JSX, useId } from 'react';

import type { Insight, Text } from '../../ipc/bindings.generated';

import { SizeText } from '../../design/data/size-text/size-text';
import { Icon } from '../../design/icons/icon';
import {
  ArrowRight,
  Download,
  HardDrive,
  type IconShape,
  Images,
  Mail,
  MemoryStick,
  MessageSquare,
} from '../../design/icons/icons';
import { t, tText } from '../../i18n';
import { formatBytes } from '../../i18n/format-size';
import { useCore } from '../../state/store';
import styles from './holder-tiles.module.css';

// The icon of each holder the core describes, by its identity; any other holder takes the disk's.
const ICONS: Readonly<Record<string, IconShape>> = {
  mail: Mail,
  'messages-attachments': MessageSquare,
  'pending-update': Download,
  'photos-library': Images,
  swap: MemoryStick,
};

// A holder with the place where it is freed; the core always gives one.
type Holder = Insight & { readonly place: Text };

// One holder as a tile: its icon in the section's colour, its title over its summary, the size it takes big, then
// "Where:" and the place where it is freed, on the section's tint. Nothing on it removes anything.
const HolderTile = ({ insight }: { readonly insight: Holder }): JSX.Element => {
  const titleId = useId();
  const size = formatBytes(insight.size);

  return (
    <li aria-labelledby={titleId} className={styles.tile} data-holder={insight.identity}>
      <div className={styles.head}>
        <span aria-hidden="true" className={styles.icon}>
          <Icon icon={ICONS[insight.identity] ?? HardDrive} size={20} />
        </span>
        <div className={styles.words}>
          <h3 className={styles.title} id={titleId}>
            {tText(insight.title)}
          </h3>
          <p className={styles.summary}>{tText(insight.summary)}</p>
        </div>
      </div>
      <span className={styles.size}>
        <SizeText accessibleText={size} completeness="complete" size="title-3" text={size} />
      </span>
      <p className={styles.place}>
        <Icon icon={ArrowRight} />
        <span>
          <span className={styles.where}>{t('ui.suggestions.holder.where')}</span> {tText(insight.place)}
        </span>
      </p>
    </li>
  );
};

const isHolder = (insight: Insight): insight is Holder => insight.section === 'holder' && insight.place !== undefined;

export type HolderListProps = {
  // The holders with the module that described each, in the order they are drawn.
  readonly holders: readonly { readonly insight: Insight; readonly module: string }[];
};

// The holders' tiles in two columns, the last tile across both when it is alone on its row; a holder without its place
// is not drawn. Nothing when there is no holder.
export const HolderList = ({ holders }: HolderListProps): JSX.Element | null => {
  const drawn = holders.flatMap(({ insight, module }) => (isHolder(insight) ? [{ insight, module }] : []));

  if (drawn.length === 0) {
    return null;
  }

  return (
    <div className={styles.frame}>
      <ul className={styles.grid}>
        {drawn.map(({ insight, module }) => (
          <HolderTile insight={insight} key={`${module}/${insight.identity}`} />
        ))}
      </ul>
    </div>
  );
};

// "Your data and the system": one tile per holder the last scan described, the modules' and the system's (the core's
// own entry), in their order, of the modules the user sees. Nothing in it can be ticked.
export const HolderTiles = (): JSX.Element | null => {
  const finished = useCore((state) => state.modules);
  const overview = useCore((state) => state.overview);
  const hidden = (overview?.hiddenModules ?? []).map(({ module }) => module);
  const holders = finished
    .filter(({ module }) => !hidden.includes(module))
    .flatMap(({ insights, module }) =>
      insights.filter(({ section }) => section === 'holder').map((insight) => ({ insight, module })),
    );

  return <HolderList holders={holders} />;
};
