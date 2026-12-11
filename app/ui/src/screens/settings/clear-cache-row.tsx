import { type JSX, useState } from 'react';

import type { OwnData } from '../../ipc/bindings.generated';

import { Button } from '../../design/primitives/button/button';
import { t } from '../../i18n';
import { clearScanCache, failureOf } from '../../ipc';
import { useCore, useCoreStore } from '../../state/store';
import styles from './settings-screen.module.css';

type ClearCacheRowProps = {
  readonly onCleared: (own: OwnData) => void;
};

// "Clear the scan cache": the core forgets what it remembers of the last scan. Not a setting, so read-only settings do
// not disable it; a scan or a cleanup running does, and so does its own call.
export const ClearCacheRow = ({ onCleared }: ClearCacheRowProps): JSX.Element => {
  const store = useCoreStore();
  const busy = useCore((state) => state.status.state !== 'idle' || state.cleanup.kind === 'running');
  const [clearing, setClearing] = useState(false);
  const [cleared, setCleared] = useState(false);
  const [wasBusy, setWasBusy] = useState(busy);

  // A scan or a cleanup that starts after the clear may fill the cache again: "empty" is no longer known.
  if (wasBusy !== busy) {
    setWasBusy(busy);
    if (busy) {
      setCleared(false);
    }
  }

  const clear = (): void => {
    setClearing(true);
    clearScanCache().then(
      (own) => {
        setClearing(false);
        setCleared(true);
        onCleared(own);
      },
      (error: unknown) => {
        setClearing(false);
        store.dispatch({ failure: failureOf(error), type: 'command-failed' });
      },
    );
  };

  return (
    <div className={styles.line}>
      <span className={styles.lineText}>
        <span>{t('ui.screen.settings.own-data.clear-cache.title')}</span>
        <span className={styles.groupText}>
          {cleared
            ? t('ui.screen.settings.own-data.clear-cache.done')
            : t('ui.screen.settings.own-data.clear-cache.text')}
        </span>
      </span>
      <Button disabled={busy || clearing} onClick={clear} size="small" variant="secondary">
        {t('ui.screen.settings.own-data.clear-cache.action')}
      </Button>
    </div>
  );
};
