import { useMemo } from 'react';

import type { NodeId } from '../ipc/bindings.generated';

import { type MenuItem, SEPARATOR } from '../design/primitives/menu/menu';
import { t } from '../i18n';
import { failureOf, revealNode } from '../ipc';
import { useCoreStore } from '../state/store';
import { useIgnoreCommands } from './settings/use-ignore-commands';

// The menu of a Largest row (Files, Folders, Browse), as Scan's rows have it: Show in Finder, then Ignore this item.
// Both name the row by its node; the core holds the path. An ignored row leaves every list when the ignore list
// changes, and Settings → Ignored brings it back.
export const useLargestRowMenu = (): ((node: NodeId) => readonly MenuItem[]) => {
  const store = useCoreStore();
  const commands = useIgnoreCommands();

  return useMemo(
    () =>
      (node: NodeId): readonly MenuItem[] => [
        {
          key: 'reveal',
          label: t('ui.finding-list.reveal'),
          onSelect: (): void => {
            revealNode(node).catch((error: unknown) => {
              store.dispatch({ failure: failureOf(error), type: 'command-failed' });
            });
          },
        },
        SEPARATOR,
        {
          key: 'ignore',
          label: t('ui.finding-list.ignore'),
          onSelect: (): void => {
            commands.ignore({ kind: 'node', node });
          },
        },
      ],
    [commands, store],
  );
};
