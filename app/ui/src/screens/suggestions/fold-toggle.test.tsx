import { act, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { HOVER_DELAY } from '../../design/primitives/tooltip/tooltip';
import { setCoreDictionary } from '../../i18n';
import { FoldToggle } from './fold-toggle';

const MB = 1_000_000;
const REASON = 'Some files could not be read, so the real size is a little bigger.';

// The row over 30 folded lines of at least 70 MB, once the pointer has rested on its plus.
const restOnPlus = (onlyUnlisted: boolean): void => {
  render(
    <FoldToggle
      count={30}
      nothingFrom={null}
      onlyUnlisted={onlyUnlisted}
      onToggle={() => undefined}
      open={false}
      sizes={{ allocated: 70 * MB, completeness: 'partial', logical: 70 * MB, reclaimable: 70 * MB }}
    >
      {null}
    </FoldToggle>,
  );
  const plus = screen.getByText('+');

  // `pointerenter` does not bubble: a browser fires it on the wrapper too.
  // eslint-disable-next-line testing-library/no-node-access -- the wrapper has no role to query by
  fireEvent.pointerEnter(plus.parentElement ?? plus);
  act(() => {
    vi.advanceTimersByTime(HOVER_DELAY);
  });
};

beforeEach(() => {
  vi.useFakeTimers();
  setCoreDictionary({ 'core.completeness.partial': REASON });
});

afterEach(() => {
  vi.useRealTimers();
});

describe('FoldToggle', () => {
  describe('negative cases', () => {
    it('does not say that files could not be read when some lines are only not listed', () => {
      restOnPlus(true);

      expect(screen.getByRole('button', { name: 'Show 30 more · at least 70 MB' })).toBeInTheDocument();
      expect(screen.queryByText(REASON)).not.toBeInTheDocument();
    });
  });

  describe('positive cases', () => {
    it('says that files could not be read when a folded line was not read in full', () => {
      restOnPlus(false);

      expect(screen.getByRole('button', { name: 'Show 30 more · at least 70 MB' })).toBeInTheDocument();
      expect(screen.getByText(REASON)).toBeInTheDocument();
    });
  });
});
