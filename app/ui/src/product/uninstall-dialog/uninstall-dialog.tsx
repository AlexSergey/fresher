import { type JSX, type KeyboardEvent, useId, useRef, useState } from 'react';

import type { Segment, Tone } from '../../design/data/segment';
import type { ChoiceView, CleanupPlanView, PlanId, UninstallChoice } from '../../ipc/bindings.generated';

import { DangerBadge } from '../../design/data/danger-badge/danger-badge';
import { SizeText } from '../../design/data/size-text/size-text';
import { UsageBar } from '../../design/data/usage-bar/usage-bar';
import { Trash2 } from '../../design/icons/icons';
import { Dialog } from '../../design/layout/dialog/dialog';
import { SectionSeparator } from '../../design/layout/section-separator/section-separator';
import { Button } from '../../design/primitives/button/button';
import { t, tText } from '../../i18n';
import { HighTick, LeftOutList, PlanGroupSection } from '../confirm-dialog/confirm-dialog';
import { levelMeaning, levelName } from '../finding-row/texts';
import { honestSize, sizeLabel } from '../sizes';
import styles from './uninstall-dialog.module.css';

export type UninstallDialogProps = {
  // The core's choices of the app, with their texts, danger and what each takes.
  readonly choices: readonly ChoiceView[];
  // The choice the plan is asked for or shown for.
  readonly chosen: UninstallChoice;
  // The home folder the core reports: a refused part shows from `~`.
  readonly home?: null | string;
  // Escape, the close button and Cancel: the owner closes it.
  readonly onCancel: () => void;
  readonly onChoose: (choice: UninstallChoice) => void;
  // The plan shown, and whether the High tick was ticked (always false for a plan below High).
  readonly onConfirm: (plan: CleanupPlanView, highRiskUnderstood: boolean) => void;
  readonly open: boolean;
  // The core's plan for `chosen`, shown exactly; `null` while it is read.
  readonly plan: CleanupPlanView | null;
};

// The bar's colours for the largest kinds, in order; the other kinds share the last one.
const TONES: readonly Tone[] = ['files-and-apps', 'mac-os', 'system-space', 'swap-and-sleep', 'other-volume'];
const REST: Tone = 'your-folders';

// What the chosen choice takes by kind, the largest five one by one and the others as one segment. The kinds and
// their sizes are the core's.
const segmentsOf = ({ parts, sizes }: ChoiceView): readonly Segment[] => {
  const named = parts.slice(0, TONES.length);
  const others = parts.slice(TONES.length);
  const segments: Segment[] = named.map(({ kind, sizes: partSizes }, at) => ({
    key: kind,
    label: tText({ args: {}, key: `core.apps.part.${kind}` }),
    size: sizeLabel(partSizes),
    tone: TONES[at] ?? REST,
    value: partSizes.allocated,
  }));

  if (others.length > 0) {
    const rest = others.reduce((sum, part) => sum + part.sizes.allocated, 0);
    segments.push({
      key: 'rest',
      label: t('ui.screen.largest.folders.legend-more', { count: { kind: 'count', value: others.length } }),
      size: sizeLabel({ ...sizes, allocated: rest }),
      tone: REST,
      value: rest,
    });
  }

  return segments;
};

type ChoicesProps = {
  readonly choices: readonly ChoiceView[];
  readonly chosen: UninstallChoice;
  readonly onChoose: (choice: UninstallChoice) => void;
};

// The choices as equal segments, each its radio mark, label, danger, sentence and size; the arrows move the choice and
// wrap around, Home and End go to the ends, as native radios do.
const Choices = ({ choices, chosen, onChoose }: ChoicesProps): JSX.Element => {
  const baseId = useId();
  const buttonsRef = useRef<(HTMLButtonElement | null)[]>([]);

  const onKeyDown = (event: KeyboardEvent<HTMLButtonElement>, index: number): void => {
    const last = choices.length - 1;
    const targets: Readonly<Record<string, number>> = {
      ArrowDown: index === last ? 0 : index + 1,
      ArrowLeft: index === 0 ? last : index - 1,
      ArrowRight: index === last ? 0 : index + 1,
      ArrowUp: index === 0 ? last : index - 1,
      End: last,
      Home: 0,
    };
    const at = targets[event.key];
    const target = at === undefined ? undefined : choices[at];

    if (at === undefined || target === undefined) {
      return;
    }
    event.preventDefault();
    if (at !== index) {
      onChoose(target.choice);
      buttonsRef.current[at]?.focus();
    }
  };

  return (
    <div aria-label={t('ui.uninstall-dialog.heading')} className={styles.choices} role="radiogroup">
      {choices.map(({ choice, danger, description, label, sizes }, index) => (
        <button
          aria-checked={choice === chosen}
          aria-describedby={`${baseId}-${choice}-description ${baseId}-${choice}-size`}
          aria-labelledby={`${baseId}-${choice}-label`}
          className={styles.option}
          key={choice}
          onClick={() => {
            if (choice !== chosen) {
              onChoose(choice);
            }
          }}
          onKeyDown={(event) => {
            onKeyDown(event, index);
          }}
          ref={(element) => {
            buttonsRef.current[index] = element;
          }}
          role="radio"
          tabIndex={choice === chosen ? 0 : -1}
          type="button"
        >
          <span className={styles.top}>
            <span aria-hidden="true" className={styles.dot} />
            <span className={styles.label} id={`${baseId}-${choice}-label`}>
              {tText(label)}
            </span>
            <DangerBadge label={levelName(danger)} level={danger} size="small" />
          </span>
          <span className={styles.description} id={`${baseId}-${choice}-description`}>
            {tText(description)}
          </span>
          <span className={styles.size} id={`${baseId}-${choice}-size`}>
            <SizeText {...honestSize(sizes)} />
          </span>
        </button>
      ))}
    </div>
  );
};

