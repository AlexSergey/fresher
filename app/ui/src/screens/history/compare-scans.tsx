import type { JSX } from 'react';

import type { ComparisonNote, HistoryScan, Moved, ScanComparison, ScanPair } from '../../ipc/bindings.generated';

import { Icon } from '../../design/icons/icon';
import { AppWindow, Folder, HardDrive } from '../../design/icons/icons';
import { SectionSeparator } from '../../design/layout/section-separator/section-separator';
import { Tile } from '../../design/layout/tile/tile';
import { Select } from '../../design/primitives/select/select';
import { t, tText } from '../../i18n';
import { CATEGORY_ICONS } from '../../product/category-icon/category-icon';
import { type ChangeLine, ChangeList } from './change-list';
import styles from './compare-scans.module.css';

export type CompareScansProps = {
  // The comparison is being asked: the one shown is the previous.
  readonly busy: boolean;
  readonly comparison: null | ScanComparison;
  readonly onChoose: (pair: ScanPair) => void;
  readonly pair: ScanPair;
  // Every scan kept, oldest first.
  readonly scans: readonly HistoryScan[];
};

const NOTES: Readonly<
  Record<
    ComparisonNote,
    'ui.screen.history.note.older-scan' | 'ui.screen.history.note.other-disk' | 'ui.screen.history.note.partial-scan'
  >
> = {
  'older-scan': 'ui.screen.history.note.older-scan',
  'other-disk': 'ui.screen.history.note.other-disk',
  'partial-scan': 'ui.screen.history.note.partial-scan',
};

const placeLines = ({ places }: ScanComparison): readonly ChangeLine[] =>
  places.map(({ kind, moved, name }, index) => ({
    icon: <Icon icon={kind === 'app' ? AppWindow : Folder} size={20} />,
    key: `${kind}-${name}-${String(index)}`,
    kind: t(kind === 'app' ? 'ui.screen.scan.growth.app' : 'ui.screen.scan.growth.folder'),
    moved,
    name,
  }));

const categoryLines = ({ categories }: ScanComparison): readonly ChangeLine[] =>
  categories.map(({ category, icon, moved }) => {
    return {
      icon: <Icon icon={CATEGORY_ICONS[icon]} size={20} />,
      key: category,
      moved,
      name: tText({ args: {}, key: `${category}.name` }),
    };
  });

// What the used space did, in words: the core's move or "about the same".
const MovedText = ({ moved }: { readonly moved: Moved | null }): JSX.Element =>
  moved === null ? (
    <span className={styles.same}>{t('ui.screen.history.compare.same')}</span>
  ) : (
    <span className={styles.moved} data-direction={moved.direction}>
      {t(moved.direction === 'grew' ? 'ui.screen.history.compare.more' : 'ui.screen.history.compare.less', {
        size: { kind: 'size', value: moved.by },
      })}
    </span>
  );

const scanLabel = ({ at, partial }: HistoryScan): string =>
  t(partial ? 'ui.screen.history.compare.scan-partial' : 'ui.screen.history.compare.scan', {
    moment: { kind: 'moment', value: at },
  });

// Compare two scans: From and To, the used space, what was cleaned between them, the apps, folders and categories that
// moved, why the lines need not add up to the used space, and why the comparison may say less than it could. Every number, sign and order is the core's.
export const CompareScans = ({ busy, comparison, onChoose, pair, scans }: CompareScansProps): JSX.Element => {
  const options = (
    keep: (scan: HistoryScan) => boolean,
  ): readonly { readonly label: string; readonly value: string }[] =>
    scans
      .filter(keep)
      .toReversed()
      .map((scan) => ({ label: scanLabel(scan), value: String(scan.at) }));
  const places = comparison === null ? [] : placeLines(comparison);
  const categories = comparison === null ? [] : categoryLines(comparison);

  return (
    <section aria-label={t('ui.screen.history.compare')} className={styles.section}>
      <SectionSeparator label={t('ui.screen.history.compare')} />
      <div className={styles.choose}>
        <Select
          label={t('ui.screen.history.compare.from')}
          onChange={(value) => {
            onChoose({ from: Number(value), to: pair.to });
          }}
          options={options((scan) => scan.at < pair.to)}
          value={String(pair.from)}
        />
        <Select
          label={t('ui.screen.history.compare.to')}
          onChange={(value) => {
            onChoose({ from: pair.from, to: Number(value) });
          }}
          options={options((scan) => scan.at > pair.from)}
          value={String(pair.to)}
        />
      </div>
      {comparison === null ? null : (
        <div aria-busy={busy} className={styles.result} data-busy={busy ? '' : undefined}>
          {comparison.disk === null ? null : (
            <Tile>
              <div className={styles.disk}>
                <span aria-hidden="true" className={styles.icon}>
                  <Icon icon={HardDrive} size={20} />
                </span>
                <div className={styles.words}>
                  <h3 className={styles.title}>{t('ui.screen.history.compare.disk')}</h3>
                  <span className={styles.text}>
                    {t('ui.screen.history.compare.disk-values', {
                      from: { kind: 'size', value: comparison.disk.from },
                      to: { kind: 'size', value: comparison.disk.to },
                    })}
                  </span>
                </div>
                <MovedText moved={comparison.disk.moved} />
              </div>
            </Tile>
          )}
          {comparison.cleaned > 0 ? (
            <p className={styles.quiet}>
              {t('ui.screen.history.compare.cleaned', { size: { kind: 'size', value: comparison.cleaned } })}
            </p>
          ) : null}
          <div className={styles.lists}>
            <ChangeList heading={t('ui.screen.history.compare.places')} lines={places} more={comparison.morePlaces} />
            <ChangeList
              heading={t('ui.screen.history.compare.categories')}
              lines={categories}
              more={comparison.moreCategories}
            />
          </div>
          {places.length === 0 && categories.length === 0 ? (
            <p className={styles.quiet}>
              {t('ui.screen.history.compare.nothing', { size: { kind: 'size', value: comparison.min } })}
            </p>
          ) : null}
          {comparison.disk !== null && places.length > 0 ? (
            <p className={styles.quiet}>{t('ui.screen.history.compare.not-listed')}</p>
          ) : null}
          {comparison.notes.map((note) => (
            <p className={styles.quiet} key={note}>
              {t(NOTES[note])}
            </p>
          ))}
          {comparison.macos === null ? null : (
            <p className={styles.quiet}>
              {t('ui.screen.history.note.macos', { version: { kind: 'text', value: comparison.macos } })}
            </p>
          )}
        </div>
      )}
    </section>
  );
};
