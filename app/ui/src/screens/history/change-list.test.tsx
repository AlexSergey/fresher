import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ChangeList } from './change-list';

const line = (
  by: number,
): {
  readonly icon: null;
  readonly key: string;
  readonly moved: { readonly by: number; readonly direction: 'grew' };
  readonly name: string;
} => ({
  icon: null,
  key: String(by),
  moved: { by, direction: 'grew' },
  name: `Line ${String(by)}`,
});

describe('ChangeList', () => {
  describe('negative cases', () => {
    it('draws nothing without a line', () => {
      const { container } = render(<ChangeList heading="Places" lines={[]} more={3} />);

      expect(container).toBeEmptyDOMElement();
    });

    it('keeps every bar at its narrowest, never NaN, when no line moved', () => {
      render(<ChangeList heading="Places" lines={[line(0), line(0)]} more={0} />);

      // eslint-disable-next-line testing-library/no-node-access -- the bars are decoration, the number beside each says it
      const bars = screen.getByRole('list').querySelectorAll<HTMLElement>('[data-bar]');

      expect([...bars].map((bar) => bar.style.width)).toEqual(['2%', '2%']);
    });
  });

  describe('positive cases', () => {
    it('sizes each bar against the largest move', () => {
      render(<ChangeList heading="Places" lines={[line(100), line(50)]} more={0} />);

      // eslint-disable-next-line testing-library/no-node-access -- the bars are decoration, the number beside each says it
      const bars = screen.getByRole('list').querySelectorAll<HTMLElement>('[data-bar]');

      expect([...bars].map((bar) => bar.style.width)).toEqual(['100%', '50%']);
    });
  });
});