// The only choice, named by the heading: its sentence and its size where the control would be.
const OnlyChoice = ({ choice }: { readonly choice: ChoiceView }): JSX.Element => (
  <div className={styles.single}>
    <span className={styles.description}>{tText(choice.description)}</span>
    <span className={styles.size}>
      <SizeText {...honestSize(choice.sizes)} />
    </span>
  </div>
);

// Above the list: the plan's size and danger, and the bar of what the chosen choice takes by kind with its legend.
const WhatGoes = ({
  choice,
  plan,
}: {
  readonly choice: ChoiceView | undefined;
  readonly plan: CleanupPlanView;
}): JSX.Element => {
  const { summary } = plan;

  return (
    <section aria-label={t('ui.confirm.total')} className={styles.card}>
      <div className={styles.cardTop}>
        <div className={styles.total}>
          <span className={styles.totalLabel}>{t('ui.confirm.total')}</span>
          <SizeText {...honestSize(summary.sizes)} size="display" />
        </div>
        <DangerBadge
          description={levelMeaning(summary.highest)}
          label={levelName(summary.highest)}
          level={summary.highest}
          size="large"
        />
      </div>
      {choice === undefined ? null : (
        <UsageBar
          label={t('ui.confirm.total')}
          legend
          legendColumns={2}
          segments={segmentsOf(choice)}
          total={choice.sizes.allocated}
        />
      )}
    </section>
  );
};

// The confirmation of an uninstall with its choice at the top: the core's choices (one choice: no control, its label is
// the heading), then the plan of the chosen one as the confirmation of a removal shows it, under the bar of what goes
// by kind. A switch asks the owner for the other plan; until it comes the list reads "Reading the list." and Confirm
// is off, so only the plan shown can be confirmed. A plan whose items were all left out offers only Cancel. An
// uninstall goes to the Trash: no permanent choice. Cancel has the first focus; no key confirms.
export const UninstallDialog = ({
  choices,
  chosen,
  home = null,
  onCancel,
  onChoose,
  onConfirm,
  open,
  plan,
}: UninstallDialogProps): JSX.Element | null => {
  const cancelRef = useRef<HTMLButtonElement>(null);
  const highId = useId();
  // The plan whose High tick was ticked: a new plan starts with it off.
  const [tickedFor, setTickedFor] = useState<null | PlanId>(null);
  const [only] = choices.length === 1 ? choices : [];
  const choice = choices.find((one) => one.choice === chosen);
  const understood = plan !== null && tickedFor === plan.plan;
  const high = plan?.summary.highest === 'high';
  const nothing = plan !== null && plan.summary.count === 0;
  const blocked = plan === null || (high && !understood);

  const cancel = (
    <Button onClick={onCancel} ref={cancelRef} variant="secondary">
      {t('ui.confirm.cancel')}
    </Button>
  );

  return (
    <Dialog
      closeLabel={t('ui.confirm.close')}
      // The plan's sentence comes with the plan.
      {...(plan === null || nothing
        ? {}
        : {
            description: t('ui.confirm.description', {
              count: { kind: 'count', value: plan.summary.count },
              level: { kind: 'text', value: levelName(plan.summary.highest) },
              size: { kind: 'text', value: honestSize(plan.summary.sizes).accessibleText },
            }),
          })}
      footer={
        nothing ? (
          <div className={styles.buttons}>{cancel}</div>
        ) : (
          <div className={styles.actions}>
            {high ? (
              <HighTick
                checked={understood}
                id={highId}
                onChange={(checked) => {
                  setTickedFor(checked ? plan.plan : null);
                }}
              />
            ) : null}
            <p className={styles.space}>{t('ui.confirm.space-later')}</p>
            <div className={styles.buttons}>
              {cancel}
              <Button
                aria-describedby={high && !understood ? highId : undefined}
                disabled={blocked}
                icon={Trash2}
                onClick={() => {
                  if (plan !== null) {
                    onConfirm(plan, high && understood);
                  }
                }}
                variant="primary"
              >
                {t('ui.confirm.trash')}
              </Button>
            </div>
          </div>
        )
      }
      initialFocus={cancelRef}
      onClose={onCancel}
      open={open}
      size="large"
      title={only === undefined ? t('ui.uninstall-dialog.heading') : tText(only.label)}
    >
      <div className={styles.content}>
        {only === undefined ? (
          <Choices choices={choices} chosen={chosen} onChoose={onChoose} />
        ) : (
          <OnlyChoice choice={only} />
        )}
        {plan === null ? (
          <p className={styles.reading} role="status">
            {t('ui.uninstall-dialog.reading')}
          </p>
        ) : nothing ? (
          <>
            <div className={styles.nothing}>
              <h3 className={styles.nothingTitle}>{t('ui.confirm.nothing')}</h3>
              <p className={styles.nothingText}>{t('ui.confirm.nothing-text')}</p>
            </div>
            <LeftOutList home={home} items={plan.leftOut} />
          </>
        ) : (
          <>
            <WhatGoes choice={choice} plan={plan} />
            <SectionSeparator label={t('ui.screen.review.separator')} />
            {plan.groups.map((group) => (
              <PlanGroupSection group={group} key={`${group.category} ${group.action}`} method="trash" moreOpen />
            ))}
            {plan.leftOut.length === 0 ? null : <LeftOutList home={home} items={plan.leftOut} />}
          </>
        )}
      </div>
    </Dialog>
  );
};
