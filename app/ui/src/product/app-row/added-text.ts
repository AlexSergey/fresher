import type { Timestamp } from '../../ipc/bindings.generated';

import { t } from '../../i18n';

// When an app's bundle was added to the Mac, its date written as the core's dates are.
export const addedText = (added: Timestamp): string =>
  t('ui.product.app-row.added', { date: { kind: 'date', value: added } });
