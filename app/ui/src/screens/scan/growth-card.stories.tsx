import type { JSX } from 'react';

import type { Growth } from '../../ipc/bindings.generated';

import { stories as storiesOf } from '../../gallery/story';
import { createNavigation, NavigationContext } from '../../state/navigation';
import { GROWTH, GROWTH_OF_A_FOLDER, GROWTH_OF_AN_APP_NOT_LISTED, ONLY_CLEANED } from '../../test/growth';
import { GrowthCard } from './growth-card';

const WIDTH = 820;

const card = (growth: Growth): { readonly render: () => JSX.Element; readonly width: number } => ({
  render: () => (
    <NavigationContext value={createNavigation()}>
      <GrowthCard growth={growth} />
    </NavigationContext>
  ),
  width: WIDTH,
});

// Clean up's card of what grew: five and more with what was cleaned, the same after a macOS update, one app Apps has no
// row of and one folder alone (no Open Apps), and the one line when something was only cleaned.
export const stories = storiesOf('GrowthCard', {
  appNotListed: card(GROWTH_OF_AN_APP_NOT_LISTED),
  fiveAndMore: card({ ...GROWTH, macos: null }),
  macosUpdated: card(GROWTH),
  oneFolder: card(GROWTH_OF_A_FOLDER),
  onlyCleaned: card(ONLY_CLEANED),
});
