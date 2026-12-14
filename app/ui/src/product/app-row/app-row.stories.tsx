import type { JSX } from 'react';

import type { AppSummary } from '../../ipc/bindings.generated';

import { stories as storiesOf } from '../../gallery/story';
import { setCoreDictionary } from '../../i18n';
import {
  APPS_DICTIONARY,
  MANAGED,
  NEEDS_ADMIN,
  notOfferedApp,
  OLD_EDITOR,
  OPEN_NOW,
  TWIN_CARRIER,
  TWIN_OLDER,
  UNDATED,
  VIDEO_STUDIO,
} from '../../test/apps-list';
import { GROWN_APP } from '../../test/growth';
import { AppRow } from './app-row';

const nothing = (): void => undefined;

// One row in a list's frame, as the Apps screen shows it; with `uninstall`, with its column of Uninstall….
const row = (
  summary: AppSummary,
  partsOpen = false,
  uninstall = false,
): { readonly render: () => JSX.Element; readonly width: number } => ({
  render: function Story(): JSX.Element {
    setCoreDictionary(APPS_DICTIONARY);

    return (
      <div role="list">
        <AppRow
          onOpen={nothing}
          partsOpen={partsOpen}
          summary={summary}
          {...(uninstall ? { onUninstall: nothing } : {})}
        />
      </div>
    );
  },
  width: 640,
});

// An app offered, one not used for long and with no version, one the core cannot date, one for every reason it is not
// offered, one whose data grew, the breakdown open, and with Uninstall…: an offered app, and the two copies of one app.
export const stories = storiesOf('AppRow', {
  carrierCopy: row(TWIN_CARRIER, false, true),
  grew: row(GROWN_APP, false, true),
  installedBy: row(MANAGED),
  locked: row(notOfferedApp('locked', 6, 'Notes Plus')),
  needsAdministrator: row(NEEDS_ADMIN),
  noDate: row(UNDATED),
  offered: row(VIDEO_STUDIO),
  offeredWithUninstall: row(VIDEO_STUDIO, false, true),
  olderCopy: row(TWIN_OLDER, false, true),
  open: row(OPEN_NOW),
  partsOpen: row(VIDEO_STUDIO, true),
  protected: row(notOfferedApp('protected', 7, 'Disk Guard')),
  tooManyFiles: row(notOfferedApp('too-many-files', 8, 'Game Hub')),
  unmeasured: row(notOfferedApp('unmeasured', 9, 'Mystery App')),
  unusedNoVersion: row(OLD_EDITOR),
});
