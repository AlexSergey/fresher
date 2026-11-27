import type { JSX } from 'react';

import type { UiKey } from '../../i18n/types';

import { LogoMark } from '../../design/brand/logo-mark';
import { Icon } from '../../design/icons/icon';
import {
  CircleAlert,
  CircleCheck,
  FileText,
  type IconShape,
  MonitorCheck,
  ShieldCheck,
} from '../../design/icons/icons';
import { Button } from '../../design/primitives/button/button';
import { t } from '../../i18n';
import styles from './first-run-card.module.css';

export type FirstRunCardProps = {
  readonly onCheckAgain: () => void;
  readonly onContinue: () => void;
  readonly onOpenSettings: () => void;
  readonly onReopen: () => void;
  readonly onSkip: () => void;
  readonly state: FirstRunState;
};

// Asking before System Settings was opened; Waiting after; Not yet once Check again found the permission still off;
// On while the core says it is granted.
export type FirstRunState = 'asking' | 'not-yet' | 'on' | 'waiting';

// The tile's colour: one of the disk parts' hues, as the mockup draws them.
type PromiseTile = {
  readonly icon: IconShape;
  readonly text: UiKey;
  readonly title: UiKey;
  readonly tone: 'files-and-apps' | 'mac-os' | 'system-space';
};

const PROMISES: readonly PromiseTile[] = [
  {
    icon: FileText,
    text: 'ui.first-run.tile.names.text',
    title: 'ui.first-run.tile.names.title',
    tone: 'files-and-apps',
  },
  {
    icon: MonitorCheck,
    text: 'ui.first-run.tile.local.text',
    title: 'ui.first-run.tile.local.title',
    tone: 'mac-os',
  },
  { icon: ShieldCheck, text: 'ui.first-run.tile.you.text', title: 'ui.first-run.tile.you.title', tone: 'system-space' },
];

// The note of Not yet; the screen also speaks it through the app's live region, which is there before the note is.
export const notYetText = (): string => `${t('ui.first-run.not-yet')} ${t('ui.coverage.reopen.text')}`;

const STEPS: readonly UiKey[] = ['ui.first-run.step.find', 'ui.first-run.step.turn-on', 'ui.first-run.step.come-back'];

type Action = { readonly label: string; readonly onClick: () => void; readonly variant?: 'primary' };

// The buttons in a row; none is the window's default action.
const Actions = ({ actions }: { readonly actions: readonly Action[] }): JSX.Element => (
  <div className={styles.actions}>
    {actions.map(({ label, onClick, variant }) => (
      <Button key={label} onClick={onClick} variant={variant ?? 'secondary'}>
        {label}
      </Button>
    ))}
  </div>
);

const Heading = ({ text }: { readonly text: string }): JSX.Element => (
  <h1 className={styles.title} tabIndex={-1}>
    {text}
  </h1>
);

const Promises = (): JSX.Element => (
  <>
    <span aria-hidden="true" className={styles.separator} />
    <ul className={styles.tiles}>
      {PROMISES.map(({ icon, text, title, tone }) => (
        <li className={styles.tile} data-tone={tone} key={title}>
          <span className={styles.tileIcon}>
            <Icon icon={icon} size={20} />
          </span>
          <span className={styles.tileTitle}>{t(title)}</span>
          <span className={styles.tileText}>{t(text)}</span>
        </li>
      ))}
    </ul>
  </>
);

const Steps = (): JSX.Element => (
  <ol className={styles.steps}>
    {STEPS.map((step, index) => (
      <li className={styles.step} key={step}>
        <span aria-hidden="true" className={styles.number}>
          {index + 1}
        </span>
        <span>{t(step)}</span>
      </li>
    ))}
  </ol>
);

// The first-run screen's card: why Fresher asks for Full Disk Access, the way to grant it and the way past it.
// Presentational: the state and every action come from the screen.
export const FirstRunCard = ({
  onCheckAgain,
  onContinue,
  onOpenSettings,
  onReopen,
  onSkip,
  state,
}: FirstRunCardProps): JSX.Element => {
  const openSettings: Action = { label: t('ui.coverage.open-settings'), onClick: onOpenSettings };
  const checkAgain: Action = { label: t('ui.permissions.check-again'), onClick: onCheckAgain };
  const skip: Action = { label: t('ui.first-run.skip-for-now'), onClick: onSkip };

  if (state === 'on') {
    return (
      <div className={styles.card}>
        <div className={styles.on}>
          <span className={styles.onIcon}>
            <Icon icon={CircleCheck} size={24} />
          </span>
          <Heading text={t('ui.first-run.on.title')} />
          <p className={styles.lead}>{t('ui.first-run.on.text')}</p>
        </div>
        <Actions actions={[{ label: t('ui.first-run.continue'), onClick: onContinue, variant: 'primary' }]} />
      </div>
    );
  }

  const actions: Readonly<Record<typeof state, readonly Action[]>> = {
    asking: [openSettings, skip],
    'not-yet': [{ label: t('ui.coverage.reopen'), onClick: onReopen }, checkAgain, skip],
    waiting: [checkAgain, openSettings, skip],
  };

  // One tree for the three states, so a button that stays (Check again, Open System Settings) keeps the focus.
  return (
    <div className={styles.card}>
      <LogoMark size={64} />
      <Heading text={t(state === 'asking' ? 'ui.first-run.asking.title' : 'ui.first-run.waiting.title')} />
      {state === 'asking' ? <p className={styles.lead}>{t('ui.first-run.asking.lead')}</p> : null}
      {state === 'asking' ? <Promises /> : <Steps />}
      {state === 'not-yet' ? (
        <p className={styles.note}>
          <Icon className={styles.noteIcon ?? ''} icon={CircleAlert} />
          <span>{notYetText()}</span>
        </p>
      ) : null}
      <Actions actions={actions[state]} />
      {state === 'asking' ? <p className={styles.later}>{t('ui.first-run.later')}</p> : null}
    </div>
  );
};
