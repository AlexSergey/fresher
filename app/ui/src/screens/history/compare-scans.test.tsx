import { act, fireEvent, screen, within } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import type { ScanComparison, ScanPair } from '../../ipc/bindings.generated';

import { setMotion } from '../../test/animation';
import {
  compareHistoryScans,
  COMPARISON,
  COMPARISON_NOTES,
  COMPARISON_NOTHING,
  HISTORY,
  HISTORY_SCANS,
} from '../../test/history';
import { renderHistory } from '../../test/render-history';
import { CompareScans } from './compare-scans';
import { useHistory } from './use-history';

const Harness = (): null | React.JSX.Element => {
  const { choose, comparing, comparison, history, pair } = useHistory();

  return history === null || pair === null ? null : (
    <CompareScans busy={comparing} comparison={comparison} onChoose={choose} pair={pair} scans={history.scans} />
  );
};

const show = (comparison?: null | ScanComparison): ReturnType<typeof renderHistory> =>
  renderHistory(<Harness />, comparison === undefined ? {} : { compareScans: () => comparison });

const NOT_LISTED = /^Some places are not listed here, such as Library, macOS and folders that Finder hides/u;

const scanAt = (index: number): number => HISTORY_SCANS[index]?.at ?? 0;
const MOMENT = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' });
const momentOf = (index: number): string => MOMENT.format(new Date(scanAt(index) * 1000));

const from = async (): Promise<HTMLSelectElement> => screen.findByRole<HTMLSelectElement>('combobox', { name: 'From' });
const to = (): HTMLSelectElement => screen.getByRole<HTMLSelectElement>('combobox', { name: 'To' });

const optionsOf = (select: HTMLSelectElement): readonly string[] =>
  within(select)
    .getAllByRole('option')
    .map((option) => option.textContent);

const list = (name: string): HTMLElement => screen.getByRole('list', { name });

beforeEach(async () => {
  await setMotion('off');
});

