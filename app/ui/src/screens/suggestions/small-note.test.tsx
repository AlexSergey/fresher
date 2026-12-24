import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import { SmallNote } from './small-note';

const MIN = 100_000_000;

describe('SmallNote', () => {
  describe('negative cases', () => {
    it('draws nothing when no small line is left out', () => {
      const { container } = render(<SmallNote count={0} minSize={MIN} nothing onSettings={vi.fn()} />);

      expect(container).toBeEmptyDOMElement();
    });

    it('does not say that nothing is large beside listed lines', () => {
      render(<SmallNote count={1} minSize={MIN} nothing={false} onSettings={vi.fn()} />);

      expect(screen.getByText('1 smaller than 100 MB is not listed.')).toBeInTheDocument();
      expect(screen.queryByText(/Nothing here takes/u)).toBeNull();
    });
  });

  describe('positive cases', () => {
    it('says that nothing is large, then how many are not listed', () => {
      render(<SmallNote count={3} minSize={MIN} nothing onSettings={vi.fn()} />);

      expect(screen.getByText('Nothing here takes 100 MB or more.')).toBeInTheDocument();
      expect(screen.getByText(/3 smaller than 100 MB are not listed\./u)).toBeInTheDocument();
    });

    it('leads to the setting', () => {
      const onSettings = vi.fn();
      render(<SmallNote count={3} minSize={MIN} nothing={false} onSettings={onSettings} />);

      fireEvent.click(screen.getByRole('button', { name: 'Change in Settings' }));

      expect(onSettings).toHaveBeenCalledOnce();
    });
  });
});
