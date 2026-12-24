import { fireEvent, render, screen, within } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import type { SuggestionsTotal } from '../../ipc/bindings.generated';

import { SMALL_TOTAL, SMALL_TOTALS, SUGGESTION_TOTALS, SUGGESTIONS_TOTAL } from '../../test/suggestions-scan';
import { SummaryCard } from './summary-card';

// The ring's drawing has no roles: its arcs are found by their markers.
/* eslint-disable testing-library/no-node-access -- the ring's arcs are decoration, without roles */
const arcs = (): readonly Element[] => [...document.querySelectorAll('[data-ring="arcs"] [data-tone]')];
/* eslint-enable testing-library/no-node-access */

const TOOL_ONLY = SUGGESTION_TOTALS.filter(({ section }) => section === 'tool');
const TOOL_TOTAL: SuggestionsTotal = {
  lines: 1,
  notable: 1,
  sizes: { ...SUGGESTIONS_TOTAL.sizes, allocated: 1_048_576 },
};
const NONE: SuggestionsTotal = { lines: 0, notable: 0, sizes: { ...SUGGESTIONS_TOTAL.sizes, allocated: 0 } };

const legendRow = (name: string): HTMLElement =>
  within(screen.getByRole('list', { name: 'Sections' })).getByRole('button', { name });

const dimmed = (): readonly Element[] => arcs().filter((arc) => arc.hasAttribute('data-dimmed'));

