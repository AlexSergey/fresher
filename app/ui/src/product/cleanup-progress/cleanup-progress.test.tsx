import { fireEvent, render, screen } from '@testing-library/react';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { describe, expect, it, vi } from 'vitest';

import type { ItemStage } from '../../ipc/bindings.generated';

import { CleanupProgress, type CleanupProgressProps } from './cleanup-progress';

const here = import.meta.dirname;
const sources = ['cleanup-progress.tsx', 'cleanup-progress.module.css', 'time-text.ts'].map((file) =>
  readFileSync(path.join(here, file), 'utf8'),
);

const renderProgress = (props: Partial<CleanupProgressProps> = {}): ReturnType<typeof render> =>
  render(
    <CleanupProgress
      done={11}
      method="trash"
      now="Example: editor-cache"
      onStop={vi.fn()}
      progress={null}
      stopping={false}
      total={128}
      {...props}
    />,
  );

// The item in hand, the twelfth of the plan, for `seconds` in `stage`.
const inHand = (stage: ItemStage, seconds = 125): Pick<CleanupProgressProps, 'progress'> => ({
  progress: { index: 11, seconds, stage },
});

const STAGES: readonly (readonly [ItemStage, string])[] = [
  [{ kind: 'checking' }, 'Checking this item before it goes · 2 min'],
  [
    { gone: 12_400, kind: 'deleting', of: 50_000 },
    'This item so far: 12,400 of 50,000 files and folders deleted permanently · 2 min',
  ],
  [{ gone: 0, kind: 'deleting', of: 1 }, 'This item so far: 0 of 1 file or folder deleted permanently · 2 min'],
  [{ gone: 3, kind: 'moving-parts', of: 40 }, 'This item so far: 3 of 40 parts moved to the Trash · 2 min'],
  [{ gone: 0, kind: 'moving-parts', of: 1 }, 'This item so far: 0 of 1 part moved to the Trash · 2 min'],
  [{ kind: 'moving' }, 'macOS is moving this item, 2 min so far. Stop works when it is done.'],
  [{ kind: 'tool' }, "The item's own tool is removing it, 2 min so far. Stop works when it is done."],
];

describe('CleanupProgress', () => {
  describe('negative cases', () => {
    it('the progress has no motion', () => {
      renderProgress();

      for (const source of sources) {
        expect(source).not.toMatch(/AnimatedNumber|--stagger|--ease-settle|--glow|-glow\)|ScanSweep|AmbientLight/u);
      }
      expect(sources[1]).toMatch(/\[role='progressbar'\] > \* \{\s*transition: none;/u);
      expect(screen.getByRole('progressbar')).not.toHaveAttribute('data-indeterminate');
    });

    it('stop says stopping and cannot be pressed again', () => {
      const onStop = vi.fn();
      renderProgress({ onStop, stopping: true });

      fireEvent.click(screen.getByRole('button', { name: 'Stop' }));

      expect(onStop).not.toHaveBeenCalled();
      expect(screen.getByRole('status')).toHaveTextContent('Stopping…');
    });

    it('an item in hand that is not known shows no title', () => {
      renderProgress({ now: null });

      expect(screen.queryByText(/^Now:/u)).toBeNull();
    });

    it('a quick item shows no line, and its place is kept', () => {
      const { unmount } = renderProgress();
      const places = screen.getAllByRole('paragraph').length;

      expect(screen.queryByText(/this item|own tool/iu)).toBeNull();
      expect(sources[1]).toMatch(/\.item \{\s*min-height: var\(--type-body-line\);/u);
      unmount();

      renderProgress(inHand({ kind: 'moving' }));
      expect(screen.getAllByRole('paragraph')).toHaveLength(places);
    });

    it('the line is in no live region and not in the name of the card', () => {
      renderProgress(inHand({ gone: 12_400, kind: 'deleting', of: 50_000 }));
      const line = screen.getByText(/^This item so far/u);

      // eslint-disable-next-line testing-library/no-node-access -- no query finds the live regions around an element
      expect(line.closest('[aria-live], [role="status"], [role="alert"], [role="log"]')).toBeNull();
      expect(screen.getByRole('region')).toHaveAccessibleName('Moving 12 of 128 to the Trash…');
      expect(screen.getByRole('status')).toBeEmptyDOMElement();
    });

    it('a move of macOS and a tool show no count', () => {
      for (const kind of ['moving', 'tool'] as const) {
        const { unmount } = renderProgress(inHand({ kind }, 5));

        expect(screen.getByText(/so far/u).textContent.replace('5 s', '')).not.toMatch(/\d/u);
        unmount();
      }
    });

    it('a delete never counts parts, and a move never counts files', () => {
      const { unmount } = renderProgress(inHand({ gone: 3, kind: 'deleting', of: 40 }));
      expect(screen.getByText(/so far/u)).not.toHaveTextContent(/part/u);
      unmount();

      renderProgress(inHand({ gone: 3, kind: 'moving-parts', of: 40 }));
      expect(screen.getByText(/so far/u)).not.toHaveTextContent(/file|folder|deleted/u);
    });
  });

  describe('positive cases', () => {
    it('progress follows the items', () => {
      const { rerender } = renderProgress();

      expect(screen.getByRole('region', { name: 'Moving 12 of 128 to the Trash…' })).toBeInTheDocument();
      expect(screen.getByRole('progressbar')).toHaveAttribute('aria-valuenow', '9');
      expect(screen.getByText('Now: Example: editor-cache')).toBeInTheDocument();

      rerender(
        <CleanupProgress
          done={128}
          method="permanent"
          now={null}
          onStop={vi.fn()}
          progress={null}
          stopping={false}
          total={128}
        />,
      );

      expect(screen.getByText('Deleting 128 of 128…')).toBeInTheDocument();
      expect(screen.getByRole('progressbar')).toHaveAttribute('aria-valuenow', '100');
    });

    it.each(STAGES)('says what is done to an item in hand for long: %j', (stage, text) => {
      renderProgress(inHand(stage));

      expect(screen.getByText(text)).toBeInTheDocument();
    });

    it.each(STAGES)('says it is stopping beside the line: %j', (stage, text) => {
      renderProgress({ ...inHand(stage), stopping: true });

      expect(screen.getByText(text)).toBeInTheDocument();
      expect(screen.getByRole('status')).toHaveTextContent('Stopping…');
    });

    it('Stop asks once', () => {
      const onStop = vi.fn();
      renderProgress({ onStop });

      fireEvent.click(screen.getByRole('button', { name: 'Stop' }));

      expect(onStop).toHaveBeenCalledOnce();
    });
  });
});
