import { type JSX, useId } from 'react';

import type { Insight, ModuleId } from '../../ipc/bindings.generated';
import type { CheckInsights } from './use-check-insights';

import { Icon } from '../../design/icons/icon';
import { Container, Info } from '../../design/icons/icons';
import { Button } from '../../design/primitives/button/button';
import { Spinner } from '../../design/primitives/spinner/spinner';
import { t, tText } from '../../i18n';
import { InsightCard } from '../../product/insight-card/insight-card';
import { useNavigation } from '../../state/navigation';
import { useCore } from '../../state/store';
import { CommandCopy } from '../insight/command-copy';
import { StepGrid } from './step-tiles';
import styles from './tool-cards.module.css';

export type ToolCardProps = {
  // The core is asking the tool again: the figures dim and "Asking {name}…" shows until it answers.
  readonly asking: boolean;
  // Check again cannot be pressed now: a scan or a cleanup runs.
  readonly disabled?: boolean;
  readonly insight: Insight;
  readonly onCheck: () => void;
  readonly onDetails: () => void;
};

// One tool's card: what the core read of it, the first command the core gives on its parts with Copy (the app never
// runs it), Check again (the core reads the tool again, only on this press) and Details. Nothing on it removes anything.
export const ToolCard = ({ asking, disabled = false, insight, onCheck, onDetails }: ToolCardProps): JSX.Element => {
  const titleId = useId();
  const command = insight.parts.find((part) => part.command !== null)?.command ?? null;

  return (
    <InsightCard
      actions={
        <>
          <span className={styles.asking} role="status">
            {asking ? (
              <>
                <Spinner size="small" />
                {t('ui.insight.asking', { name: { kind: 'text', value: tText(insight.title) } })}
              </>
            ) : null}
          </span>
          <Button disabled={asking || disabled} onClick={onCheck} size="small" variant="secondary">
            {t('ui.insight.check-again')}
          </Button>
        </>
      }
      busy={asking}
      icon={Container}
      insight={insight}
      onDetails={onDetails}
      titleId={titleId}
    >
      {command === null ? undefined : <CommandCopy describedBy={titleId} line={command.line} look="boxed" />}
    </InsightCard>
  );
};

// Under the cards: after running a command, Check again shows what it gave back.
export const ToolHint = (): JSX.Element => (
  <p className={styles.hint}>
    <Icon icon={Info} />
    {t('ui.suggestions.tool.hint')}
  </p>
);

export type ToolCardsProps = {
  // Check again, as the screen holds it.
  readonly checks: CheckInsights;
};

type ModuleToolsProps = ToolCardsProps & {
  // A scan or a cleanup runs: the core would refuse Check again as busy.
  readonly busy: boolean;
  readonly insights: readonly Insight[];
  readonly module: ModuleId;
};

// The cards of one module: Check again reads the module's tools together, so all its cards ask at once.
const ModuleTools = ({ busy, checks, insights, module }: ModuleToolsProps): JSX.Element => {
  const navigation = useNavigation();

  return (
    <>
      {insights.map((insight) => (
        <li className={styles.card} data-insight={`${module}/${insight.identity}`} key={insight.identity}>
          <ToolCard
            asking={checks.asking.has(module)}
            disabled={busy}
            insight={insight}
            onCheck={() => {
              checks.check(module);
            }}
            onDetails={() => {
              navigation.navigate({ identity: insight.identity, kind: 'insight', module });
            }}
          />
        </li>
      ))}
    </>
  );
};

// "Your tools": one card per tool the modules of the last scan described, in the modules' order, of the modules the
// user sees, then the hint to check again after running a command. What a holder keeps is another section's. Nothing
// when no tool was described.
export const ToolCards = ({ checks }: ToolCardsProps): JSX.Element | null => {
  const busy = useCore((state) => state.status.state === 'scanning' || state.cleanup.kind === 'running');
  const finished = useCore((state) => state.modules);
  const overview = useCore((state) => state.overview);
  const hidden = (overview?.hiddenModules ?? []).map(({ module }) => module);
  const described = finished
    .filter(({ module }) => !hidden.includes(module))
    .map(({ insights, module }) => ({ insights: insights.filter(({ section }) => section === 'tool'), module }))
    .filter(({ insights }) => insights.length > 0);

  if (described.length === 0) {
    return null;
  }

  return (
    <>
      <StepGrid>
        {described.map(({ insights, module }) => (
          <ModuleTools busy={busy} checks={checks} insights={insights} key={module} module={module} />
        ))}
      </StepGrid>
      <ToolHint />
    </>
  );
};
