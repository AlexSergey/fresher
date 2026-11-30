import { type JSX, useEffect } from 'react';

import type { AppId } from '../../ipc/bindings.generated';

import { SizeText } from '../../design/data/size-text/size-text';
import { Notice } from '../../design/feedback/notice/notice';
import { ChevronLeft, Trash2 } from '../../design/icons/icons';
import { PageHeader } from '../../design/layout/page-header/page-header';
import { Toolbar } from '../../design/layout/toolbar/toolbar';
import { Button } from '../../design/primitives/button/button';
import { t, tText } from '../../i18n';
import { addedText } from '../../product/app-row/added-text';
import { FootprintList } from '../../product/footprint-list/footprint-list';
import { honestSize } from '../../product/sizes';
import { UninstallDialog } from '../../product/uninstall-dialog/uninstall-dialog';
import { useNavigation } from '../../state/navigation';
import { useCoreStore } from '../../state/store';
import { useAppInfo } from '../use-app-info';
import { AppManagementNotice } from './app-management-notice';
import styles from './app-screen.module.css';
import { NotOffered } from './not-offered';
import { useApp } from './use-app';
import { useUninstall } from './use-uninstall';

export type AppScreenProps = {
  readonly app: AppId;
};

// "What would this take with it?": one app's page. Its sentence and size, the notice about App Management, a link to each
// of its cleanable categories, every file it would lose, and when the core offers the uninstall, the button that opens
// its confirmation, where the choice is made. When it does not, the reason, and the one thing the user can do instead.
export const AppScreen = ({ app }: AppScreenProps): JSX.Element => {
  const store = useCoreStore();
  const { navigate } = useNavigation();
  const { detail, refusal, reload, stale } = useApp(app);
  const uninstall = useUninstall(app);
  const home = useAppInfo()?.home ?? null;
  const { refused } = uninstall;

  // A new scan made the id stale: the list has the app's new one.
  useEffect(() => {
    if (stale) {
      navigate({ kind: 'apps' });
    }
  }, [navigate, stale]);

  // The core refused the uninstall: what the page offers may have changed, so the page is read again.
  useEffect(() => {
    if (refused !== null) {
      reload();
    }
  }, [refused, reload]);

  const back = (
    <Button
      icon={ChevronLeft}
      onClick={() => {
        navigate({ kind: 'apps' });
      }}
      variant="ghost"
    >
      {t('ui.screen.app.back')}
    </Button>
  );

  if (detail === null) {
    return (
      <>
        <Toolbar title={back} />
        <PageHeader title={t('ui.screen.frame.nav.apps')} />
        <div className={styles.content}>
          <p className={styles.state}>
            {refusal !== null && !stale ? tText(refusal.text) : t('ui.screen.app.loading')}
          </p>
        </div>
      </>
    );
  }

  const { summary } = detail;

  return (
    <>
      <Toolbar title={back} />
      <PageHeader subtitle={tText(summary.summary)} title={summary.name} />
      <div className={styles.content}>
        <div className={styles.size}>
          {summary.version === null ? null : (
            <span className={styles.version}>
              {t('ui.product.app-row.version', { version: { kind: 'text', value: summary.version } })}
            </span>
          )}
          {summary.added === null ? null : <span className={styles.version}>{addedText(summary.added)}</span>}
          <SizeText {...honestSize(summary.sizes)} size="title-3" />
        </div>
        {refused === null ? null : (
          <Notice
            action={{
              label: t('ui.screen.app.dismiss'),
              onClick: () => {
                store.dispatch({ type: 'cleanup-dismissed' });
              },
            }}
            live
            title={t('ui.screen.app.refused')}
            tone="warning"
          >
            {tText(refused.text)}
          </Notice>
        )}
        {detail.notice === null ? null : <AppManagementNotice notice={detail.notice} />}
        {detail.categories.length === 0 ? null : (
          <section aria-label={t('ui.screen.app.part-of-it')} className={styles.part}>
            <h2 className={styles.heading}>{t('ui.screen.app.part-of-it')}</h2>
            <div className={styles.links}>
              {detail.categories.map((category) => (
                <Button
                  key={category}
                  onClick={() => {
                    navigate({ category, kind: 'category' });
                  }}
                >
                  {tText({ args: {}, key: `${category}.name` })}
                </Button>
              ))}
            </div>
          </section>
        )}
        <section aria-label={t('ui.screen.app.files')} className={styles.part}>
          <h2 className={styles.heading}>{t('ui.screen.app.files')}</h2>
          <FootprintList items={detail.items} />
          <p className={styles.note}>{tText({ args: {}, key: 'core.apps.other-names' })}</p>
        </section>
        {summary.offer.kind === 'offered' ? (
          <Button
            icon={Trash2}
            onClick={() => {
              uninstall.start(detail.choices);
            }}
            size="large"
            variant="primary"
          >
            {t('ui.screen.app.uninstall')}
          </Button>
        ) : (
          <NotOffered app={app} detail={detail} offer={summary.offer} />
        )}
      </div>
      {uninstall.dialog === null ? null : (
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
      )}
    </>
  );
};
