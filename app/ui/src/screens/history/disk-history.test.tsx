import { screen, within } from '@testing-library/react';
import { beforeEach, describe, expect, it } from 'vitest';

import type { History } from '../../ipc/bindings.generated';

import { setMotion } from '../../test/animation';
import { HISTORY, HISTORY_EMPTY, HISTORY_NEWER, HISTORY_ONE_SCAN } from '../../test/history';
import { renderHistory } from '../../test/render-history';
import { DiskHistory } from './disk-history';

const show = (history: History): ReturnType<typeof renderHistory> =>
  renderHistory(<DiskHistory />, { getHistory: () => history });

const card = async (): Promise<HTMLElement> => screen.findByRole('region', { name: 'Your disk over time' });

beforeEach(async () => {
  await setMotion('off');
});

describe('DiskHistory', () => {
  describe('negative cases', () => {
    it('shows only the notice when the history cannot be read', async () => {
      show(HISTORY_NEWER);

      expect(await screen.findByText('The history of your scans cannot be read')).toBeInTheDocument();
      expect(screen.getByText(/A newer version of Fresher wrote it/u)).toBeInTheDocument();
      expect(screen.queryByRole('region', { name: 'Your disk over time' })).toBeNull();
      expect(screen.queryByText('Compare two scans')).toBeNull();
    });

    it('says the history cannot be read now for the other problem', async () => {
      show({ ...HISTORY_EMPTY, problem: 'unreadable' });

      expect(await screen.findByText('Fresher cannot read it now. Scans still work.')).toBeInTheDocument();
      expect(screen.queryByRole('region', { name: 'Your disk over time' })).toBeNull();
    });

    it('shows the empty state with no scan', async () => {
      show(HISTORY_EMPTY);

      expect(await screen.findByText('No scans remembered yet')).toBeInTheDocument();
      expect(screen.queryByRole('region', { name: 'Your disk over time' })).toBeNull();
      expect(screen.queryByRole('img')).toBeNull();
    });

    it('shows the one-scan line and no comparison with one scan', async () => {
      show(HISTORY_ONE_SCAN);

      await card();
      expect(screen.getByText(/One scan so far/u)).toBeInTheDocument();
      expect(screen.getAllByRole('img').length).toBeGreaterThan(0);
      expect(screen.queryByText('Compare two scans')).toBeNull();
    });

    it('shows no axis date with one scan, which would read the same date twice', async () => {
      show(HISTORY_ONE_SCAN);

      const disk = await card();

      expect(within(disk).queryByText('Jan 1, 2025')).toBeNull();
    });

    it('shows no categories section without a tile', async () => {
      show({ ...HISTORY, categories: [] });

      await card();
      expect(screen.queryByText('Categories over time')).toBeNull();
      expect(screen.queryByText('The space each category took at each scan')).toBeNull();
      expect(screen.getByText('Compare two scans')).toBeInTheDocument();
    });

    it('shows no legend entry for what the chart does not draw', async () => {
      const { used } = HISTORY;
      show({
        ...HISTORY,
        scans: HISTORY.scans.map((scan) => ({ ...scan, macos: null })),
        used: used.map((value) => ({ ...value, link: value.link === 'gap' ? 'joined' : value.link })),
      });
      const legend = within(await card()).getByRole('list');

      expect(within(legend).getByText('Used space')).toBeInTheDocument();
      expect(within(legend).queryByText('macOS updated')).toBeNull();
      expect(within(legend).queryByText('No scan for more than two weeks')).toBeNull();
    });

    it('shows the no-volume line when no scan has a volume', async () => {
      show({ ...HISTORY, capacity: null, used: HISTORY.used.map((value) => ({ ...value, bytes: null })) });

      const disk = await card();

      expect(within(disk).getByText('No disk space was recorded at these scans.')).toBeInTheDocument();
      expect(within(disk).queryByRole('img')).toBeNull();
      expect(screen.getByText('Categories over time')).toBeInTheDocument();
    });
  });

  describe('positive cases', () => {
    it("shows the used space of the newest scan of the disk's size", async () => {
      show(HISTORY);

      expect(within(await card()).getByText('226 GB used of 500 GB')).toBeInTheDocument();
    });

    it('draws a dot per scan with its title', async () => {
      show(HISTORY);
      const chart = within(await card()).getByRole('img', {
        name: 'Used space at each scan: 6 scans, from Jan 1, 2025 to Feb 15, 2025',
      });

      expect(within(chart).getAllByText(/ GB used$/u)).toHaveLength(6);
      expect(within(chart).getByText('Jan 1, 2025: 212 GB used')).toBeInTheDocument();
      expect(within(chart).getByText('Feb 15, 2025: 226 GB used')).toBeInTheDocument();
    });

    it('shows the first and the last scan date under the axis', async () => {
      show(HISTORY);
      const disk = await card();

      expect(within(disk).getByText('Jan 1, 2025')).toBeInTheDocument();
      expect(within(disk).getByText('Feb 15, 2025')).toBeInTheDocument();
    });

    it('marks the macOS update', async () => {
      show(HISTORY);
      const disk = await card();

      expect(within(disk).getByText('macOS 27.2')).toBeInTheDocument();
      expect(within(within(disk).getByRole('list')).getByText('macOS updated')).toBeInTheDocument();
      expect(within(disk).getByText('No scan for more than two weeks')).toBeInTheDocument();
    });

    it('shows the findings between the disk card and the categories', async () => {
      show(HISTORY);
      const disk = await card();
      const findings = screen.getByRole('region', { name: 'Look at what keeps growing' });
      const categories = screen.getByRole('region', { name: 'Categories over time' });

      const regions = screen.getAllByRole('region');

      expect(regions.indexOf(disk)).toBeLessThan(regions.indexOf(findings));
      expect(regions.indexOf(findings)).toBeLessThan(regions.indexOf(categories));
      expect(within(findings).getAllByRole('article')).toHaveLength(HISTORY.findings.length);
    });

    it('shows the categories and the comparison below the disk', async () => {
      show(HISTORY);

      expect(await screen.findByText('Categories over time')).toBeInTheDocument();
      expect(screen.getByText('Compare two scans')).toBeInTheDocument();
    });
  });
});