describe('CompareScans', () => {
  describe('negative cases', () => {
    it('offers no From scan after To', async () => {
      show();
      const select = await from();
      const partial = `${momentOf(4)}, not read in full`;

      expect(optionsOf(select)).toEqual([partial, momentOf(3), momentOf(2), momentOf(1), momentOf(0)]);
      expect(optionsOf(to())).toEqual([momentOf(5), partial]);
    });

    it('says that nothing changed by the threshold when both lists are empty', async () => {
      show(COMPARISON_NOTHING);

      expect(
        await screen.findByText('No app, folder or category Fresher could compare changed by 100 MB or more.'),
      ).toBeInTheDocument();
      expect(screen.getByText('About the same')).toBeInTheDocument();
      expect(screen.queryByRole('list')).toBeNull();
      expect(screen.queryByText(NOT_LISTED)).toBeNull();
    });

    it('shows no disk tile without a disk change', async () => {
      show(COMPARISON_NOTES);

      await screen.findByText('Apps and folders');
      expect(screen.queryByText('Used space')).toBeNull();
      expect(screen.queryByText(NOT_LISTED)).toBeNull();
    });

    it('shows no cleaned line without a cleaned sum', async () => {
      show({ ...COMPARISON, cleaned: 0 });

      await screen.findByText('Apps and folders');
      expect(screen.queryByText(/You cleaned/u)).toBeNull();
    });

    it('reads the history again when the comparison answers null', async () => {
      let compared = 0;
      const { seen } = renderHistory(<Harness />, {
        compareScans: (args) => {
          compared += 1;

          return compared === 2 ? null : compareHistoryScans((args as { readonly pair: ScanPair }).pair);
        },
      });
      fireEvent.change(await from(), { target: { value: String(scanAt(1)) } });

      await vi.waitFor(() => {
        expect(seen.filter(([key]) => key === 'compareScans')).toHaveLength(3);
      });
      expect(seen.filter(([key]) => key === 'getHistory')).toHaveLength(2);
      expect(seen.at(-1)).toEqual(['compareScans', { pair: HISTORY.pair }]);
      expect((await from()).value).toBe(String(scanAt(3)));
    });
  });

  describe('positive cases', () => {
    it('says that the apps and folders listed need not add up to the used space', async () => {
      show();

      expect(await screen.findByText(NOT_LISTED)).toBeInTheDocument();
    });

    it("compares the core's pair on opening", async () => {
      const { seen } = show();

      expect((await from()).value).toBe(String(scanAt(3)));
      expect(to().value).toBe(String(scanAt(5)));
      expect(await screen.findByText('Apps and folders')).toBeInTheDocument();
      expect(seen.find(([key]) => key === 'compareScans')).toEqual(['compareScans', { pair: HISTORY.pair }]);
    });

    it('keeps the previous result, busy, while the next comparison is asked', async () => {
      let release: (comparison: ScanComparison) => void = () => undefined;
      let compared = 0;
      renderHistory(<Harness />, {
        compareScans: () => {
          compared += 1;

          return compared === 1 ? COMPARISON : new Promise<ScanComparison>((resolve) => (release = resolve));
        },
      });
      await screen.findByText('Apps and folders');
      // eslint-disable-next-line testing-library/no-node-access -- the busy state is on the wrapper of the result
      const result = screen.getByText('Apps and folders').closest('[aria-busy]');
      expect(result).toHaveAttribute('aria-busy', 'false');

      fireEvent.change(await from(), { target: { value: String(scanAt(1)) } });

      await vi.waitFor(() => {
        expect(result).toHaveAttribute('aria-busy', 'true');
      });
      expect(screen.getByText('Apps and folders')).toBeInTheDocument();
      act(() => {
        release(COMPARISON);
      });
      await vi.waitFor(() => {
        expect(result).toHaveAttribute('aria-busy', 'false');
      });
    });

    it('compares again when From changes', async () => {
      const { seen } = show();
      fireEvent.change(await from(), { target: { value: String(scanAt(1)) } });

      await screen.findByText('Apps and folders');
      expect(seen.filter(([key]) => key === 'compareScans').at(-1)).toEqual([
        'compareScans',
        { pair: { from: scanAt(1), to: scanAt(5) } },
      ]);
    });

    it('shows a growth with a plus in the accent and a shrink with a minus in green', async () => {
      show();
      await screen.findByText('Apps and folders');
      const places = within(list('Apps and folders'));

      expect(places.getByText('+1.7 GB')).toBeInTheDocument();
      expect(places.getByText('−3.1 GB')).toBeInTheDocument();
      const row = (text: string): HTMLElement | undefined =>
        places.getAllByRole('listitem').find((item) => item.textContent.includes(text));

      expect(row('+1.7 GB')).toHaveAttribute('data-direction', 'grew');
      expect(row('−3.1 GB')).toHaveAttribute('data-direction', 'shrank');
      expect(places.getAllByText('App data')).toHaveLength(3);
      expect(within(list('Categories')).getByText('Example downloads')).toBeInTheDocument();
    });

    it('counts the lines past eight', async () => {
      show({ ...COMPARISON, moreCategories: 2, morePlaces: 5 });

      expect(await screen.findByText('and 5 more')).toBeInTheDocument();
      expect(screen.getByText('and 2 more')).toBeInTheDocument();
    });

    it('shows each note in the core’s order and the macOS line', async () => {
      show(COMPARISON_NOTES);
      await screen.findByText('Apps and folders');
      const text = screen.getByRole('region', { name: 'Compare two scans' }).textContent;
      const places = [
        'At least one of the scans was made by an older version',
        'At least one of the two scans could not read everything',
        'The used space of one scan is unknown, or the two scans were made on disks of different sizes',
        'macOS was updated to 27.2 in between',
      ].map((note) => text.indexOf(note));

      expect(places.every((place) => place >= 0)).toBe(true);
      expect(places).toEqual([...places].sort((a, b) => a - b));
    });

    it('shows what was cleaned between the scans', async () => {
      show();

      expect(await screen.findByText('You cleaned 2.5 GB with Fresher between these scans.')).toBeInTheDocument();
    });

    it('shows how the used space moved', async () => {
      show();

      expect(await screen.findByText('5 GB less')).toBeInTheDocument();
      expect(screen.getByText(/^From 231 GB to 226 GB\./u)).toBeInTheDocument();
    });

    it('about the same when the used space did not move', async () => {
      show({ ...COMPARISON, disk: { from: 231_000_000_000, moved: null, to: 231_040_000_000 } });

      expect(await screen.findByText('About the same')).toBeInTheDocument();
    });
  });
});
