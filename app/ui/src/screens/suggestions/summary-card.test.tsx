import { fireEvent, render, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import type { SuggestionsTotal } from '../../ipc/bindings.generated';

import { SUGGESTION_TOTALS, SUGGESTIONS_TOTAL } from '../../test/suggestions-scan';
import { SummaryCard } from './summary-card';

// The ring's drawing has no roles: its arcs are found by their markers.
/* eslint-disable testing-library/no-node-access -- the ring's arcs are decoration, without roles */
const arcs = (): readonly Element[] => [...document.querySelectorAll('[data-ring="arcs"] [data-tone]')];
/* eslint-enable testing-library/no-node-access */

const TOOL_ONLY = SUGGESTION_TOTALS.filter(({ section }) => section === 'tool');
const TOOL_TOTAL: SuggestionsTotal = { lines: 1, sizes: { ...SUGGESTIONS_TOTAL.sizes, allocated: 1_048_576 } };
const NONE: SuggestionsTotal = { lines: 0, sizes: { ...SUGGESTIONS_TOTAL.sizes, allocated: 0 } };

const legendRow = (name: string): HTMLElement => {
  const row = within(screen.getByRole('list', { name: 'Sections' }))
    .getAllByRole('listitem')
    .find((item) => within(item).queryByText(name) !== null);

  if (row === undefined) {
    throw new Error(`no legend row for ${name}`);
  }

  return row;
};

describe('SummaryCard', () => {
  describe('negative cases', () => {
    it('draws nothing before a scan', () => {
      const { container } = render(<SummaryCard total={NONE} totals={[]} />);

      expect(container).toBeEmptyDOMElement();
    });

    it('draws nothing for sections that hold no line', () => {
      const { container } = render(
        <SummaryCard total={NONE} totals={SUGGESTION_TOTALS.map((total) => ({ ...total, lines: 0 }))} />,
      );

      expect(container).toBeEmptyDOMElement();
    });

    it('shows no ring for one section', () => {
      render(<SummaryCard total={TOOL_TOTAL} totals={TOOL_ONLY} />);

      expect(screen.queryByRole('img')).not.toBeInTheDocument();
      expect(screen.queryByRole('list', { name: 'Sections' })).not.toBeInTheDocument();
      expect(screen.getByText('1 thing Fresher found but does not tick')).toBeInTheDocument();
      expect(screen.getByText('1 MB')).toBeInTheDocument();
    });
  });

  describe('positive cases', () => {
    it('draws one arc per section in its colour, in the core order', () => {
      render(<SummaryCard total={SUGGESTIONS_TOTAL} totals={SUGGESTION_TOTALS} />);

      expect(arcs().map((arc) => arc.getAttribute('data-tone'))).toStrictEqual([
        'suggestion-step',
        'suggestion-tool',
        'suggestion-held',
        'suggestion-only-you',
        'suggestion-holder',
      ]);
      expect(screen.getByRole('img')).toHaveAccessibleName(
        'Suggestions by section: Needs a step from you 620 MB, Your tools 1 MB, Held back for now 1.2 GB, ' +
          'Only you can remove 155 MB, Your data and the system 46 GB',
      );
    });

    it('tells the core total in the centre and its lines in the title', () => {
      render(<SummaryCard total={SUGGESTIONS_TOTAL} totals={SUGGESTION_TOTALS} />);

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
      render(<SummaryCard total={SUGGESTIONS_TOTAL} totals={SUGGESTION_TOTALS} />);

      const rows = within(screen.getByRole('list', { name: 'Sections' })).getAllByRole('listitem');

      expect(rows.map((row) => row.textContent)).toStrictEqual([
        'Needs a step from you620 MB',
        'Your tools1 MB',
        'Held back for now1.2 GB',
        'Only you can remove155 MB',
        'Your data and the system46 GB',
      ]);
    });

    it('highlights a section on the ring while the pointer is on its legend row', () => {
      render(<SummaryCard total={SUGGESTIONS_TOTAL} totals={SUGGESTION_TOTALS} />);

      fireEvent.pointerEnter(legendRow('Your tools'));

      expect(legendRow('Your tools')).toHaveAttribute('data-highlighted');
      expect(arcs().filter((arc) => arc.hasAttribute('data-dimmed'))).toHaveLength(4);

      fireEvent.pointerLeave(legendRow('Your tools'));

      expect(arcs().filter((arc) => arc.hasAttribute('data-dimmed'))).toHaveLength(0);
    });
  });
});