describe('SummaryCard', () => {
  describe('negative cases', () => {
    it('draws nothing before a scan', () => {
      const { container } = render(<SummaryCard onOpen={vi.fn()} total={NONE} totals={[]} />);

      expect(container).toBeEmptyDOMElement();
    });

    it('draws nothing for sections that hold no line', () => {
      const { container } = render(
        <SummaryCard
          onOpen={vi.fn()}
          total={NONE}
          totals={SUGGESTION_TOTALS.map((total) => ({ ...total, lines: 0, notable: 0 }))}
        />,
      );

      expect(container).toBeEmptyDOMElement();
    });

    it('tells there are only small things when no line is notable, with no count and no size', () => {
      render(<SummaryCard onOpen={vi.fn()} total={SMALL_TOTAL} totals={SMALL_TOTALS} />);

      expect(screen.getByText('Only small things')).toBeInTheDocument();
      expect(screen.queryByText(/bytes|KB|MB/u)).not.toBeInTheDocument();
      expect(screen.queryByRole('img')).not.toBeInTheDocument();
      expect(screen.queryByText(/Fresher found but does not tick/u)).not.toBeInTheDocument();
    });

    it('tells the same for one section alone', () => {
      render(<SummaryCard onOpen={vi.fn()} total={SMALL_TOTAL} totals={SMALL_TOTALS.slice(0, 1)} />);

      expect(screen.getByText('Only small things')).toBeInTheDocument();
    });

    it('leaves a section with only small lines out of the ring and the legend', () => {
      const totals = SUGGESTION_TOTALS.map((total) =>
        total.section === 'held-back'
          ? { ...total, notable: 0, sizes: { ...total.sizes, allocated: 0, logical: 0, reclaimable: 0 } }
          : total,
      );
      render(<SummaryCard onOpen={vi.fn()} total={SUGGESTIONS_TOTAL} totals={totals} />);

      expect(arcs()).toHaveLength(4);
      expect(screen.queryByRole('button', { name: /^Held back/u })).not.toBeInTheDocument();
    });

    it('shows no ring for one section', () => {
      render(<SummaryCard onOpen={vi.fn()} total={TOOL_TOTAL} totals={TOOL_ONLY} />);

      expect(screen.queryByRole('img')).not.toBeInTheDocument();
      expect(screen.queryByRole('list', { name: 'Sections' })).not.toBeInTheDocument();
      expect(screen.getByText('1 thing Fresher found but does not tick')).toBeInTheDocument();
      expect(screen.getByText('1 MB')).toBeInTheDocument();
    });
  });

  describe('positive cases', () => {
    it('counts the notable lines in the title, not every line', () => {
      render(<SummaryCard onOpen={vi.fn()} total={{ ...SUGGESTIONS_TOTAL, notable: 5 }} totals={SUGGESTION_TOTALS} />);

      expect(screen.getByText('5 things Fresher found but does not tick')).toBeInTheDocument();
    });

    it('draws one arc per section in its colour, in the core order', () => {
      render(<SummaryCard onOpen={vi.fn()} total={SUGGESTIONS_TOTAL} totals={SUGGESTION_TOTALS} />);

      expect(arcs().map((arc) => arc.getAttribute('data-tone'))).toStrictEqual([
        'suggestion-step',
        'suggestion-tool',
        'suggestion-held',
        'suggestion-only-you',
        'suggestion-holder',
      ]);
      expect(screen.getByRole('img')).toHaveAccessibleName(
        'Suggestions by section: Needs a step 620 MB, Your tools 1 MB, Held back 1.2 GB, ' +
          'Only you 155 MB, Your data 46 GB',
      );
    });

    it('tells the core total in the centre and its lines in the title', () => {
      render(<SummaryCard onOpen={vi.fn()} total={SUGGESTIONS_TOTAL} totals={SUGGESTION_TOTALS} />);

      expect(screen.getByText('48 GB')).toBeInTheDocument();
      expect(screen.getByText('yours to decide')).toBeInTheDocument();
      expect(screen.getByText('8 things Fresher found but does not tick')).toBeInTheDocument();
      expect(
        screen.getByText(
          'Each one says what to do. None of it is in “can be freed”, and Fresher removes none of it on its own.',
        ),
      ).toBeInTheDocument();
    });

    it('lists every section with its size in the legend, in the core order', () => {
      render(<SummaryCard onOpen={vi.fn()} total={SUGGESTIONS_TOTAL} totals={SUGGESTION_TOTALS} />);

      const rows = within(screen.getByRole('list', { name: 'Sections' })).getAllByRole('listitem');

      expect(rows.map((row) => row.textContent)).toStrictEqual([
        'Needs a step 620 MB',
        'Your tools 1 MB',
        'Held back 1.2 GB',
        'Only you 155 MB',
        'Your data 46 GB',
      ]);
    });

    it('names a legend row by its section and its size', () => {
      render(<SummaryCard onOpen={vi.fn()} total={SUGGESTIONS_TOTAL} totals={SUGGESTION_TOTALS} />);

      expect(legendRow('Held back 1.2 GB')).toBeInTheDocument();
    });

    it('asks to open the section whose legend row is pressed', () => {
      const onOpen = vi.fn();
      render(<SummaryCard onOpen={onOpen} total={SUGGESTIONS_TOTAL} totals={SUGGESTION_TOTALS} />);

      fireEvent.click(legendRow('Held back 1.2 GB'));

      expect(onOpen.mock.calls).toEqual([['held-back']]);
    });

    it('highlights a section on the ring while the pointer is on its legend row', () => {
      render(<SummaryCard onOpen={vi.fn()} total={SUGGESTIONS_TOTAL} totals={SUGGESTION_TOTALS} />);
      const row = legendRow('Your tools 1 MB');

      fireEvent.pointerEnter(row);

      expect(row).toHaveAttribute('data-highlighted');
      expect(dimmed()).toHaveLength(4);

      fireEvent.pointerLeave(row);

      expect(dimmed()).toHaveLength(0);
    });

    it('highlights it while the row has the focus, also after the pointer left another row', () => {
      render(<SummaryCard onOpen={vi.fn()} total={SUGGESTIONS_TOTAL} totals={SUGGESTION_TOTALS} />);
      const row = legendRow('Your tools 1 MB');
      const other = legendRow('Held back 1.2 GB');

      fireEvent.focus(row);
      fireEvent.pointerEnter(other);

      expect(other).toHaveAttribute('data-highlighted');
      expect(row).not.toHaveAttribute('data-highlighted');

      fireEvent.pointerLeave(other);

      expect(row).toHaveAttribute('data-highlighted');
      expect(dimmed()).toHaveLength(4);

      fireEvent.blur(row);

      expect(dimmed()).toHaveLength(0);
    });
  });
});
