import { type JSX, use } from 'react';

import type { IgnoredEntry } from '../../ipc/bindings.generated';

import { PathFormContext } from '../../design/data/path-text/path-form';
import { PathText } from '../../design/data/path-text/path-text';
import { Surface } from '../../design/layout/surface/surface';
import { Button } from '../../design/primitives/button/button';
import { t, tText } from '../../i18n';
import { shortPath } from '../../product/paths/short-path';
import { useAppInfo } from '../use-app-info';
import styles from './settings-screen.module.css';
import { useIgnoreCommands } from './use-ignore-commands';

type IgnoredItemsProps = {
  readonly categories: readonly string[];
  readonly paths: readonly string[];
  readonly readOnly: boolean;
};

// Plan 005's lists: kinds of items by their name and single items by their path, each with Restore. A path shows from
// `~`, cut in the middle to fit, the full path in its tooltip; the button's accessible name says what it restores.
export const IgnoredItems = ({ categories, paths, readOnly }: IgnoredItemsProps): JSX.Element => {
  const commands = useIgnoreCommands();
  const home = useAppInfo()?.home ?? null;
  // The button names the path the way the page writes it.
  const form = use(PathFormContext);
  const restoreButton = (entry: IgnoredEntry, name: string): JSX.Element => (
    <span className={styles.lineActions}>
      <Button
        aria-label={t('ui.screen.settings.ignored.restore', { name: { kind: 'text', value: name } })}
        disabled={readOnly}
        onClick={() => {
          commands.restore(entry);
        }}
        size="small"
        variant="secondary"
      >
        {t('ui.screen.settings.ignored.restore-short')}
      </Button>
    </span>
  );

  return (
    <Surface elevation={1} padding="none">
      <div className={styles.rows}>
        {categories.length === 0 && paths.length === 0 ? (
          <p className={styles.line}>{t('ui.screen.settings.ignored.empty')}</p>
        ) : null}
        {categories.map((category) => {
          const name = tText({ args: {}, key: `${category}.name` });

          return (
            <div className={styles.line} key={category}>
              <span>{name}</span>
              {restoreButton({ category, kind: 'category' }, name)}
            </div>
          );
        })}
        {paths.map((path) => (
          <div className={styles.line} key={path}>
            <span className={styles.linePath}>
              <PathText display={shortPath(path, home)} path={path} />
            </span>
            {restoreButton({ kind: 'path', path }, form(path))}
          </div>
        ))}
      </div>
    </Surface>
  );
};
