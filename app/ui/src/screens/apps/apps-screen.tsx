import { type JSX, useEffect, useRef, useState } from 'react';

import type { AppDetail, AppId, AppsView, Refusal, UnusedFor } from '../../ipc/bindings.generated';

import { Notice } from '../../design/feedback/notice/notice';
import { PageHeader } from '../../design/layout/page-header/page-header';
import { Surface } from '../../design/layout/surface/surface';
import { Toolbar } from '../../design/layout/toolbar/toolbar';
import { Button } from '../../design/primitives/button/button';
import { SegmentedControl } from '../../design/primitives/segmented-control/segmented-control';
import { t, tText } from '../../i18n';
import { failureOf, getApp } from '../../ipc';
import { AppRow } from '../../product/app-row/app-row';
import { UninstallDialog } from '../../product/uninstall-dialog/uninstall-dialog';
import { useNavigation } from '../../state/navigation';
import { useCore, useCoreStore } from '../../state/store';
import { ScanProgressCard } from '../scan/scan-progress-card';
import { useAppInfo } from '../use-app-info';
import { useScanActions } from '../use-scan-actions';
import { AppsAccess } from './apps-access';
import { AppsMeasuring } from './apps-measuring';
import styles from './apps-screen.module.css';
import { useApps } from './use-apps';
import { useUninstall } from './use-uninstall';

type Filter = 'any' | UnusedFor;

const unusedOf = (filter: Filter): null | UnusedFor => (filter === 'any' ? null : filter);

// What Uninstall… on a row got: the app's page, read for its choices, or the core's refusal of it. `press` counts the
// presses, so each one opens its own dialog.
type Pressed =
  | { readonly detail: AppDetail; readonly kind: 'read'; readonly press: number }
  | { readonly kind: 'refused'; readonly refusal: Refusal };

// The core did not give what the uninstall needs: its text, until dismissed.
const Refused = ({
  onDismiss,
  refusal,
}: {
  readonly onDismiss: () => void;
  readonly refusal: Refusal;
}): JSX.Element => (
  <Notice
    action={{ label: t('ui.screen.app.dismiss'), onClick: onDismiss }}
    live
    title={t('ui.screen.app.refused')}
    tone="warning"
  >
    {tText(refusal.text)}
  </Notice>
);

// The uninstall of the app pressed on its row, as from its page: it asks for the plan of the first of the core's
// choices, then shows its dialog; confirming goes to Review. A refusal of the plan shows the core's text.
const RowUninstall = ({ detail }: { readonly detail: AppDetail }): JSX.Element | null => {
  const store = useCoreStore();
  const uninstall = useUninstall(detail.summary.app);
  const home = useAppInfo()?.home ?? null;
  const { start } = uninstall;

  useEffect(() => {
    start(detail.choices);
  }, [detail, start]);

  if (uninstall.refused !== null) {
    return (
      <Refused
        onDismiss={() => {
          store.dispatch({ type: 'cleanup-dismissed' });
        }}
        refusal={uninstall.refused}
      />
    );
  }

  return uninstall.dialog === null ? null : (
    <UninstallDialog
      choices={detail.choices}
      chosen={uninstall.dialog.chosen}
      home={home}
      onCancel={uninstall.cancel}
      onChoose={uninstall.choose}
      onConfirm={uninstall.confirm}
      open
      plan={uninstall.dialog.plan}
    />
  );
};

