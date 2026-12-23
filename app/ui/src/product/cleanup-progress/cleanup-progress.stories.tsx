import type { JSX } from 'react';

import type { ItemStage } from '../../ipc/bindings.generated';

import { stories as storiesOf } from '../../gallery/story';
import { CleanupProgress, type CleanupProgressProps } from './cleanup-progress';

const ignore = (): void => undefined;

const progress = (props: Partial<CleanupProgressProps>): (() => JSX.Element) =>
  function Story(): JSX.Element {
    return (
      <CleanupProgress
        done={0}
        method="trash"
        now="Example: editor-cache"
        onStop={ignore}
        progress={null}
        stopping={false}
        total={128}
        {...props}
      />
    );
  };

// The twelfth item of the plan, in hand for `seconds` in `stage`.
const inHand = (stage: ItemStage, seconds: number, props: Partial<CleanupProgressProps> = {}): (() => JSX.Element) =>
  progress({ done: 11, progress: { index: 11, seconds, stage }, ...props });

export const stories = storiesOf('CleanupProgress', {
  deleting: {
    render: progress({ done: 40, method: 'permanent', now: 'Example: installer.dmg' }),
    surface: 'raised',
    width: 640,
  },
  early: { render: progress({ done: 11 }), surface: 'raised', width: 640 },
  'item-checking': { render: inHand({ kind: 'checking' }, 5), surface: 'raised', width: 640 },
  'item-deleting': {
    render: inHand({ gone: 12_400, kind: 'deleting', of: 50_000 }, 125, { method: 'permanent' }),
    surface: 'raised',
    width: 640,
  },
  // The longest line, while the cleanup is stopping.
  'item-deleting-stopping': {
    render: inHand({ gone: 1_204_518, kind: 'deleting', of: 1_350_000 }, 7320, { method: 'permanent', stopping: true }),
    surface: 'raised',
    width: 640,
  },
  'item-moving': { render: inHand({ kind: 'moving' }, 42), surface: 'raised', width: 640 },
  'item-moving-parts': {
    render: inHand({ gone: 3, kind: 'moving-parts', of: 40 }, 59),
    surface: 'raised',
    width: 640,
  },
  'item-tool': {
    render: inHand({ kind: 'tool' }, 90, { now: 'Example: image' }),
    surface: 'raised',
    width: 640,
  },
  late: { render: progress({ done: 120, now: 'Example: browser-cache' }), surface: 'raised', width: 640 },
  stopping: { render: progress({ done: 64, stopping: true }), surface: 'raised', width: 640 },
});
