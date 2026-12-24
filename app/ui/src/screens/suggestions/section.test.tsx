import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import type { SuggestionTotal } from '../../ipc/bindings.generated';

import { Section } from './section';

const BYTES = 1_210_000_000;
const HELD: SuggestionTotal = {
  lines: 2,
  notable: 2,
  section: 'held-back',
  sizes: { allocated: BYTES, completeness: 'complete', logical: BYTES, reclaimable: BYTES },
};

describe('Section', () => {
  describe('negative cases', () => {
    it('renders nothing when empty', () => {
      const { container } = render(
        <Section total={{ ...HELD, lines: 0, notable: 0 }}>
          <p>a line</p>
        </Section>,
      );

      expect(container).toBeEmptyDOMElement();
    });

    it('tells no size when every line is small', () => {
      render(<Section total={{ ...HELD, notable: 0, sizes: { ...HELD.sizes, allocated: 0 } }} />);

      expect(screen.getByRole('region', { name: 'Held back for now' })).not.toHaveTextContent(/bytes|KB|MB|GB/u);
    });
  });

  describe('positive cases', () => {
    it('is a region named by its title, with its line and its size', () => {
      render(<Section total={HELD} />);

      const region = screen.getByRole('region', { name: 'Held back for now' });

      expect(region).toHaveTextContent('· Tick one to remove it, at High');
      expect(region).toHaveTextContent('1.2 GB');
      expect(region).toHaveAttribute('data-section', 'held-back');
    });

    it('renders its lines under its heading', () => {
      render(
        <Section total={HELD}>
          <p>a line</p>
        </Section>,
      );

      expect(screen.getByRole('region', { name: 'Held back for now' })).toContainElement(screen.getByText('a line'));
    });
  });
});