// The core's notice over its list, or the sentence of a filter that keeps nothing; each row opens its app, and an
// offered row's Uninstall… reads the app's page for its choices, then opens its dialog. Only the last press counts.
const Listed = ({ view }: { readonly view: AppsView }): JSX.Element => {
  const navigation = useNavigation();
  const store = useCoreStore();
  const [pressed, setPressed] = useState<null | Pressed>(null);
  const pressesRef = useRef(0);

  // A page answered after the list is gone opens nothing.
  useEffect(
    () => (): void => {
      pressesRef.current += 1;
    },
    [],
  );

  const uninstall = (app: AppId): void => {
    pressesRef.current += 1;
    const press = pressesRef.current;

    setPressed(null);
    getApp(app).then(
      (detail) => {
        if (press === pressesRef.current) {
          setPressed({ detail, kind: 'read', press });
        }
      },
      (error: unknown) => {
        if (press !== pressesRef.current) {
          return;
        }
        const failure = failureOf(error);

        if (failure.kind === 'refused') {
          setPressed({ kind: 'refused', refusal: failure.refusal });
        } else {
          store.dispatch({ failure, type: 'command-failed' });
        }
      },
    );
  };

  return (
    <>
      {pressed?.kind === 'refused' ? (
        <Refused
          onDismiss={() => {
            setPressed(null);
          }}
          refusal={pressed.refusal}
        />
      ) : null}
      {pressed?.kind === 'read' ? <RowUninstall detail={pressed.detail} key={pressed.press} /> : null}
      {view.notice === null ? null : <p className={styles.note}>{tText(view.notice)}</p>}
      {view.apps.length === 0 ? (
        <p className={styles.state}>{t('ui.screen.apps.empty')}</p>
      ) : (
        <Surface elevation={1} padding="none" radius="lg">
          <div aria-label={t('ui.screen.apps.list')} className={styles.list} role="list">
            {view.apps.map((summary) => (
              <AppRow
                key={`${String(summary.app.state)}:${String(summary.app.index)}`}
                onOpen={() => {
                  navigation.navigate({ app: summary.app, kind: 'app' });
                }}
                onUninstall={() => {
                  uninstall(summary.app);
                }}
                summary={summary}
              />
            ))}
          </div>
        </Surface>
      )}
    </>
  );
};

// "What can go?": the installed apps, largest first, as the core lists and describes them. The filter "Not used for"
// is the core's: it applies it and answers the list. While a scan runs its card shows; then how far the measure of
// the apps got, until the list comes. Once a scan exists, and while none runs, the toolbar holds Scan again.
export const AppsScreen = (): JSX.Element => {
  const { scan } = useScanActions();
  const [filter, setFilter] = useState<Filter>('any');
  const { refusal, view } = useApps(unusedOf(filter));
  const known = useCore((state) => state.overview !== null);
  const scanned = useCore((state) => state.overview?.lastScan != null);
  const scanning = useCore((state) => state.status.state === 'scanning');

  return (
    <>
      <Toolbar
        actions={
          scanned && !scanning ? (
            <Button onClick={scan} variant="secondary">
              {t('ui.screen.scan.scan-again')}
            </Button>
          ) : undefined
        }
      />
      <PageHeader title={t('ui.screen.apps.title')} />
      <div className={styles.content}>
        <AppsAccess />
        {known && !scanned && !scanning ? (
          <div className={styles.state}>
            <p>{t('ui.screen.apps.no-scan')}</p>
            <Button onClick={scan} variant="primary">
              {t('ui.scan-hero.scan')}
            </Button>
          </div>
        ) : scanning ? (
          <div className={styles.scanning}>
            <ScanProgressCard />
          </div>
        ) : (
          <>
            <SegmentedControl<Filter>
              description={t('ui.screen.apps.filter.hint')}
              label={t('ui.screen.apps.filter.label')}
              onChange={setFilter}
              options={[
                { label: t('ui.screen.apps.filter.any'), value: 'any' },
                { label: t('ui.screen.apps.filter.three-months'), value: 'three-months' },
                { label: t('ui.screen.apps.filter.six-months'), value: 'six-months' },
                { label: t('ui.screen.apps.filter.a-year'), value: 'a-year' },
              ]}
              value={filter}
            />
            {refusal !== null ? (
              <p className={styles.state}>{tText(refusal.text)}</p>
            ) : view === null ? (
              <AppsMeasuring />
            ) : (
              <Listed view={view} />
            )}
          </>
        )}
      </div>
    </>
  );
};
