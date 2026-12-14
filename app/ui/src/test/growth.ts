import type { AppSummary, Growth, Overview } from '../ipc/bindings.generated';

import { VIDEO_STUDIO } from './apps-list';
import { DEMO_OVERVIEW } from './demo-scan';

// What grew since an earlier scan, as the core tells it beside the demo scan: the largest first, at most five, the
// others counted. Shared by the unit tests, the gallery and the e2e mock.

const MB = 1_000_000;
const GB = 1_000 * MB;

// The earlier scan: 24 December 2024 at noon (UTC), eight days before the demo scan.
export const SINCE = 1_735_041_600;

// Two more than the five told, macOS updated in between, and two categories the user cleaned.
export const GROWTH: Growth = {
  categories: [
    { by: 1_200 * MB, category: 'demo.caches', cleaned: 3_200 * MB },
    { by: 0, category: 'demo.downloads', cleaned: 800 * MB },
  ],
  cleaned: 4 * GB,
  largest: [
    { by: 3_100 * MB, kind: 'app', listed: true, name: 'Recorder' },
    { by: 1_700 * MB, kind: 'folder', listed: false, name: 'Recordings' },
    { by: 940 * MB, kind: 'app', listed: true, name: 'Video Studio' },
    {
      by: 412 * MB,
      kind: 'folder',
      listed: false,
      name: 'Interviews with every guest of the second season, uncut and unsorted',
    },
    { by: 120 * MB, kind: 'app', listed: true, name: 'Chat' },
  ],
  macos: '27.2',
  more: 2,
  since: SINCE,
};

// One folder and nothing else.
export const GROWTH_OF_A_FOLDER: Growth = {
  categories: [],
  cleaned: 0,
  largest: [{ by: 1_700 * MB, kind: 'folder', listed: false, name: 'Recordings' }],
  macos: null,
  more: 0,
  since: SINCE,
};

// One app Apps has no row of, such as Apple's own.
export const GROWTH_OF_AN_APP_NOT_LISTED: Growth = {
  ...GROWTH_OF_A_FOLDER,
  largest: [{ by: 1_700 * MB, kind: 'app', listed: false, name: 'Photos' }],
};

// Nothing grew, and something was cleaned.
export const ONLY_CLEANED: Growth = { ...GROWTH_OF_A_FOLDER, cleaned: 4 * GB, largest: [] };

export const GROWN_OVERVIEW: Overview = { ...DEMO_OVERVIEW, growth: GROWTH };

// An app whose data grew.
export const GROWN_APP: AppSummary = { ...VIDEO_STUDIO, grew: { by: 940 * MB, since: SINCE } };
