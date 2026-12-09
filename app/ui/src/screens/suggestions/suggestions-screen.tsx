import type { JSX } from 'react';

import type { Overview } from '../../ipc/bindings.generated';

import { EmptyState } from '../../design/feedback/empty-state/empty-state';
import { CircleCheck, Lightbulb } from '../../design/icons/icons';
import { SectionSeparator } from '../../design/layout/section-separator/section-separator';
import { Toolbar } from '../../design/layout/toolbar/toolbar';
import { Button } from '../../design/primitives/button/button';
import { t } from '../../i18n';
import { SelectionBar } from '../../product/selection-bar/selection-bar';
import { useNavigation } from '../../state/navigation';
import { summarizeBrought } from '../../state/selection-summary';
import { useCore, useCoreStore } from '../../state/store';
import { phaseOf, type ScanPhase } from '../scan/phase';
import { useScannedAgo } from '../scan/use-scanned-ago';
import { useScanActions } from '../use-scan-actions';
import { CannotRemove } from './cannot-remove';
import { HeldRows } from './held-rows';
import { HolderTiles } from './holder-tiles';
import { Section } from './section';
import { StepTiles } from './step-tiles';
import styles from './suggestions-screen.module.css';
import { SummaryCard } from './summary-card';
import { ToolCards } from './tool-cards';

type BodyProps = {
  readonly onScan: () => void;
  readonly overview: null | Overview;
  readonly phase: ScanPhase;
};

// Under the toolbar: before a scan (or after a failed one) the scan hint and Scan; while a scan runs with nothing
// counted yet, nothing; after a scan with nothing to suggest, the calm card; otherwise the summary, "What you can do"
// and the sections.
const Body = ({ onScan, overview, phase }: BodyProps): JSX.Element | null => {
  const totals = (overview?.suggestions ?? []).filter(({ lines }) => lines > 0);

  if (phase === 'idle' || phase === 'failed') {
    return (
      <EmptyState
        action={{ label: t('ui.scan-hero.scan'), onClick: onScan }}
        icon={Lightbulb}
        text={t('ui.screen.suggestions.idle.text')}
        title={t('ui.screen.suggestions.idle.title')}
      />
    );
  }

  if (overview === null || totals.length === 0) {
    return phase === 'scanning' ? null : (
      <div className={styles.calm}>
        <EmptyState
          icon={CircleCheck}
          text={t('ui.screen.suggestions.empty.text')}
          title={t('ui.screen.suggestions.empty.title')}
          tone="safe"
        />
      </div>
    );
  }

  return (
    <>
      <SummaryCard total={overview.suggestionsTotal} totals={totals} />
      <SectionSeparator label={t('ui.screen.suggestions.separator')} />
      {totals.map((total) => (
        <Section key={total.section} total={total}>
          {total.section === 'step' ? <StepTiles /> : null}
          {total.section === 'tool' ? <ToolCards /> : null}
          {total.section === 'held-back' ? <HeldRows /> : null}
          {total.section === 'only-you' ? <CannotRemove /> : null}
          {total.section === 'holder' ? <HolderTiles /> : null}
        </Section>
      ))}
    </>
  );
};

// What Fresher found but does not tick, and what to do about each: the toolbar with when the scan finished and Scan
// again, the summary, then "What you can do" and the sections the core counted, in its order. A scan that found
// nothing for it shows one calm card; before a scan, the scan hint and Scan. The screen draws the core's counts as they
// are: it adds nothing and leaves nothing out. A held-back row the user ticks joins the selection: the selection bar
// takes it to Review, as on Clean up.
export const SuggestionsScreen = (): JSX.Element => {
  const { scan } = useScanActions();
  const store = useCoreStore();
  const navigation = useNavigation();
  const selection = useCore((state) => state.selection);
  const totals = useCore((state) => state.overview?.totals);
  const status = useCore((state) => state.status);
  const overview = useCore((state) => state.overview);
  const outcome = useCore((state) => state.outcome);
  const lastScan = overview?.lastScan ?? null;
  const phase = phaseOf(status, lastScan, outcome);
  const scanned = phase === 'finished' || phase === 'partial' || phase === 'stopped';
  const ago = useScannedAgo(scanned ? (lastScan?.finished ?? null) : null);

  return (
    <>
      <Toolbar
        actions={
          scanned ? (
            <>
              {ago === null ? null : (
                <span className={styles.when}>
                  {t('ui.screen.suggestions.scanned', { when: { kind: 'text', value: ago } })}
                </span>
              )}
              <Button onClick={scan} variant="secondary">
                {t('ui.screen.scan.scan-again')}
              </Button>
            </>
          ) : undefined
        }
        title={<h1 className={styles.title}>{t('ui.screen.suggestions.title')}</h1>}
      />
      <div className={styles.content}>
        <Body onScan={scan} overview={overview} phase={phase} />
      </div>
      <SelectionBar
        onClear={() => {
          store.dispatch({ type: 'clear' });
        }}
        onReview={() => {
          navigation.navigate({ kind: 'review' });
        }}
        summary={summarizeBrought(selection, totals ?? [])}
      />
    </>
  );
};
