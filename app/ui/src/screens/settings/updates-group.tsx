import { type JSX, useEffect, useState } from 'react';

import { useAnnounce } from '../../design/feedback/announcer/announcer';
import { ExternalLink } from '../../design/icons/icons';
import { Surface } from '../../design/layout/surface/surface';
import { Button } from '../../design/primitives/button/button';
import { t } from '../../i18n';
import { failureOf, openWebsite } from '../../ipc';
import { useCoreStore } from '../../state/store';
import { copyText } from '../insight/copy-text';
import { useAppInfo } from '../use-app-info';
import screenStyles from './settings-screen.module.css';
import styles from './updates-group.module.css';

// The command a Homebrew install updates with; the user runs it, the app never does.
const HOMEBREW_UPGRADE = 'brew upgrade --cask fresher';

// How long the words beside Copy stay.
const MESSAGE_MS = 4000;

// The installed version, why the app never looks for a newer one itself, the button that opens the website's download
// section in the browser, and the Homebrew command to copy. Named by the page's heading.
export const UpdatesGroup = ({ headingId }: { readonly headingId: string }): JSX.Element => {
  const version = useAppInfo()?.version ?? null;
  const store = useCoreStore();
  const announce = useAnnounce();
  const [message, setMessage] = useState<null | string>(null);

  useEffect(() => {
    if (message === null) {
      return;
    }

    const timer = setTimeout(() => {
      setMessage(null);
    }, MESSAGE_MS);

    return (): void => {
      clearTimeout(timer);
    };
  }, [message]);

  const copy = (): void => {
    void copyText(HOMEBREW_UPGRADE).then((copied) => {
      const text = t(copied ? 'ui.insight.copied' : 'ui.insight.copy-failed');

      announce(text);
      setMessage(text);
    });
  };

  return (
    <section aria-labelledby={headingId} className={screenStyles.group}>
      <Surface elevation={1} padding="none">
        <div className={styles.main}>
          {version === null ? null : (
            <div className={styles.installed}>
              <span className={styles.label}>{t('ui.screen.settings.updates.installed')}</span>
              <p className={styles.version}>
                {t('ui.screen.settings.updates.version', { version: { kind: 'text', value: version } })}
              </p>
            </div>
          )}
          <div className={styles.check}>
            <h2 className={styles.heading}>{t('ui.screen.settings.updates.heading')}</h2>
            <p className={styles.text}>{t('ui.screen.settings.updates.text')}</p>
            <div className={styles.action}>
              <Button
                icon={ExternalLink}
                onClick={() => {
                  openWebsite().catch((error: unknown) => {
                    store.dispatch({ failure: failureOf(error), type: 'command-failed' });
                  });
                }}
                variant="primary"
              >
                {t('ui.screen.settings.updates.open')}
              </Button>
              <p className={styles.note}>{t('ui.screen.settings.updates.open.note')}</p>
            </div>
          </div>
        </div>
        <div className={styles.homebrew}>
          <p className={styles.note}>{t('ui.screen.settings.updates.homebrew')}</p>
          <div className={styles.action}>
            <code className={styles.command}>{HOMEBREW_UPGRADE}</code>
            <Button onClick={copy} size="small">
              {t('ui.insight.copy')}
            </Button>
            {message === null ? null : <span className={styles.message}>{message}</span>}
          </div>
        </div>
      </Surface>
    </section>
  );
};
