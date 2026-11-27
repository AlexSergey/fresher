import { type JSX, useState } from 'react';

import type { AppDetail, CleanupPlanView, UninstallChoice } from '../../ipc/bindings.generated';

import { stories as storiesOf } from '../../gallery/story';
import { setCoreDictionary } from '../../i18n';
import { TWIN_CARRIER_DETAIL, TWIN_OLDER_DETAIL, uninstallPlanOf, uninstallRefusedPlanOf } from '../../test/app-detail';
import { APPS_DICTIONARY } from '../../test/apps-list';
import { CLEANUP_DICTIONARY } from '../../test/cleanup-plan';
import { FINDING_DICTIONARY } from '../../test/finding-fixtures';
import { UninstallDialog } from './uninstall-dialog';
import styles from './uninstall-dialog.stories.module.css';

const ignore = (): void => undefined;

const HOME = '/Users/someone';

// The open dialog of `detail` over its page, `chosen` with `plan` (`null`: its list is being read). A switch shows the
// other choice's plan, as the core would answer it.
const open = (
  detail: AppDetail,
  chosen: UninstallChoice,
  plan: CleanupPlanView | null,
): { readonly render: () => JSX.Element; readonly width: number } => ({
  render: function Story(): JSX.Element {
    setCoreDictionary({ ...FINDING_DICTIONARY, ...CLEANUP_DICTIONARY, ...APPS_DICTIONARY });
    const [shown, setShown] = useState({ chosen, plan });

    return (
      <div className={styles.stage}>
        <p className={styles.behind}>{detail.summary.name}</p>
        <UninstallDialog
          choices={detail.choices}
          chosen={shown.chosen}
          home={HOME}
          onCancel={ignore}
          onChoose={(choice) => {
            setShown({ chosen: choice, plan: uninstallPlanOf(detail, choice) });
          }}
          onConfirm={ignore}
          open
          plan={shown.plan}
        />
      </div>
    );
  },
  width: 1052,
});

// The copy macOS opens with keep-data and with everything (the other copy among its files), the older copy's one
// choice, the list being read after a switch, and a refused part that leaves the whole item out.
export const stories = storiesOf('UninstallDialog', {
  everything: open(TWIN_CARRIER_DETAIL, 'everything', uninstallPlanOf(TWIN_CARRIER_DETAIL, 'everything')),
  keepData: open(TWIN_CARRIER_DETAIL, 'keep-data', uninstallPlanOf(TWIN_CARRIER_DETAIL, 'keep-data')),
  olderCopy: open(TWIN_OLDER_DETAIL, 'keep-data', uninstallPlanOf(TWIN_OLDER_DETAIL, 'keep-data')),
  partLeftOut: open(
    TWIN_CARRIER_DETAIL,
    'keep-data',
    uninstallRefusedPlanOf(
      TWIN_CARRIER_DETAIL,
      'keep-data',
      `${HOME}/Library/LaunchAgents/com.example.editor.helper.plist`,
    ),
  ),
  reading: open(TWIN_CARRIER_DETAIL, 'everything', null),
});
