import { type JSX, useRef, useState } from 'react';

import type { Overview, SuggestionSection, SuggestionTotal } from '../../ipc/bindings.generated';

import { EmptyState } from '../../design/feedback/empty-state/empty-state';
import { CircleCheck, Lightbulb } from '../../design/icons/icons';
import { SectionSeparator } from '../../design/layout/section-separator/section-separator';
import { Tabs, type TabsHandle } from '../../design/layout/tabs/tabs';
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
import { SECTIONS } from './sections';
import { StepTiles } from './step-tiles';
import styles from './suggestions-screen.module.css';
import { SummaryCard } from './summary-card';
import { ToolCards } from './tool-cards';
import { type CheckInsights, useCheckInsights } from './use-check-insights';

export type SuggestionsScreenProps = {
  // The tool (`module/identity`) whose details the user comes back from: its section is the open one.
  readonly fromInsight?: string | undefined;
};

type BodyProps = {
  readonly fromInsight: string | undefined;
  readonly onScan: () => void;
  readonly overview: null | Overview;
  readonly phase: ScanPhase;
  // The overview counts an earlier scan than the one on screen: the new scan's is on its way.
  readonly waiting: boolean;
};

type SectionLinesProps = { readonly checks: CheckInsights; readonly total: SuggestionTotal };

// One section with the lines it holds.
const SectionLines = ({ checks, total }: SectionLinesProps): JSX.Element => (
  <Section total={total}>
    {total.section === 'step' ? <StepTiles /> : null}
    {total.section === 'tool' ? <ToolCards checks={checks} /> : null}
    {total.section === 'held-back' ? <HeldRows /> : null}
    {total.section === 'only-you' ? <CannotRemove /> : null}
    {total.section === 'holder' ? <HolderTiles /> : null}
  </Section>
);

// Under the toolbar: before a scan (or after a failed one) the scan hint and Scan; while a scan runs with nothing
// counted yet, and until the finished scan's overview arrives, nothing; after a scan with nothing to suggest, the calm
// card; otherwise the summary, "What you can do" and the sections, a tab each (one section alone has no tabs). The one
// shown first is open, and stays open when an earlier one appears, until the user picks another or it is gone; then the
// first is. A picked one that comes back opens again.
const Body = ({ fromInsight, onScan, overview, phase, waiting }: BodyProps): JSX.Element | null => {
  const [picked, setPicked] = useState<null | SuggestionSection>(fromInsight === undefined ? null : 'tool');
  // Held here, not in the cards: the cards leave the page with their tab.
  const checks = useCheckInsights();
  const tabsRef = useRef<TabsHandle<SuggestionSection>>(null);
  const totals = (overview?.suggestions ?? []).filter(({ lines }) => lines > 0);
  const [kept, setKept] = useState<null | SuggestionSection>(null);
  const open =
    totals.find(({ section }) => section === picked) ?? totals.find(({ section }) => section === kept) ?? totals[0];
  const opened = open?.section ?? null;

  // Set while rendering, as React asks of a state that follows from what is drawn: no frame shows another tab.
  if (kept !== opened) {
    setKept(opened);
  }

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

  if (overview === null || open === undefined) {
    return phase === 'scanning' || waiting ? null : (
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
      <SummaryCard
        onOpen={(section) => {
          setPicked(section);
          tabsRef.current?.focus(section);
        }}
        total={overview.suggestionsTotal}
        totals={totals}
      />
      <SectionSeparator label={t('ui.screen.suggestions.separator')} />
      {totals.length === 1 ? (
        <SectionLines checks={checks} total={open} />
      ) : (
        <Tabs
          label={t('ui.screen.suggestions.separator')}
          onChange={setPicked}
          ref={tabsRef}
          tabs={totals.map(({ notable, section }) => ({
            count: notable,
            label: t(SECTIONS[section].tab),
            value: section,
          }))}
          value={open.section}
        >
          <SectionLines checks={checks} total={open} />
        </Tabs>
      )}
    </>
  );
};

// What Fresher found but does not tick, and what to do about each: the toolbar with when the scan finished and Scan
// again, the summary, then "What you can do" and the sections the core counted, in its order, one open at a time. A
// scan that found nothing for it shows one calm card; before a scan, the scan hint and Scan. The screen draws the core's
// counts as they are: it adds nothing and leaves nothing out. A held-back row the user ticks joins the selection: the
// selection bar takes it to Review, as on Clean up.
export const SuggestionsScreen = ({ fromInsight }: SuggestionsScreenProps): JSX.Element => {
  const { scan } = useScanActions();
  const store = useCoreStore();
  const navigation = useNavigation();
  const selection = useCore((state) => state.selection);
  const totals = useCore((state) => state.overview?.totals);
  const status = useCore((state) => state.status);
  const overview = useCore((state) => state.overview);
  const outcome = useCore((state) => state.outcome);
  const followed = useCore((state) => state.scan);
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
        <Body
          fromInsight={fromInsight}
          onScan={scan}
          overview={overview}
          phase={phase}
          waiting={followed !== null && (lastScan === null || lastScan.scan < followed)}
        />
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
