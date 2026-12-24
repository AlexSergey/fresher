import { type JSX, useId } from 'react';

import type { Segment } from '../../design/data/segment';
import type { Overview } from '../../ipc/bindings.generated';

import { UsageBar } from '../../design/data/usage-bar/usage-bar';
import { Icon } from '../../design/icons/icon';
import { Lightbulb } from '../../design/icons/icons';
import { SectionSeparator } from '../../design/layout/section-separator/section-separator';
import { Tile } from '../../design/layout/tile/tile';
import { Button } from '../../design/primitives/button/button';
import { t } from '../../i18n';
import { sizeLabel } from '../../product/sizes';
import { useNavigation } from '../../state/navigation';
import { SECTIONS } from '../suggestions/sections';
import styles from './suggestions-tile.module.css';

export type SuggestionsTileProps = {
  // `Overview.suggestions` and `Overview.suggestionsTotal`: what the core counted, never summed here.
  readonly suggestions: Overview['suggestions'];
  readonly total: Overview['suggestionsTotal'];
};

// What Clean up cannot tick, in one tile after its groups: how many suggestions are worth a look (or that only small
// things are left), a thin bar in the sections' colours (none when no line has a size) and Open Suggestions. Nothing,
// not even the separator, when there is no line.
export const SuggestionsTile = ({ suggestions, total }: SuggestionsTileProps): JSX.Element | null => {
  const navigation = useNavigation();
  const headingId = useId();

  if (total.lines === 0) {
    return null;
  }

  const segments: readonly Segment[] = suggestions
    .filter(({ notable }) => notable > 0)
    .map(({ section, sizes }) => ({
      key: section,
      label: t(SECTIONS[section].title),
      size: sizeLabel(sizes),
      tone: SECTIONS[section].tone,
      value: sizes.allocated,
    }));

  return (
    <>
      <SectionSeparator label={t('ui.screen.scan.suggestions.separator')} />
      <Tile as="section" labelledBy={headingId}>
        <div className={styles.tile}>
          <span aria-hidden="true" className={styles.icon}>
            <Icon icon={Lightbulb} size={20} />
          </span>
          <div className={styles.body}>
            <div className={styles.words}>
              <h2 className={styles.title} id={headingId}>
                {total.notable === 0
                  ? t('ui.screen.scan.suggestions.small')
                  : t('ui.screen.scan.suggestions.title', { count: { kind: 'count', value: total.notable } })}
              </h2>
              <span className={styles.text}>{t('ui.screen.scan.suggestions.text')}</span>
            </div>
            {total.sizes.allocated > 0 ? (
              <UsageBar label={t('ui.screen.scan.suggestions.bar')} segments={segments} total={total.sizes.allocated} />
            ) : null}
          </div>
          <Button
            onClick={() => {
              navigation.navigate({ kind: 'suggestions' });
            }}
            variant="ghost"
          >
            {t('ui.screen.scan.suggestions.open')}
          </Button>
        </div>
      </Tile>
    </>
  );
};
