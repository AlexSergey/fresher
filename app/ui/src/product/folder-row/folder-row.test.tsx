import { fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import type { FolderRow as FolderRowData } from '../../ipc/bindings.generated';

import { setCoreDictionary } from '../../i18n';
import { FOLDERS, LARGEST_DICTIONARY } from '../../test/largest-scan';
import { FolderRow } from './folder-row';

const ROWS: readonly FolderRowData[] = FOLDERS.rows;
const [PLAIN, PROJECT, , WITHHELD] = ROWS as readonly [FolderRowData, FolderRowData, FolderRowData, FolderRowData];

const MENU = [
  { key: 'reveal', label: 'Show in Finder', onSelect: vi.fn() },
  { key: 'ignore', label: 'Ignore this item', onSelect: vi.fn() },
];

const inList = (row: React.JSX.Element): void => {
  render(<div role="list">{row}</div>);
};

beforeEach(() => {
  setCoreDictionary(LARGEST_DICTIONARY);
});

describe('FolderRow', () => {
  describe('negative cases', () => {
    it('shows no checkbox without a way to tick it', () => {
      inList(<FolderRow menu={MENU} row={PLAIN} />);

      expect(screen.queryByRole('checkbox')).not.toBeInTheDocument();
    });

    it('a withheld row has no checkbox and says why in place of its age', () => {
      inList(<FolderRow menu={MENU} onToggle={vi.fn()} row={WITHHELD} />);

      expect(screen.queryByRole('checkbox')).not.toBeInTheDocument();
      expect(screen.getByText('Part of it is on Clean up. Open it to choose the rest.')).toBeVisible();
      expect(screen.queryByText(/Not changed for/u)).not.toBeInTheDocument();
      expect(screen.getByRole('listitem')).not.toHaveAttribute('data-selected');
    });

    it('a withheld row is never shown selected', () => {
      inList(<FolderRow checked menu={MENU} onToggle={vi.fn()} row={WITHHELD} />);

      expect(screen.getByRole('listitem')).not.toHaveAttribute('data-selected');
    });

    it('shows no project badge for a folder that is no project', () => {
      inList(<FolderRow menu={MENU} row={PLAIN} />);

      expect(screen.queryByText('Project')).not.toBeInTheDocument();
    });
  });

  describe('positive cases', () => {
    it('ticks an offered row from its checkbox, named after the folder and its size', () => {
      const onToggle = vi.fn();
      inList(<FolderRow menu={MENU} onToggle={onToggle} row={PLAIN} />);

      fireEvent.click(screen.getByRole('checkbox', { name: 'Choose Archive, 16 GB' }));

      expect(onToggle).toHaveBeenCalledOnce();
    });

    it('shows a ticked row checked and selected', () => {
      inList(<FolderRow checked menu={MENU} onToggle={vi.fn()} row={PLAIN} />);

      expect(screen.getByRole('checkbox')).toBeChecked();
      expect(screen.getByRole('listitem')).toHaveAttribute('data-selected', 'true');
    });

    it('shows the name, the place and the size', () => {
      inList(<FolderRow menu={MENU} row={PROJECT} />);

      expect(screen.getByText('old-app')).toBeVisible();
      expect(screen.getByTitle('~/Code')).toBeVisible();
      // The size is drawn once and read once: the first match is the drawn one.
      expect(screen.getAllByText('13 GB')[0]).toBeVisible();
    });

    it('says the months it was left alone', () => {
      inList(<FolderRow menu={MENU} row={PROJECT} />);

      expect(screen.getByText('Not changed for 14 months. Open it in the Finder to decide.')).toBeVisible();
    });

    it('says the years it was left alone', () => {
      inList(<FolderRow menu={MENU} row={PLAIN} />);

      expect(screen.getByText('Not changed for 3 years. Open it in the Finder to decide.')).toBeVisible();
    });

    it('says one month in the singular', () => {
      inList(<FolderRow menu={MENU} row={{ ...PLAIN, leftFor: { count: 1, unit: 'months' } }} />);

      expect(screen.getByText('Not changed for 1 month. Open it in the Finder to decide.')).toBeVisible();
    });

    it('shows the project badge', () => {
      inList(<FolderRow menu={MENU} row={PROJECT} />);

      expect(screen.getByText('Project')).toBeVisible();
    });

    it('opens its menu from the options button, named after the folder', () => {
      const onSelect = vi.fn();
      inList(<FolderRow menu={[{ key: 'reveal', label: 'Show in Finder', onSelect }]} row={PLAIN} />);

      fireEvent.click(screen.getByRole('button', { name: 'Options for Archive' }));
      fireEvent.click(screen.getByRole('menuitem', { name: 'Show in Finder' }));

      expect(onSelect).toHaveBeenCalledOnce();
    });
  });
});
